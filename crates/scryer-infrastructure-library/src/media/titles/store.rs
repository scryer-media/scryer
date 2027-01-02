use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::{
    AppError, AppResult, CatalogOwnedExternalIdRecord, CatalogOwnedProbe, CatalogOwnedTitleRecord,
    CreateTitleOutcome, MAX_USER_TAGS_PER_TITLE, MetadataFieldUpdate, PendingImportStatus,
    PendingTitleHydration, SortDirection, TITLE_CATALOG_VALUE_OPTION_LIMIT, TitleArtworkUrlUpdate,
    TitleCatalogContentStatus, TitleCatalogFilter, TitleCatalogFilterCounts,
    TitleCatalogFilterOptions, TitleCatalogMatch, TitleCatalogPresence, TitleCatalogProfileNames,
    TitleCatalogResult, TitleCatalogSort, TitleCatalogSortKey, TitleCatalogTagFilterOption,
    TitleCatalogValueField, TitleCredit, TitleDeletePreviewInfo, TitleExternalIdLookup,
    TitleExternalIdLookupMatch, TitleFolderWrite, TitleListProjection, TitleMetadataUpdate,
    TitleOptionsPatch, TitleRatingSummary, TitleRepository, TitleSqlPredicate,
    TitleTagDefinitionSummary, TitleTagMembershipCounts,
    persisted_records::{
        PersistedTitleDecodeOptions, PersistedTitleReadMode, finalize_persisted_title,
    },
    title_folder_keys::{
        TitleFolderOccupant, plan_title_folder_writes, title_folder_key,
        title_folder_key_ancestors, title_folder_key_descendant_bounds,
    },
    title_tag_count_allowed,
};
use scryer_domain::{
    ExternalId, MediaFacet, MonitorSelection, Title, TitleTagDefinition,
    title_catalog_name_tie_key, title_catalog_sort_key,
};
use serde::de::DeserializeOwned;
use sqlx::{QueryBuilder, Row, Sqlite, postgres::PgRow};
use std::collections::{BTreeMap, BTreeSet};

use crate::media::canonical_tags::{
    attach_metadata_tags_to_titles, load_title_metadata_ratings, load_title_metadata_tags,
    replace_title_metadata_ratings_tx, replace_title_metadata_tags_tx,
};
use crate::media::episode_air::episode_aired_by_sql;
use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::media::monitor_selections::{
    OWNER_KIND_TITLE, load_monitor_selection, replace_monitor_selection_tx,
};
use crate::media::search::media_file_store::QualityFacts;
use crate::media::shows::bridge_cache::AnimeNumberingBridgeCache;
use crate::media::title_credits::{load_title_credits, replace_title_credits_tx};
use crate::media::titles::owned_probe;
use crate::queries::{
    common::parse_utc_datetime,
    sql_runtime::{
        SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore, TitleSqlCondition, repo_err,
    },
    title::TITLE_COLUMNS,
    title_search::{
        build_title_search_plan, delete_title_search_projection_tx, normalize_title_search_text,
        push_title_match_ranks_cte, replace_title_search_projection_pg_tx,
        replace_title_search_projection_tx, replace_title_search_projections_pg_tx,
        replace_title_search_projections_tx,
    },
};
use crate::title_images::normalized_base_path;

use self::settings_rows::{MissingLabels, replace_title_settings_rows_tx};

const TITLE_INSERT_SQL: &str = "INSERT INTO titles (
    id, library_id, name, facet, monitored, external_ids, root_folder_id, created_by, created_at,
    year, overview, poster_url, background_url, sort_title, catalog_sort_key, catalog_name_tie_key, slug, imdb_id,
    runtime_minutes, popularity, content_status, language, first_aired, network, studio,
    country, aliases, metadata_language, metadata_fetched_at, min_availability,
    digital_release_date, movie_release_dates_json, tagged_aliases_json,
    quality_profile_id, release_numbering, monitor_type, monitor_specials, inter_season_movies,
    filler_policy, recap_policy, search_languages_override, use_season_folders, library_numbering,
    library_layout_applied, community_layout_available, anime_mal_score, anime_media_type, anime_status,
    metadata_hydration_next_attempt_at, metadata_hydration_attempt_count
) VALUES (
    {}, {}, {}, {}, {}, {}, {}, {}, {},
    {}, {}, {}, {}, {}, {}, {}, {}, {},
    {}, {}, {}, {}, {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}
)";

const TITLE_UPSERT_SQL: &str = "INSERT INTO titles (
    id, library_id, name, facet, monitored, external_ids, root_folder_id, created_by, created_at,
    year, overview, poster_url, background_url, sort_title, catalog_sort_key, catalog_name_tie_key, slug, imdb_id,
    runtime_minutes, popularity, content_status, language, first_aired, network, studio,
    country, aliases, metadata_language, metadata_fetched_at, min_availability,
    digital_release_date, movie_release_dates_json, tagged_aliases_json,
    quality_profile_id, release_numbering, monitor_type, monitor_specials, inter_season_movies,
    filler_policy, recap_policy, search_languages_override, use_season_folders, library_numbering,
    library_layout_applied, community_layout_available, anime_mal_score, anime_media_type, anime_status,
    metadata_hydration_next_attempt_at, metadata_hydration_attempt_count
) VALUES (
    {}, {}, {}, {}, {}, {}, {}, {}, {},
    {}, {}, {}, {}, {}, {}, {}, {}, {},
    {}, {}, {}, {}, {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}, {}, {}, {},
    {}, {}
)
ON CONFLICT (id) DO UPDATE SET
    library_id = excluded.library_id,
    name = excluded.name,
    facet = excluded.facet,
    monitored = excluded.monitored,
    external_ids = excluded.external_ids,
    quality_profile_id = excluded.quality_profile_id,
    release_numbering = excluded.release_numbering,
    monitor_type = excluded.monitor_type,
    monitor_specials = excluded.monitor_specials,
    inter_season_movies = excluded.inter_season_movies,
    filler_policy = excluded.filler_policy,
    recap_policy = excluded.recap_policy,
    search_languages_override = excluded.search_languages_override,
    use_season_folders = excluded.use_season_folders,
    library_numbering = excluded.library_numbering,
    library_layout_applied = excluded.library_layout_applied,
    community_layout_available = excluded.community_layout_available,
    anime_mal_score = excluded.anime_mal_score,
    anime_media_type = excluded.anime_media_type,
    anime_status = excluded.anime_status,
    root_folder_id = excluded.root_folder_id,
    created_by = excluded.created_by,
    created_at = excluded.created_at,
    year = excluded.year,
    overview = excluded.overview,
    poster_local_path = CASE
        WHEN COALESCE(titles.poster_url, '') <> COALESCE(excluded.poster_url, '') THEN NULL
        ELSE titles.poster_local_path
    END,
    poster_url = excluded.poster_url,
    background_local_path = CASE
        WHEN COALESCE(titles.background_url, '') <> COALESCE(excluded.background_url, '') THEN NULL
        ELSE titles.background_local_path
    END,
    background_url = excluded.background_url,
    sort_title = excluded.sort_title,
    catalog_sort_key = excluded.catalog_sort_key,
    catalog_name_tie_key = excluded.catalog_name_tie_key,
    slug = excluded.slug,
    imdb_id = excluded.imdb_id,
    runtime_minutes = excluded.runtime_minutes,
    popularity = excluded.popularity,
    content_status = excluded.content_status,
    language = excluded.language,
    first_aired = excluded.first_aired,
    network = excluded.network,
    studio = excluded.studio,
    country = excluded.country,
    aliases = excluded.aliases,
    metadata_language = excluded.metadata_language,
    metadata_fetched_at = excluded.metadata_fetched_at,
    min_availability = excluded.min_availability,
    digital_release_date = excluded.digital_release_date,
    movie_release_dates_json = excluded.movie_release_dates_json,
    tagged_aliases_json = excluded.tagged_aliases_json,
    metadata_hydration_next_attempt_at = CASE
        WHEN {} THEN titles.metadata_hydration_next_attempt_at
        ELSE excluded.metadata_hydration_next_attempt_at
    END,
    metadata_hydration_attempt_count = CASE
        WHEN {} THEN titles.metadata_hydration_attempt_count
        ELSE excluded.metadata_hydration_attempt_count
    END,
    smg_identity_backfill_attempt_count = CASE
        WHEN titles.external_ids <> excluded.external_ids THEN 0
        ELSE titles.smg_identity_backfill_attempt_count
    END";
const RECYCLE_BIN_PATH_SEGMENT: &str = "/.scryer-recycle/";
// See `media::search::media_file_store::live_media_file_predicate`: a
// same-path upgrade's staged replacement row is not a library file until the
// rename and the DB swap commit, so the title catalog must not count it either.
use scryer_application::{LEGACY_UPGRADE_REPLACEMENT_PREFIX, UPGRADE_REPLACEMENT_PREFIX};

/// Advances once after every transaction that wrote a title's folder, gave a
/// new title a folder, or deleted a title. One counter for the process, shared
/// by every store over the catalog: an advance caused by another datastore
/// only makes a reader read again.
static TITLE_FOLDER_WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Marked scopes whose counter advance has not happened yet. A transaction
/// can commit before its scope ends, so while one is open the counter alone
/// cannot say the catalog is unchanged.
static TITLE_FOLDER_WRITES_IN_FLIGHT: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

fn advance_title_folder_writes() -> u64 {
    TITLE_FOLDER_WRITES.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
}

/// The counter, or `None` while a marked scope is open. Every write that
/// committed before this call has either advanced the value returned or is
/// still in flight: a scope is counted in flight from its first mark, which
/// precedes its statements, until after its advance.
pub(crate) fn title_folder_write_generation() -> Option<u64> {
    if TITLE_FOLDER_WRITES_IN_FLIGHT.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        return None;
    }
    Some(TITLE_FOLDER_WRITES.load(std::sync::atomic::Ordering::SeqCst))
}

/// Brackets one transaction that may write a title's folder or the set of
/// titles. Opened before the transaction and ended after it, so the counter
/// advances only once the transaction is over, committed or not. Dropping it
/// unended advances the counter too, so an early return or a cancelled call
/// never skips the advance.
pub(crate) struct TitleFolderWriteScope {
    marked: Arc<std::sync::atomic::AtomicBool>,
    ended: bool,
}

/// What a statement sequence that writes folders or titles requires, so it
/// can only run inside a [`TitleFolderWriteScope`]. Marking it makes the
/// scope advance the counter.
#[derive(Clone)]
pub(crate) struct TitleFolderWriteProof(Arc<std::sync::atomic::AtomicBool>);

impl TitleFolderWriteProof {
    pub(crate) fn mark(&self) {
        if !self.0.swap(true, std::sync::atomic::Ordering::SeqCst) {
            TITLE_FOLDER_WRITES_IN_FLIGHT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

impl TitleFolderWriteScope {
    /// A scope that advances the counter only if a write marks it.
    pub(crate) fn open() -> Self {
        Self {
            marked: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            ended: false,
        }
    }

    /// A scope that always advances the counter.
    pub(crate) fn marked() -> Self {
        let scope = Self::open();
        scope.proof().mark();
        scope
    }

    pub(crate) fn proof(&self) -> TitleFolderWriteProof {
        TitleFolderWriteProof(self.marked.clone())
    }

    /// End the scope after its transaction: the value its own advance
    /// produced, or `None` when nothing marked it.
    pub(crate) fn end(mut self) -> Option<u64> {
        self.finish()
    }

    fn finish(&mut self) -> Option<u64> {
        if std::mem::replace(&mut self.ended, true)
            || !self.marked.load(std::sync::atomic::Ordering::SeqCst)
        {
            return None;
        }
        let generation = advance_title_folder_writes();
        TITLE_FOLDER_WRITES_IN_FLIGHT.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        Some(generation)
    }
}

impl Drop for TitleFolderWriteScope {
    fn drop(&mut self) {
        self.finish();
    }
}

/// The SQL dialect a catalog or discovery condition is written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleCatalogSqlDialect {
    Sqlite,
    Postgres,
}

impl TitleCatalogSqlDialect {
    pub fn for_datastore(datastore: &StoreDatastore) -> Self {
        title_catalog_dialect_for_datastore(datastore)
    }
}

#[derive(Clone)]
pub struct TitleStore {
    datastore: StoreDatastore,
    /// The bounded-distance lane, shared with the UI search. `None` is the
    /// documented degraded mode: the exact lanes below are exhaustive on
    /// their own and a missing index costs typo tolerance, never a wrong
    /// answer.
    fuzzy: Option<Arc<scryer_infrastructure_library_search::TitleFuzzyIndex>>,
    /// The show store's bridge cache. A title delete cascades the title's
    /// bridge row away, so it has to reach the cache the reads are served
    /// from. `None` only in stores built without a show store beside them.
    anime_numbering_bridge_cache: Option<Arc<AnimeNumberingBridgeCache>>,
}

impl TitleStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self {
            datastore,
            fuzzy: None,
            anime_numbering_bridge_cache: None,
        }
    }

    pub fn with_anime_numbering_bridge_cache(
        mut self,
        cache: Arc<AnimeNumberingBridgeCache>,
    ) -> Self {
        self.anime_numbering_bridge_cache = Some(cache);
        self
    }

    fn invalidate_anime_numbering_bridge(&self, title_id: &str) {
        if let Some(cache) = &self.anime_numbering_bridge_cache {
            cache.invalidate(title_id);
        }
    }

    pub fn with_fuzzy_index(
        mut self,
        index: Arc<scryer_infrastructure_library_search::TitleFuzzyIndex>,
    ) -> Self {
        self.fuzzy = Some(index);
        self
    }

    async fn find_existing_title_after_unique_conflict(
        &self,
        library_id: &str,
        external_ids: &[NormalizedExternalId],
    ) -> AppResult<Option<Title>> {
        if external_ids.is_empty() {
            return Ok(None);
        }

        let library_id = library_id.to_string();
        let external_ids = external_ids.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "lookup_existing_title_after_unique_conflict",
            move |tx| {
                let library_id = library_id.clone();
                let external_ids = external_ids.clone();
                Box::pin(async move {
                    let title_ids =
                        list_existing_title_ids_for_external_ids_tx(tx, &library_id, &external_ids)
                            .await?;
                    match title_ids.as_slice() {
                        [] => Ok(None),
                        [existing_id] => load_title_tx(tx, existing_id, true).await,
                        _ => Err(AppError::validation_refused(
                            crate::error_reasons::TitleStoreReason::ExternalIdAmbiguous,
                            "external ids already map to multiple titles".to_string(),
                        )),
                    }
                })
            },
        )
        .await
    }

    async fn reconcile_existing_title_options_after_unique_conflict(
        &self,
        existing: Title,
        options_patch: TitleOptionsPatch,
        requested_root_folder_id: String,
    ) -> AppResult<CreateTitleOutcome> {
        let existing_id = existing.id;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "reconcile_reused_title_options_after_unique_conflict",
            move |tx| {
                let existing_id = existing_id.clone();
                let options_patch = options_patch.clone();
                let requested_root_folder_id = requested_root_folder_id.clone();
                Box::pin(async move {
                    let mut title =
                        load_title_canonical_tx_or_not_found(tx, &existing_id, true).await?;
                    refuse_direct_root_write_for_reused_title_tx(
                        tx,
                        &title,
                        &options_patch,
                        &requested_root_folder_id,
                    )
                    .await?;
                    let previous_options = title.options.clone();
                    apply_reused_title_options_patch(
                        &mut title,
                        &options_patch,
                        &requested_root_folder_id,
                    );
                    keep_numbering_for_reused_title_with_files_tx(
                        tx,
                        &title.id,
                        &previous_options,
                        &mut title.options,
                    )
                    .await?;
                    reconcile_library_numbering_change_tx(
                        tx,
                        &title.id,
                        &previous_options,
                        &mut title.options,
                        NumberingChange::NoFiles,
                    )
                    .await?;
                    persist_title_tx(
                        tx,
                        &title,
                        HydrationStateWrite::Preserve,
                        MissingLabels::LeaveOut,
                    )
                    .await?;
                    let title = load_title_tx_or_not_found(tx, &title.id, true).await?;
                    Ok(CreateTitleOutcome {
                        title,
                        reused_existing: true,
                    })
                })
            },
        )
        .await
    }

    /// `include_canonical_tags` decides whether the read pays for the metadata
    /// tag join. It is a second query bound to every id the list returned, so a
    /// caller that does not read `Title::canonical_tags` should say so rather
    /// than drag thousands of placeholders through the pool.
    /// Titles by id, read exactly as `list_for_matching` reads them: matching
    /// mode, external ids included, no canonical tag join.
    async fn titles_for_matching_by_ids(&self, ids: &[String]) -> AppResult<Vec<Title>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = std::iter::repeat_n("{}", ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("SELECT {TITLE_COLUMNS} FROM titles WHERE id IN ({placeholders})");
        let args = ids.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        decode_runtime_title_rows(&rows, PersistedTitleReadMode::Matching, true)
    }

    async fn list_internal(
        &self,
        facet: Option<MediaFacet>,
        library_ids: Option<&[String]>,
        query: Option<String>,
        mode: PersistedTitleReadMode,
        include_external_ids: bool,
        include_canonical_tags: bool,
    ) -> AppResult<Vec<Title>> {
        if matches!(library_ids, Some(library_ids) if library_ids.is_empty()) {
            return Ok(Vec::new());
        }

        let rows = match query.as_deref() {
            Some(query) if matches!(mode, PersistedTitleReadMode::Presentation) => {
                if normalize_title_search_text(query).is_empty() {
                    return Ok(Vec::new());
                }
                match &self.datastore {
                    StoreDatastore::Sqlite { pool, .. } if library_ids.is_none() => {
                        let mut titles = list_titles_via_sqlite_title_search_query(
                            pool,
                            facet,
                            query,
                            include_external_ids,
                            self.fuzzy.as_deref(),
                        )
                        .await?;
                        if include_canonical_tags {
                            attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles)
                                .await?;
                        }
                        return Ok(titles);
                    }
                    _ => {
                        // Same lanes, same index, same ranks as SQLite.
                        let match_ranks = match build_title_search_plan(facet.clone(), query) {
                            Some(plan) => {
                                scryer_infrastructure_library_search::resolve_title_match_ranks(
                                    self.fuzzy.as_deref(),
                                    &plan,
                                )
                                .await?
                            }
                            None => Vec::new(),
                        };
                        let (sql, args) = build_ranked_title_list_sql(
                            library_ids,
                            &match_ranks,
                            matches!(self.datastore, StoreDatastore::Postgres { .. }),
                        );
                        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?
                    }
                }
            }
            Some(query) => {
                let (sql, args) = build_name_filtered_title_list_sql(facet, library_ids, query);
                SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?
            }
            None => {
                let (sql, args) = build_plain_title_list_sql(facet, library_ids);
                SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?
            }
        };

        let mut titles = decode_runtime_title_rows(&rows, mode, include_external_ids)?;
        if include_canonical_tags {
            attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        }
        Ok(titles)
    }

    /// One page of titles after an id. A row can be read and then dropped: its
    /// facet cannot be read, it has no library and its facet's default falls
    /// outside `library_ids`, or its stored facet decodes to an excluded one.
    /// That would leave a short page, which callers take for the end of the
    /// catalog, so read on until the page is full or the catalog ends.
    async fn title_page_after_id(
        &self,
        after_id: Option<String>,
        library_ids: &[String],
        excluded_facets: &[MediaFacet],
        limit: usize,
    ) -> AppResult<Vec<Title>> {
        let mut selected = Vec::new();
        let mut cursor = after_id;
        loop {
            let (sql, args) = build_title_page_after_id_sql(
                cursor.as_deref(),
                library_ids,
                excluded_facets,
                limit,
            );
            let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
            let titles = decode_runtime_title_rows(&rows, PersistedTitleReadMode::Canonical, true)?;
            selected.extend(titles.into_iter().filter(|title| {
                (library_ids.is_empty() || library_ids.contains(&title.library_id))
                    && !excluded_facets.contains(&title.facet)
            }));
            // The last row read, not the last title kept: a page of rows that
            // are all dropped still moves on.
            cursor = rows.last().map(|row| row.text("id")).transpose()?;
            if rows.len() < limit || selected.len() >= limit {
                break;
            }
        }
        selected.truncate(limit);
        Ok(selected)
    }

    async fn get_by_id_internal(
        &self,
        id: &str,
        include_external_ids: bool,
    ) -> AppResult<Option<Title>> {
        let sql = format!("SELECT {TITLE_COLUMNS} FROM titles WHERE id = {{}}");
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(id.to_string())],
        )
        .await?;

        let mut title = decode_optional_runtime_title_row(
            row.as_ref(),
            PersistedTitleReadMode::Presentation,
            include_external_ids,
        )?;
        if let Some(title) = title.as_mut() {
            attach_metadata_tags_to_titles(self.datastore.read_exec(), std::slice::from_mut(title))
                .await?;
        }
        Ok(title)
    }
}

/// Ids per `UPDATE ... WHERE id IN (...)`, under sqlite's historical 999
/// variable ceiling with room for the monitored bind.
const SET_TITLES_MONITORED_BIND_CHUNK: usize = 900;

/// Ids per `SELECT ... WHERE id IN (...)`, the same ceiling as above.
const TITLE_ID_LIST_BIND_CHUNK: usize = 900;

/// The `folder_path` half of the folder-ownership lookup, with its binds.
///
/// The narrowing has to let through every row `folder_paths_match` would
/// accept, or a title that already owns the folder goes unseen and a second
/// title claims it. Off Windows the matcher compares the stored spelling
/// exactly, so exact equality against the candidate spellings is already a
/// superset. On Windows the matcher lowercases and treats `/` and `\` as one
/// separator, so a stored `C:\Media\Show` has to be reachable from a scanned
/// `c:/media/show`; both sides go through
/// [`scryer_application::stored_paths::folder_path_lookup_key_for_platform`] — in SQL,
/// `lower(replace(folder_path, '/', '\'))`, which sqlite and postgres both
/// understand and which migration 0253 indexes.
///
/// The escape form keeps exact equality: it is ASCII by construction and its
/// `%uXXXX` units are not a path spelling to fold. That is why the folded arm
/// excludes it and the exact arm is kept on Windows too.
fn folder_path_owner_predicate(
    match_candidates: &[String],
    windows: bool,
) -> (String, Vec<SqlArg>) {
    let exact_placeholders = std::iter::repeat_n("{}", match_candidates.len())
        .collect::<Vec<_>>()
        .join(", ");
    let mut args = match_candidates
        .iter()
        .cloned()
        .map(SqlArg::Text)
        .collect::<Vec<_>>();
    if !windows {
        return (format!("folder_path IN ({exact_placeholders})"), args);
    }

    let mut folded = Vec::<String>::new();
    for candidate in match_candidates {
        if scryer_application::stored_paths::is_escaped_stored_path(candidate) {
            continue;
        }
        let key = scryer_application::stored_paths::folder_path_lookup_key_for_platform(
            candidate, windows,
        );
        if !folded.contains(&key) {
            folded.push(key);
        }
    }
    if folded.is_empty() {
        return (format!("folder_path IN ({exact_placeholders})"), args);
    }

    let mut non_ascii_patterns = Vec::<String>::new();
    for candidate in match_candidates {
        if scryer_application::stored_paths::is_escaped_stored_path(candidate)
            || candidate.is_ascii()
        {
            continue;
        }
        let pattern = folder_path_non_ascii_owner_pattern(candidate);
        if !non_ascii_patterns.contains(&pattern) {
            non_ascii_patterns.push(pattern);
        }
    }

    let folded_placeholders = std::iter::repeat_n("{}", folded.len())
        .collect::<Vec<_>>()
        .join(", ");
    args.extend(folded.into_iter().map(SqlArg::Text));
    let non_ascii_arm = if non_ascii_patterns.is_empty() {
        String::new()
    } else {
        let likes = std::iter::repeat_n(
            "lower(replace(folder_path, '/', '\\')) LIKE {} ESCAPE '!'",
            non_ascii_patterns.len(),
        )
        .collect::<Vec<_>>()
        .join(" OR ");
        args.extend(non_ascii_patterns.into_iter().map(SqlArg::Text));
        format!(" OR {likes}")
    };
    (
        format!(
            "(folder_path IN ({exact_placeholders}) OR (\
             folder_path NOT LIKE 'scryer-path-v1:%' \
             AND (lower(replace(folder_path, '/', '\\')) IN ({folded_placeholders}){non_ascii_arm})))"
        ),
        args,
    )
}

/// A `LIKE ... ESCAPE '!'` pattern that keeps the Windows narrowing a superset
/// of `folder_paths_match` for a candidate with non-ASCII characters.
///
/// The matcher folds case with full Unicode rules, but SQL `lower()` does not
/// agree with it: sqlite's built-in `lower()` folds ASCII only, and postgres
/// folds by the database locale. A stored `C:\MÉDIA\Show` therefore folds to
/// `c:\mÉdia\show` in sqlite while the candidate `c:/média/show` folds to
/// `c:\média\show`, and the equality arm misses an owner the matcher accepts.
/// Both engines do agree on ASCII, so this pattern pins every ASCII character
/// (lowercased, separators as `\`) and lets each run of non-ASCII characters
/// match any run (`%`), whatever either engine's `lower()` made of it. It can
/// admit extra rows; the caller's `folder_paths_match` still decides. The
/// equality arm stays for ASCII candidates, which is the indexed common case.
fn folder_path_non_ascii_owner_pattern(candidate: &str) -> String {
    let mut pattern = String::with_capacity(candidate.len());
    let mut in_non_ascii_run = false;
    for character in candidate.chars() {
        if !character.is_ascii() {
            if !in_non_ascii_run {
                pattern.push('%');
            }
            in_non_ascii_run = true;
            continue;
        }
        in_non_ascii_run = false;
        let character = if character == '/' {
            '\\'
        } else {
            character.to_ascii_lowercase()
        };
        if matches!(character, '!' | '%' | '_') {
            pattern.push('!');
        }
        pattern.push(character);
    }
    pattern
}

/// The equality read of `find_title_name_candidates`: exact spelling,
/// romanization and locale collation keys, each within the one
/// (term kind, script, numbers, facet) bucket.
///
/// Every lane is its own indexed SELECT joined by UNION ALL. ORed into one
/// predicate, the collation-key lane defeats the (facet, key) indexes and the
/// read scans the whole bucket on every call. One term row can come back from
/// two lanes; the caller's (title_id, literal_term) dedup collapses it, which
/// is cheaper than the sort a UNION DISTINCT costs on PostgreSQL.
pub fn title_name_equality_statement(
    query: &scryer_application::TitleNameBucketQuery<'_>,
) -> (String, Vec<SqlArg>) {
    let (lanes, args) = title_name_equality_lanes(query, None);
    (lanes.join(" UNION ALL "), args)
}

/// The lanes of [`title_name_equality_statement`], one SELECT each.
///
/// With a `batch_position`, every lane also selects that position as
/// `batch_position`, so the lanes of many bucket queries can share one
/// UNION ALL statement and each row still says which query it answers. The
/// lanes themselves are unchanged — each keeps its own WHERE and therefore
/// its own index plan.
fn title_name_equality_lanes(
    query: &scryer_application::TitleNameBucketQuery<'_>,
    batch_position: Option<usize>,
) -> (Vec<String>, Vec<SqlArg>) {
    let lane_columns = match batch_position {
        None => "t.title_id, t.facet, t.raw_term, t.literal_term, \
                 t.match_term, t.match_year, t.language_tag"
            .to_string(),
        Some(position) => format!(
            "CAST({position} AS BIGINT) AS batch_position, t.title_id, t.facet, \
             t.raw_term, t.literal_term, t.match_term, t.match_year, t.language_tag"
        ),
    };
    let lane_columns = lane_columns.as_str();

    // Script and numbers are compared as expressions so they cannot drive an
    // index: SQLite without planner statistics otherwise prefers the
    // (facet, script, numbers_key) bucket index, which matches more columns
    // than a key index, and walks the whole bucket again. The key index leaves
    // a handful of rows for these filters to check. The `|| ''` exists only to
    // keep idx_title_search_terms_bucket out of these lanes (both columns are
    // NOT NULL); the SQLite plan test pins it.
    let mut bucket = String::from(
        "t.term_kind IN ('name', 'alias', 'tagged_alias') AND (t.script || '') = {} \
         AND (t.numbers_key || '') = {}",
    );
    let mut bucket_args = vec![
        SqlArg::Text(query.script.to_string()),
        SqlArg::Text(query.numbers_key.to_string()),
    ];
    if let Some(facet) = query.facet {
        bucket.push_str(" AND t.facet = {}");
        bucket_args.push(SqlArg::Text(facet.to_string()));
    }

    let mut lanes = vec![format!(
        "SELECT {lane_columns} FROM title_search_terms t \
         WHERE {bucket} AND t.match_term = {{}}"
    )];
    let mut args = bucket_args.clone();
    args.push(SqlArg::Text(query.match_term.to_string()));
    if !query.romanization_keys.is_empty() {
        // One key per registered romanization rule set that reads the
        // observed name's script: a single `=` probe while only one is
        // registered, an `IN` list over the same index otherwise.
        let keys = match query.romanization_keys.len() {
            1 => "= {}".to_string(),
            count => format!(
                "IN ({})",
                std::iter::repeat_n("{}", count)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        // A rule set may read a catalog name in another script than the
        // observed name's, so this lane alone can span scripts. The script
        // stays an expression filter on the rows the key index returns.
        let (lane_bucket, lane_args) = match query.romanization_scripts {
            [] => (bucket.clone(), bucket_args.clone()),
            [script] if *script == query.script => (bucket.clone(), bucket_args.clone()),
            scripts => {
                let mut lane_bucket = format!(
                    "t.term_kind IN ('name', 'alias', 'tagged_alias') \
                     AND (t.script || '') IN ({}) AND (t.numbers_key || '') = {{}}",
                    sql_placeholders(scripts.len())
                );
                let mut lane_args = scripts
                    .iter()
                    .map(|script| SqlArg::Text((*script).to_string()))
                    .collect::<Vec<_>>();
                lane_args.push(SqlArg::Text(query.numbers_key.to_string()));
                if let Some(facet) = query.facet {
                    lane_bucket.push_str(" AND t.facet = {}");
                    lane_args.push(SqlArg::Text(facet.to_string()));
                }
                (lane_bucket, lane_args)
            }
        };
        lanes.push(format!(
            "SELECT {lane_columns} FROM title_search_terms t \
             WHERE {lane_bucket} AND t.romanization_key {keys}"
        ));
        args.extend(lane_args);
        args.extend(
            query
                .romanization_keys
                .iter()
                .map(|key| SqlArg::Text(key.clone())),
        );
    }
    if !query.collation_keys.is_empty() {
        // One lane for every profile: the ORed pairs all sit on the
        // (profile, collation_key) index, which both dialects read as a union
        // of index probes. CROSS JOIN keeps SQLite on that index as the outer
        // loop instead of walking the facet; PostgreSQL reorders it freely.
        let pairs = std::iter::repeat_n(
            "(k.profile = {} AND k.collation_key = {})",
            query.collation_keys.len(),
        )
        .collect::<Vec<_>>()
        .join(" OR ");
        lanes.push(format!(
            "SELECT {lane_columns} FROM title_search_collation_keys k \
             CROSS JOIN title_search_terms t \
             WHERE t.term_id = k.term_id AND {bucket} AND ({pairs})"
        ));
        args.extend(bucket_args.iter().cloned());
        for (profile, key) in query.collation_keys {
            args.push(SqlArg::Text((*profile).to_string()));
            args.push(SqlArg::OptBytes(Some(key.clone())));
        }
    }
    (lanes, args)
}

/// Binds per batched read. Under sqlite's historical 999-variable ceiling,
/// and far under PostgreSQL's.
const MATCHING_BATCH_BIND_LIMIT: usize = 900;

/// SELECTs per batched UNION ALL statement, under sqlite's default compound
/// SELECT ceiling of 500.
const MATCHING_BATCH_LANE_LIMIT: usize = 240;

fn sql_placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Which of `lookups` `(facet, source, external_id)` identities each of
/// `libraries` holds. Binds the identities first, three per row, then the
/// library ids.
fn external_id_presence_sql(lookups: usize, libraries: usize) -> String {
    let requested_values = std::iter::repeat_n("({}, {}, {})", lookups)
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "WITH requested(facet, source, external_id) AS (
             VALUES {requested_values}
         )
         SELECT DISTINCT title_external_ids.library_id AS library_id,
                requested.facet AS facet,
                requested.source AS source,
                requested.external_id AS external_id
           FROM requested
           JOIN title_external_ids
             ON title_external_ids.library_id IN ({})
            AND title_external_ids.source = requested.source
            AND title_external_ids.external_id = requested.external_id
            AND title_external_ids.facet = requested.facet",
        sql_placeholders(libraries)
    )
}

fn title_name_candidate_from_row(
    row: &SqlRow,
) -> AppResult<scryer_application::TitleNameCandidate> {
    Ok(scryer_application::TitleNameCandidate {
        title_id: row.text("title_id")?,
        facet: MediaFacet::from_stored(&row.text("facet")?),
        raw_term: row.text("raw_term")?,
        literal_term: row.text("literal_term")?,
        match_term: row.text("match_term")?,
        match_year: row.opt_i32("match_year")?,
        language_tag: row.opt_text("language_tag")?,
    })
}

impl TitleStore {
    async fn delete_title_row(
        &self,
        id: &str,
        recycle_purge_recorded_at: Option<DateTime<Utc>>,
    ) -> AppResult<()> {
        let cache_key = id.to_string();
        let id = id.to_string();
        let scope = TitleFolderWriteScope::marked();
        let result = SqlRuntime::run_in_transaction(&self.datastore, "delete_title", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                if let Some(recorded_at) = recycle_purge_recorded_at {
                    record_title_recycle_purges_tx(tx, std::slice::from_ref(&id), recorded_at)
                        .await?;
                }
                delete_title_search_projection_sql_tx(tx, &id).await?;
                delete_indexer_search_learning_for_title_tx(tx, &id).await?;
                end_disc_titles_of_titles_tx(tx, std::slice::from_ref(&id), Utc::now()).await?;
                // `monitor_selections` is keyed by (owner_kind, owner_id) with
                // no foreign key, so the cascade has to be explicit.
                replace_monitor_selection_tx(tx, OWNER_KIND_TITLE, &id, None).await?;
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM titles WHERE id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                if rows == 0 {
                    return Err(AppError::not_found_reason(
                        crate::error_reasons::TitleStoreReason::NotFound,
                        format!("title {id}"),
                    ));
                }
                Ok(())
            })
        })
        .await;
        drop(scope);
        // `title_anime_numbering_bridges` cascades with the title row.
        self.invalidate_anime_numbering_bridge(&cache_key);
        result
    }
}

impl TitleStore {
    /// How many titles and series-movie links carry the registry row `tag_id`,
    /// for the reply of a rename. Membership is stored by the row's id,
    /// so a rename moves every membership with it and nothing else is written.
    async fn title_tag_membership_counts(
        &self,
        tag_id: &str,
    ) -> AppResult<TitleTagMembershipCounts> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT (SELECT COUNT(*) FROM title_tags WHERE tag_id = {}) AS title_count, \
                    (SELECT COUNT(*) FROM series_movie_link_tags WHERE tag_id = {}) AS link_count",
            &[
                SqlArg::Text(tag_id.to_string()),
                SqlArg::Text(tag_id.to_string()),
            ],
        )
        .await?;
        let Some(row) = row else {
            return Ok(TitleTagMembershipCounts::default());
        };
        Ok(TitleTagMembershipCounts {
            titles: row.i64("title_count")?.max(0) as u64,
            series_movies: row.i64("link_count")?.max(0) as u64,
        })
    }
}

impl TitleStore {
    async fn update_metadata_with(
        &self,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        settings: Option<scryer_domain::TitleSettingsPatch>,
        root_folder_id: Option<String>,
        numbering_change: NumberingChange,
    ) -> AppResult<Title> {
        if name.is_none() && facet.is_none() && settings.is_none() && root_folder_id.is_none() {
            return Err(AppError::validation_refused(
                crate::error_reasons::TitleStoreReason::UpdateEmpty,
                "at least one title field must be provided".to_string(),
            ));
        }

        // A title edit restates the title's search projection from the stored
        // bridge, so it drops the cached bridge as well. The e2e numbering
        // fixture writes the bridge row from outside the process and then
        // edits the title to make the app pick it up; this keeps the cache on
        // the same contract as the projection.
        self.invalidate_anime_numbering_bridge(id);
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "update_title_metadata", move |tx| {
            let id = id.clone();
            let name = name.clone();
            let facet = facet.clone();
            let settings = settings.clone();
            let root_folder_id = root_folder_id.clone();
            Box::pin(async move {
                let mut title = load_title_canonical_tx_or_not_found(tx, &id, true).await?;
                if let Some(name) = name {
                    let normalized = name.trim();
                    if normalized.is_empty() {
                        return Err(AppError::validation_refused(crate::error_reasons::TitleStoreReason::NameEmpty, "title name cannot be empty".to_string()));
                    }
                    title.name = normalized.to_string();
                }
                if let Some(facet) = facet {
                    if facet != title.facet {
                        return Err(AppError::validation_refused(crate::error_reasons::TitleStoreReason::FacetChangeUnsupported, "changing a title facet is not supported because titles cannot move between libraries"
                                .to_string()));
                    }
                    title.facet = facet;
                }
                let previous_options = title.options.clone();
                let mut states_labels = false;
                if let Some(settings) = settings {
                    // Applied to the title just read, so what the caller left
                    // out keeps its stored value.
                    settings.apply_to_options(&mut title.options);
                    if let Some(labels) = settings.labels {
                        title.tags = labels;
                        states_labels = true;
                    }
                }
                if let Some(root_folder_id) = root_folder_id {
                    title.root_folder_id = root_folder_id;
                }
                reconcile_library_numbering_change_tx(
                    tx,
                    &title.id,
                    &previous_options,
                    &mut title.options,
                    numbering_change,
                )
                .await?;
                let missing_labels = if states_labels {
                    MissingLabels::Register(&title.tags)
                } else {
                    MissingLabels::LeaveOut
                };
                persist_title_tx(tx, &title, HydrationStateWrite::Preserve, missing_labels).await?;
                load_title_tx_or_not_found(tx, &id, true).await
            })
        })
        .await
    }
}

#[async_trait]
impl TitleRepository for TitleStore {
    async fn discovery_affinity_revision(&self) -> AppResult<Option<String>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT revision FROM discovery_affinity_revision WHERE id = 1",
            &[],
        )
        .await?;
        row.map(|row| row.text("revision")).transpose()
    }

    async fn list_discovery_affinity_titles(
        &self,
        library_ids: &[String],
        run_id: Option<&str>,
        _submitted_title_ids: &[String],
    ) -> AppResult<Vec<scryer_application::DiscoveryAffinityTitle>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }
        let libraries = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let mut args = library_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        args.push(SqlArg::OptText(run_id.map(str::to_owned)));
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        let scope = format!(
            "WITH scoped AS (SELECT id, facet, language, country FROM titles WHERE library_id IN ({libraries})),
             submitted AS (SELECT DISTINCT t.id, t.facet, t.language, t.country FROM scoped t
                 JOIN discovery_submitted_subjects s ON s.title_id = t.id
                 WHERE s.run_id = {{}} AND s.library_id IN ({libraries})),
             selected AS (SELECT * FROM submitted UNION ALL
                 SELECT * FROM scoped WHERE NOT EXISTS (SELECT 1 FROM submitted))"
        );
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!("{scope} SELECT s.id, s.facet, s.language, s.country FROM selected s"),
            &args,
        )
        .await?;
        let mut identities = BTreeMap::new();
        for row in &rows {
            identities.entry(row.text("id")?).or_insert((
                row.text("facet")?,
                row.opt_text("language")?,
                row.opt_text("country")?,
            ));
        }
        if identities.is_empty() {
            return Ok(Vec::new());
        }
        // The tag reads restate the selection instead of binding its ids, so
        // the read is at most four statements at any catalog size.
        let mut tags =
            crate::media::canonical_tags::load_selected_title_metadata_tags_in_lowered_categories(
                self.datastore.read_exec(),
                crate::media::canonical_tags::OwnerSelection {
                    with_clause: &scope,
                    cte: "selected",
                    args: &args,
                },
                &["genre", "theme"],
            )
            .await?;
        Ok(identities
            .into_iter()
            .filter_map(|(id, (facet, language, country))| {
                Some(scryer_application::DiscoveryAffinityTitle {
                    facet: MediaFacet::from_stored(&facet).ok()?,
                    canonical_tags: tags.remove(&id).unwrap_or_default(),
                    id,
                    language,
                    country,
                })
            })
            .collect())
    }

    async fn list_discovery_context_titles(
        &self,
    ) -> AppResult<Vec<scryer_application::DiscoveryContextTitle>> {
        let genres = match &self.datastore {
            StoreDatastore::Sqlite { .. } => {
                "COALESCE((SELECT json_group_array(name) FROM title_metadata_tags WHERE title_id = titles.id AND LOWER(category) = 'genre'), '[]')"
            }
            StoreDatastore::Postgres { .. } => {
                "COALESCE((SELECT jsonb_agg(name) FROM title_metadata_tags WHERE title_id = titles.id AND LOWER(category) = 'genre'), '[]'::jsonb)"
            }
        };
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT id, library_id, name, facet, external_ids, created_at, {genres} AS genres FROM titles"
            ),
            &[],
        )
        .await?;
        rows.iter()
            .filter_map(|row| {
                readable_facet(row)
                    .transpose()
                    .map(|facet| facet.map(|facet| (row, facet)))
            })
            .map(|entry| {
                let (row, facet) = entry?;
                Ok(scryer_application::DiscoveryContextTitle {
                    id: row.text("id")?,
                    library_id: row
                        .opt_text("library_id")?
                        .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet)),
                    name: row.text("name")?,
                    facet,
                    external_ids: decode_title_json_or_default(row, "external_ids")?,
                    genres: decode_title_json_or_default(row, "genres")?,
                    created_at: row.timestamp("created_at")?,
                })
            })
            .collect()
    }

    async fn title_counts(&self) -> AppResult<scryer_application::TitleCounts> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT facet, COUNT(*) AS total, SUM(CASE WHEN monitored THEN 1 ELSE 0 END) AS monitored FROM titles GROUP BY facet",
            &[],
        ).await?;
        let mut counts = scryer_application::TitleCounts::default();
        for row in rows {
            let total = row.i64("total")? as usize;
            match MediaFacet::from_stored(&row.text("facet")?) {
                Ok(MediaFacet::Movie) => counts.movie += total,
                Ok(MediaFacet::Series) => counts.series += total,
                Ok(MediaFacet::Anime) => counts.anime += total,
                Err(scryer_domain::UnreadableFacet) => {
                    counts.unreadable += total;
                    continue;
                }
            }
            counts.total += total;
            counts.monitored += row.i64("monitored")? as usize;
        }
        Ok(counts)
    }

    async fn list(
        &self,
        facet: Option<MediaFacet>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        self.list_internal(
            facet,
            None,
            query,
            PersistedTitleReadMode::Presentation,
            true,
            true,
        )
        .await
    }

    /// The folder-ownership lookup, in SQL. The port's default reads every
    /// title in the library and lets the caller sift them; a library scan asks
    /// this once per folder it touches, so that read was the heaviest
    /// statement of a scan. `folder_path` is compared against the caller's
    /// candidate spellings of the folder, which is a narrowing filter — the
    /// caller still decides with `folder_paths_match`.
    async fn list_folder_path_owner_candidates(
        &self,
        library_id: &str,
        exclude_title_id: &str,
        match_candidates: &[String],
    ) -> AppResult<Vec<TitleDeletePreviewInfo>> {
        if match_candidates.is_empty() {
            return Ok(Vec::new());
        }
        let (predicate, candidate_args) =
            folder_path_owner_predicate(match_candidates, cfg!(windows));
        let sql = format!(
            "SELECT id, library_id, name, facet, folder_path FROM titles \
             WHERE library_id = {{}} AND id <> {{}} AND {predicate} \
             ORDER BY LOWER(name), id"
        );
        let mut args = vec![
            SqlArg::Text(library_id.to_string()),
            SqlArg::Text(exclude_title_id.to_string()),
        ];
        args.extend(candidate_args);

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        rows.iter().map(delete_preview_info_from_row).collect()
    }

    /// One scalar, in SQL. The port's default reads every title row in the
    /// library to count them, which is the wrong shape for a fact resolved on
    /// the submit path with the requester waiting.
    async fn count_titles_in_library(&self, library_id: &str) -> AppResult<u64> {
        let library_id = library_id.trim();
        if library_id.is_empty() {
            return Ok(0);
        }
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS title_count FROM titles WHERE library_id = {}",
            &[SqlArg::Text(library_id.to_string())],
        )
        .await?;
        Ok(row
            .map(|row| row.i64("title_count"))
            .transpose()?
            .unwrap_or(0)
            .max(0) as u64)
    }

    async fn count_by_quality_profile_id(&self, profile_id: &str) -> AppResult<u64> {
        let profile_id = profile_id.trim();
        if profile_id.is_empty() {
            return Ok(0);
        }
        // `idx_titles_quality_profile_id` serves the lowered comparison.
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS title_count FROM titles \
              WHERE LOWER(quality_profile_id) = LOWER({})",
            &[SqlArg::Text(profile_id.to_string())],
        )
        .await?;
        Ok(row
            .map(|row| row.i64("title_count"))
            .transpose()?
            .unwrap_or(0)
            .max(0) as u64)
    }

    async fn list_title_tag_definitions(&self) -> AppResult<Vec<TitleTagDefinitionSummary>> {
        let sql = format!(
            "SELECT {TITLE_TAG_DEFINITION_COLUMNS},
                    (SELECT COUNT(*)
                       FROM title_tags
                      WHERE title_tags.tag_id = tag_definition.id) AS title_count,
                    (SELECT COUNT(*)
                       FROM series_movie_link_tags
                      WHERE series_movie_link_tags.tag_id = tag_definition.id) AS series_movie_count
               FROM title_tag_definitions AS tag_definition
              ORDER BY tag_definition.label"
        );
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &[]).await?;
        rows.iter()
            .map(|row| {
                Ok(TitleTagDefinitionSummary {
                    definition: decode_title_tag_definition(row)?,
                    title_count: row.i64("title_count")?.max(0) as u64,
                    series_movie_count: row.i64("series_movie_count")?.max(0) as u64,
                })
            })
            .collect()
    }

    async fn list_title_tag_labels(&self) -> AppResult<Vec<String>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT label FROM title_tag_definitions ORDER BY label",
            &[],
        )
        .await?;
        rows.iter().map(|row| row.text("label")).collect()
    }

    async fn get_title_tag_definition(&self, id: &str) -> AppResult<Option<TitleTagDefinition>> {
        let sql = format!(
            "SELECT {TITLE_TAG_DEFINITION_COLUMNS}
               FROM title_tag_definitions AS tag_definition
              WHERE tag_definition.id = {{}}"
        );
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .as_ref()
        .map(decode_title_tag_definition)
        .transpose()
    }

    async fn create_title_tag_definition(
        &self,
        definition: &TitleTagDefinition,
    ) -> AppResult<TitleTagDefinition> {
        let definition = definition.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "create_title_tag_definition", move |tx| {
            let definition = definition.clone();
            Box::pin(async move {
                if load_title_tag_definition_by_label_tx(tx, &definition.label)
                    .await?
                    .is_some()
                {
                    return Err(duplicate_title_tag_label_error(&definition.label));
                }
                tx.execute(
                    "INSERT INTO title_tag_definitions
                         (id, label, description, created_by, created_at, updated_at)
                     VALUES ({}, {}, {}, {}, {}, {})",
                    &[
                        SqlArg::Text(definition.id.clone()),
                        SqlArg::Text(definition.label.clone()),
                        SqlArg::OptText(definition.description.clone()),
                        SqlArg::OptText(definition.created_by.clone()),
                        SqlArg::Timestamp(definition.created_at),
                        SqlArg::Timestamp(definition.updated_at),
                    ],
                )
                .await?;
                load_title_tag_definition_tx_or_not_found(tx, &definition.id).await
            })
        })
        .await
    }

    async fn update_title_tag_definition(
        &self,
        id: &str,
        label: Option<String>,
        description: Option<Option<String>>,
        updated_at: DateTime<Utc>,
    ) -> AppResult<(TitleTagDefinition, TitleTagMembershipCounts)> {
        let id = id.to_string();
        let (definition, renamed) = SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_title_tag_definition",
            move |tx| {
                let id = id.clone();
                let label = label.clone();
                let description = description.clone();
                Box::pin(async move {
                    let existing = load_title_tag_definition_tx_or_not_found(tx, &id).await?;
                    let next_label = label.clone().unwrap_or_else(|| existing.label.clone());
                    if next_label != existing.label
                        && let Some(conflict) =
                            load_title_tag_definition_by_label_tx(tx, &next_label).await?
                        && conflict.id != existing.id
                    {
                        return Err(duplicate_title_tag_label_error(&next_label));
                    }

                    tx.execute(
                        "UPDATE title_tag_definitions
                        SET label = {}, description = {}, updated_at = {}
                      WHERE id = {}",
                        &[
                            SqlArg::Text(next_label.clone()),
                            SqlArg::OptText(
                                description
                                    .clone()
                                    .unwrap_or_else(|| existing.description.clone()),
                            ),
                            SqlArg::Timestamp(updated_at),
                            SqlArg::Text(existing.id.clone()),
                        ],
                    )
                    .await?;

                    Ok((
                        load_title_tag_definition_tx_or_not_found(tx, &existing.id).await?,
                        next_label != existing.label,
                    ))
                })
            },
        )
        .await?;
        // Membership is stored by id, so the rename wrote no membership row;
        // the counts are for the reply only.
        let membership = if renamed {
            self.title_tag_membership_counts(&definition.id).await?
        } else {
            TitleTagMembershipCounts::default()
        };
        Ok((definition, membership))
    }

    async fn delete_title_tag_definition(
        &self,
        id: &str,
    ) -> AppResult<(TitleTagDefinition, TitleTagMembershipCounts)> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_title_tag_definition", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                let existing = load_title_tag_definition_tx_or_not_found(tx, &id).await?;
                let titles = tx
                    .execute(
                        "DELETE FROM title_tags WHERE tag_id = {}",
                        &[SqlArg::Text(existing.id.clone())],
                    )
                    .await?;
                let series_movies = tx
                    .execute(
                        "DELETE FROM series_movie_link_tags WHERE tag_id = {}",
                        &[SqlArg::Text(existing.id.clone())],
                    )
                    .await?;
                tx.execute(
                    "DELETE FROM title_tag_definitions WHERE id = {}",
                    &[SqlArg::Text(existing.id.clone())],
                )
                .await?;
                Ok((
                    existing,
                    TitleTagMembershipCounts {
                        titles,
                        series_movies,
                    },
                ))
            })
        })
        .await
    }

    async fn update_user_tags(
        &self,
        title_id: &str,
        add: &[String],
        remove: &[String],
    ) -> AppResult<Title> {
        let title_id = title_id.to_string();
        let add = add.to_vec();
        let remove = remove.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "update_title_user_tags", move |tx| {
            let title_id = title_id.clone();
            let add = add.clone();
            let remove = remove.clone();
            Box::pin(async move {
                // Read-modify-write inside the transaction, never a whole-bag
                // replace from a value the caller read earlier: two concurrent
                // tag saves must not lose each other's half.
                let mut title = load_title_canonical_tx_or_not_found(tx, &title_id, true).await?;
                apply_user_tag_patch(&mut title.tags, &add, &remove)?;
                persist_title_tx(
                    tx,
                    &title,
                    HydrationStateWrite::Preserve,
                    MissingLabels::Register(&add),
                )
                .await?;
                load_title_tx_or_not_found(tx, &title_id, true).await
            })
        })
        .await
    }

    async fn set_library_layout_applied(&self, title_id: &str) -> AppResult<bool> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "set_library_layout_applied", move |tx| {
            let title_id = title_id.clone();
            Box::pin(async move { set_library_layout_applied_tx(tx, &title_id, true).await })
        })
        .await
    }

    async fn set_library_layout_applied_for_titles(&self, title_ids: &[String]) -> AppResult<()> {
        if title_ids.is_empty() {
            return Ok(());
        }
        let title_ids = title_ids.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_library_layout_applied_for_titles",
            move |tx| {
                let title_ids = title_ids.clone();
                Box::pin(async move {
                    for title_id in &title_ids {
                        set_library_layout_applied_tx(tx, title_id, true).await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_without_external_ids(
        &self,
        facet: Option<MediaFacet>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        self.list_internal(
            facet,
            None,
            query,
            PersistedTitleReadMode::Presentation,
            false,
            true,
        )
        .await
    }

    /// The projection-aware read. Everything else on this store is a fixed
    /// projection over the same query; this one lets the caller drop the
    /// canonical-tag hydration it does not use and, for an unfiltered list,
    /// the columns it does not read.
    async fn list_with_projection(
        &self,
        facet: Option<MediaFacet>,
        library_ids: Option<&[String]>,
        query: Option<String>,
        projection: TitleListProjection,
    ) -> AppResult<Vec<Title>> {
        if query.is_none()
            && !projection.include_external_ids
            && projection.row != scryer_application::TitleRowProjection::ALL
        {
            if matches!(library_ids, Some(library_ids) if library_ids.is_empty()) {
                return Ok(Vec::new());
            }
            let columns = TITLE_COLUMNS
                .split(',')
                .map(str::trim)
                .filter(|column| title_column_selected(column, projection))
                .collect::<Vec<_>>()
                .join(", ");
            let (sql, args) = build_title_list_sql_selecting(&columns, facet, library_ids);
            let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
            let base_path = normalized_base_path();
            let mut titles = rows
                .iter()
                .filter_map(|row| {
                    title_from_projection_row(
                        &SelectedTitleRow {
                            row,
                            projection,
                            child_lists: ChildLists::InRow,
                        },
                        PersistedTitleReadMode::Presentation,
                        false,
                        &base_path,
                    )
                    .transpose()
                })
                .collect::<AppResult<Vec<_>>>()?;
            if projection.include_canonical_tags {
                attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
            }
            return Ok(titles);
        }
        self.list_internal(
            facet,
            library_ids,
            query,
            PersistedTitleReadMode::Presentation,
            projection.include_external_ids,
            projection.include_canonical_tags,
        )
        .await
    }

    async fn list_delete_preview_info(&self) -> AppResult<Vec<TitleDeletePreviewInfo>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, library_id, name, facet, folder_path FROM titles ORDER BY id",
            &[],
        )
        .await?;

        rows.iter().map(delete_preview_info_from_row).collect()
    }

    async fn list_page_after_id(
        &self,
        after_id: Option<String>,
        limit: usize,
    ) -> AppResult<Vec<Title>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        self.title_page_after_id(after_id, &[], &[], limit).await
    }

    async fn list_page_after_id_in_libraries(
        &self,
        after_id: Option<String>,
        library_ids: &[String],
        excluded_facets: &[MediaFacet],
        limit: usize,
    ) -> AppResult<Vec<Title>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        if library_ids.is_empty() && excluded_facets.is_empty() {
            return self.list_page_after_id(after_id, limit).await;
        }
        self.title_page_after_id(after_id, library_ids, excluded_facets, limit)
            .await
    }

    async fn update_title_artwork_urls(&self, updates: &[TitleArtworkUrlUpdate]) -> AppResult<u64> {
        if updates.is_empty() {
            return Ok(0);
        }
        let updates = updates.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "update_title_artwork_urls", move |tx| {
            let updates = updates.clone();
            Box::pin(async move {
                let mut changed = 0_u64;
                let (with_artworks, updates): (Vec<_>, Vec<_>) = updates
                    .into_iter()
                    .partition(|update| update.artworks.is_some());
                if !with_artworks.is_empty() {
                    let sets = with_artworks
                        .iter()
                        .map(|update| TitleArtworkSet {
                            title_id: &update.title_id,
                            listings: update.artworks.as_deref().unwrap_or_default(),
                            poster_url: update.poster_url.as_deref(),
                            background_url: update.background_url.as_deref(),
                        })
                        .collect::<Vec<_>>();
                    changed += replace_and_resolve_title_artworks_tx(tx, &sets).await?;
                }
                for update in updates {
                    let rows = tx
                        .execute(
                            "UPDATE titles
                                SET poster_local_path = CASE
                                        WHEN COALESCE(poster_url, '') <> COALESCE({}, '') THEN NULL
                                        ELSE poster_local_path
                                    END,
                                    poster_url = {},
                                    background_local_path = CASE
                                        WHEN COALESCE(background_url, '') <> COALESCE({}, '') THEN NULL
                                        ELSE background_local_path
                                    END,
                                    background_url = {}
                              WHERE id = {}
                                AND (
                                    COALESCE(poster_url, '') <> COALESCE({}, '')
                                    OR COALESCE(background_url, '') <> COALESCE({}, '')
                                )",
                            &[
                                SqlArg::OptText(update.poster_url.clone()),
                                SqlArg::OptText(update.poster_url.clone()),
                                SqlArg::OptText(update.background_url.clone()),
                                SqlArg::OptText(update.background_url.clone()),
                                SqlArg::Text(update.title_id.clone()),
                                SqlArg::OptText(update.poster_url),
                                SqlArg::OptText(update.background_url),
                            ],
                        )
                        .await?;
                    changed += rows;
                }
                Ok(changed)
            })
        })
        .await
    }

    async fn list_for_libraries(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        self.list_internal(
            facet,
            Some(library_ids),
            query,
            PersistedTitleReadMode::Presentation,
            true,
            true,
        )
        .await
    }

    async fn list_catalog_owned_title_records(
        &self,
        library_ids: &[String],
    ) -> AppResult<Vec<CatalogOwnedTitleRecord>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT titles.id AS title_id,
                    titles.facet AS facet,
                    titles.imdb_id AS imdb_id,
                    external_ids.source AS external_source,
                    external_ids.external_id AS external_id
               FROM titles
               LEFT JOIN title_external_ids external_ids
                 ON external_ids.title_id = titles.id
              WHERE titles.library_id IN ({placeholders})
              ORDER BY titles.id ASC, external_ids.source ASC, external_ids.external_id ASC"
        );
        let args = library_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        catalog_owned_title_records_from_rows(rows)
    }

    async fn list_catalog_owned_title_records_matching(
        &self,
        library_ids: &[String],
        probe: &CatalogOwnedProbe,
    ) -> AppResult<Vec<CatalogOwnedTitleRecord>> {
        if library_ids.is_empty() || probe.is_empty() {
            return Ok(Vec::new());
        }
        let postgres = matches!(self.datastore, StoreDatastore::Postgres { .. });
        let sql = catalog_owned_title_records_matching_sql(postgres, library_ids.len());
        let args = owned_probe::probe_args(probe)
            .into_iter()
            .chain(library_ids.iter().cloned().map(SqlArg::Text))
            .collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        catalog_owned_title_records_from_rows(rows)
    }

    /// One statement over the catalog's own filter predicate, reading only the
    /// id: the same indexes serve it as serve the catalog page.
    async fn list_title_ids_matching_catalog_filter(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        filter: TitleCatalogFilter,
    ) -> AppResult<Vec<String>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }
        let dialect = title_catalog_dialect_for_datastore(&self.datastore);
        if filter.title_ids.is_empty() {
            let (where_sql, args) =
                build_title_catalog_where_sql(facet, library_ids, None, &filter, dialect);
            let sql = format!("SELECT titles.id FROM titles WHERE {where_sql}");
            return SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
                .await?
                .iter()
                .map(|row| row.text("id"))
                .collect();
        }
        // The candidate ids share each statement with the filter's own binds,
        // so a chunk holds what the engine's limit leaves after those.
        let (_, other_args) = build_title_catalog_where_sql(
            facet.clone(),
            library_ids,
            None,
            &TitleCatalogFilter {
                title_ids: Vec::new(),
                ..filter.clone()
            },
            dialect,
        );
        let limit = max_binds(&self.datastore.read_exec());
        let room = limit.saturating_sub(other_args.len()).max(1);
        let (candidates, per_statement) =
            id_list_statements(&filter.title_ids, 1, other_args.len(), limit, room);
        let mut matching = Vec::new();
        for chunk in candidates.chunks(per_statement) {
            let chunk_filter = TitleCatalogFilter {
                title_ids: chunk.to_vec(),
                ..filter.clone()
            };
            let (where_sql, args) = build_title_catalog_where_sql(
                facet.clone(),
                library_ids,
                None,
                &chunk_filter,
                dialect,
            );
            let sql = format!("SELECT titles.id FROM titles WHERE {where_sql}");
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                matching.push(row.text("id")?);
            }
        }
        Ok(matching)
    }

    /// Two ids at most are read here. With two the reader runs the catalog
    /// predicate inside its own statement, so the matches are never listed.
    async fn title_catalog_match(
        &self,
        library_ids: &[String],
        filter: TitleCatalogFilter,
    ) -> AppResult<TitleCatalogMatch> {
        if library_ids.is_empty() {
            return Ok(TitleCatalogMatch::Ids(Vec::new()));
        }
        if !filter.title_ids.is_empty() {
            // Chosen titles are bound as ids, which the id read splits to
            // stay inside the bind limit; the list is already the scope.
            return Ok(TitleCatalogMatch::Ids(
                self.list_title_ids_matching_catalog_filter(None, library_ids, filter)
                    .await?,
            ));
        }
        let dialect = title_catalog_dialect_for_datastore(&self.datastore);
        let (where_sql, args) =
            build_title_catalog_where_sql(None, library_ids, None, &filter, dialect);
        let probe = format!("SELECT titles.id FROM titles WHERE {where_sql} LIMIT 2");
        let first = SqlRuntime::fetch_all(self.datastore.read_exec(), &probe, &args)
            .await?
            .iter()
            .map(|row| row.text("id"))
            .collect::<AppResult<Vec<_>>>()?;
        if first.len() < 2 {
            return Ok(TitleCatalogMatch::Ids(first));
        }
        Ok(TitleCatalogMatch::Predicate(TitleSqlPredicate::new(
            TitleSqlCondition {
                sql: where_sql,
                args,
            },
        )))
    }

    /// Served by `idx_titles_library_name` (`library_id, lower(name), id`),
    /// which covers the filter, the order and the id.
    async fn list_title_ids_after(
        &self,
        library_id: Option<&str>,
        after: &str,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        let limit = SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX));
        let (sql, args) = match library_id {
            Some(library_id) => (
                "SELECT id FROM titles WHERE id > {} AND library_id = {} ORDER BY id LIMIT {}",
                vec![
                    SqlArg::Text(after.to_string()),
                    SqlArg::Text(library_id.to_string()),
                    limit,
                ],
            ),
            None => (
                "SELECT id FROM titles WHERE id > {} ORDER BY id LIMIT {}",
                vec![SqlArg::Text(after.to_string()), limit],
            ),
        };
        SqlRuntime::fetch_all(self.datastore.read_exec(), sql, &args)
            .await?
            .iter()
            .map(|row| row.text("id"))
            .collect()
    }

    async fn list_title_ids_for_libraries(
        &self,
        library_ids: &[String],
        limit: Option<usize>,
    ) -> AppResult<Vec<String>> {
        if library_ids.is_empty() || limit == Some(0) {
            return Ok(Vec::new());
        }
        let mut sql = format!(
            "SELECT id FROM titles WHERE library_id IN ({}) ORDER BY LOWER(name), id",
            vec!["{}"; library_ids.len()].join(", ")
        );
        let mut args = library_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        if let Some(limit) = limit {
            sql.push_str(" LIMIT {}");
            args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        }
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("id"))
            .collect()
    }

    async fn list_for_libraries_without_external_ids(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        self.list_internal(
            facet,
            Some(library_ids),
            query,
            PersistedTitleReadMode::Presentation,
            false,
            true,
        )
        .await
    }

    async fn list_for_libraries_catalog(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        query: Option<String>,
        filter: TitleCatalogFilter,
        sort: TitleCatalogSort,
        limit: usize,
        offset: usize,
        projection: scryer_application::TitleListProjection,
        aggregates: scryer_application::TitleCatalogAggregates,
    ) -> AppResult<TitleCatalogResult> {
        if library_ids.is_empty() {
            return Ok(TitleCatalogResult {
                items: Vec::new(),
                limit,
                offset,
                has_more: false,
                total_count: 0,
                filter_counts: TitleCatalogFilterCounts::default(),
                managed_bytes: 0,
            });
        }

        let resolved_search = crate::queries::title_search::ResolvedTitleSearch::resolve(
            self.fuzzy.as_deref(),
            facet.clone(),
            query.as_deref(),
        )
        .await?;
        let query = resolved_search.as_ref();
        let (filter_counts, total_count) = if aggregates.filter_counts {
            let (counts, total) = fetch_title_catalog_filter_counts(
                &self.datastore,
                facet.clone(),
                library_ids,
                query,
                &filter,
                aggregates.file_state_counts,
            )
            .await?;
            (counts, if aggregates.total_count { total } else { 0 })
        } else if aggregates.total_count {
            let total = fetch_title_catalog_count(
                &self.datastore,
                facet.clone(),
                library_ids,
                query,
                &filter,
            )
            .await?;
            (TitleCatalogFilterCounts::default(), total)
        } else {
            (TitleCatalogFilterCounts::default(), 0)
        };
        let managed_bytes = if aggregates.managed_bytes {
            fetch_title_catalog_managed_bytes(
                &self.datastore,
                facet.clone(),
                library_ids,
                query,
                &filter,
            )
            .await?
        } else {
            0
        };

        if limit == 0 {
            return Ok(TitleCatalogResult {
                items: Vec::new(),
                limit,
                offset,
                has_more: false,
                total_count,
                filter_counts,
                managed_bytes,
            });
        }

        let (page_sql, page_args) = build_title_catalog_page_sql(
            facet,
            library_ids,
            query,
            &filter,
            sort,
            limit.saturating_add(1),
            offset,
            title_catalog_dialect_for_datastore(&self.datastore),
            projection,
        );
        let mut rows =
            SqlRuntime::fetch_all(self.datastore.read_exec(), &page_sql, &page_args).await?;
        let has_more = rows.len() > limit;
        rows.truncate(limit);
        let base_path = normalized_base_path();
        let mut items = rows
            .iter()
            .filter_map(|row| {
                title_from_projection_row(
                    &SelectedTitleRow {
                        row,
                        projection,
                        child_lists: ChildLists::ReadAfter,
                    },
                    PersistedTitleReadMode::Presentation,
                    projection.include_external_ids,
                    &base_path,
                )
                .transpose()
            })
            .collect::<AppResult<Vec<_>>>()?;
        if projection.row.tags {
            attach_title_child_lists(&self.datastore, &mut items).await?;
        }
        if projection.include_canonical_tags {
            attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut items).await?;
        }

        Ok(TitleCatalogResult {
            items,
            limit,
            offset,
            has_more,
            total_count,
            filter_counts,
            managed_bytes,
        })
    }

    async fn list_library_managed_bytes(
        &self,
        library_ids: &[String],
    ) -> AppResult<Vec<scryer_application::LibraryManagedBytes>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }
        // A library's titles all sit in the one statement that binds its id,
        // so a chunk never splits a library's total.
        let (library_ids, per_statement) = id_list_statements(
            library_ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            TITLE_ID_LIST_BIND_CHUNK,
        );
        let mut totals = Vec::new();
        for chunk in library_ids.chunks(per_statement) {
            totals.extend(fetch_library_managed_bytes(&self.datastore, chunk).await?);
        }
        Ok(totals)
    }

    async fn list_library_root_managed_bytes(
        &self,
        library_ids: &[String],
    ) -> AppResult<Vec<scryer_application::LibraryRootManagedBytes>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }
        // A library's titles all sit in the one statement that binds its id,
        // so a chunk never splits a library's roots.
        let (library_ids, per_statement) = id_list_statements(
            library_ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            TITLE_ID_LIST_BIND_CHUNK,
        );
        let mut totals = Vec::new();
        for chunk in library_ids.chunks(per_statement) {
            totals.extend(fetch_library_root_managed_bytes(&self.datastore, chunk).await?);
        }
        Ok(totals)
    }

    async fn title_catalog_filter_options(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        root_folder_ids: &[String],
    ) -> AppResult<TitleCatalogFilterOptions> {
        fetch_title_catalog_filter_options(&self.datastore, facet, library_ids, root_folder_ids)
            .await
    }

    async fn title_catalog_value_options(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        root_folder_ids: &[String],
        field: TitleCatalogValueField,
    ) -> AppResult<Vec<String>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }
        let (scope_sql, scope_args) =
            build_title_catalog_options_scope_sql(facet, library_ids, root_folder_ids);
        let sql = catalog_conditions::value_options_sql(
            field,
            title_catalog_dialect_for_datastore(&self.datastore),
            &scope_sql,
            TITLE_CATALOG_VALUE_OPTION_LIMIT,
        );
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &scope_args).await?;
        rows.iter().map(|row| row.text("value")).collect()
    }

    async fn list_by_external_ids(&self, source: &str, values: &[String]) -> AppResult<Vec<Title>> {
        if values.is_empty() {
            return Ok(Vec::new());
        }

        let requested_values = std::iter::repeat_n("({}, {})", values.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "WITH requested(request_ordinal, external_id) AS (
                 VALUES {requested_values}
             ),
             matched_title_ids AS (
                 SELECT requested.request_ordinal,
                        title_external_ids.title_id
                   FROM requested
                   JOIN title_external_ids
                     ON LOWER(title_external_ids.source) = LOWER({{}})
                    AND title_external_ids.external_id = requested.external_id
             ),
             deduped AS (
                 SELECT MIN(request_ordinal) AS first_request_ordinal,
                        title_id
                   FROM matched_title_ids
                  GROUP BY title_id
             )
             SELECT {TITLE_COLUMNS}
               FROM titles
               JOIN deduped ON deduped.title_id = titles.id
              ORDER BY deduped.first_request_ordinal, id"
        );
        let mut args = Vec::with_capacity(values.len() * 2 + 1);
        for (ordinal, value) in values.iter().enumerate() {
            args.push(SqlArg::I64(ordinal as i64));
            args.push(SqlArg::Text(value.clone()));
        }
        args.push(SqlArg::Text(source.to_string()));

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut titles =
            decode_runtime_title_rows(&rows, PersistedTitleReadMode::Presentation, true)?;
        attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        Ok(titles)
    }

    async fn list_by_external_id_lookups(
        &self,
        lookups: &[TitleExternalIdLookup],
    ) -> AppResult<Vec<TitleExternalIdLookupMatch>> {
        if lookups.is_empty() {
            return Ok(Vec::new());
        }

        let requested_values = std::iter::repeat_n("({}, {}, {})", lookups.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "WITH requested(lookup_index, source, external_id) AS (
                 VALUES {requested_values}
             ),
             matched_title_ids AS (
                 SELECT requested.lookup_index,
                        title_external_ids.title_id
                   FROM requested
                   JOIN title_external_ids
                     ON LOWER(title_external_ids.source) = LOWER(requested.source)
                    AND title_external_ids.external_id = requested.external_id
             )
             SELECT matched_title_ids.lookup_index AS lookup_index,
                    {TITLE_COLUMNS}
               FROM titles
               JOIN matched_title_ids ON matched_title_ids.title_id = titles.id
              ORDER BY matched_title_ids.lookup_index ASC,
                       titles.id ASC"
        );
        let mut args = Vec::with_capacity(lookups.len() * 3);
        for lookup in lookups {
            args.push(SqlArg::I64(lookup.lookup_index as i64));
            args.push(SqlArg::Text(lookup.source.clone()));
            args.push(SqlArg::Text(lookup.external_id.clone()));
        }

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let base_path = normalized_base_path();
        let mut matches = Vec::with_capacity(rows.len());
        for row in &rows {
            let Some(title) = title_from_projection_row(
                row,
                PersistedTitleReadMode::Presentation,
                true,
                &base_path,
            )?
            else {
                continue;
            };
            matches.push(TitleExternalIdLookupMatch {
                lookup_index: row.i64("lookup_index")? as usize,
                title,
            });
        }
        let title_ids = matches
            .iter()
            .map(|matched| matched.title.id.clone())
            .collect::<Vec<_>>();
        let tags_by_title =
            load_title_metadata_tags(self.datastore.read_exec(), &title_ids).await?;
        for matched in &mut matches {
            if let Some(tags) = tags_by_title.get(&matched.title.id) {
                matched.title.canonical_tags = tags.clone();
            }
        }
        Ok(matches)
    }

    async fn list_for_matching(
        &self,
        facet: Option<MediaFacet>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        // A matching read exists to index every title by name, alias and
        // external id so a release or a scanned file can be attributed. Nothing
        // downstream of it looks at canonical metadata tags, and it is the
        // all-title read that the scan, RSS and subtitle cycles each repeat, so
        // it must not drag the tag join along.
        self.list_internal(
            facet,
            None,
            query,
            PersistedTitleReadMode::Matching,
            true,
            false,
        )
        .await
    }

    /// The exact lane of release and import resolution, answered from the
    /// persisted projection instead of a catalog-sized map held per process.
    async fn find_titles_by_lookup_keys(&self, keys: &[String]) -> AppResult<Vec<Title>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = std::iter::repeat_n("{}", keys.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT DISTINCT title_id FROM title_search_terms \
             WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
             AND literal_term IN ({placeholders})"
        );
        let args = keys.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let ids = rows
            .iter()
            .map(|row| row.text("title_id"))
            .collect::<AppResult<Vec<_>>>()?;
        self.titles_for_matching_by_ids(&ids).await
    }

    /// The name index is read first, by its (kind, literal) key; only the
    /// titles it finds are looked up.
    async fn unreadable_title_years_by_lookup_keys(
        &self,
        keys: &[String],
    ) -> AppResult<Vec<Option<i32>>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let sql = format!(
            "SELECT id, year FROM titles \
             WHERE monitored = {{}} \
             AND id IN (SELECT title_id FROM title_search_terms \
                        WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
                        AND literal_term IN ({}) \
                        AND facet NOT IN ('anime', 'movie', 'series'))",
            sql_placeholders(keys.len())
        );
        let mut args = vec![SqlArg::Bool(true)];
        args.extend(keys.iter().cloned().map(SqlArg::Text));
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.opt_i32("year"))
            .collect()
    }

    async fn may_hold_unreadable_titles(&self) -> AppResult<bool> {
        Ok(SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            crate::media::overlays::UNREADABLE_FACET_EXISTS_SQL,
            &[],
        )
        .await?
        .is_some())
    }

    async fn find_titles_by_lookup_key_shapes(&self, keys: &[String]) -> AppResult<Vec<Title>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = std::iter::repeat_n("{}", keys.len())
            .collect::<Vec<_>>()
            .join(", ");
        // One indexed SELECT per key column. ORed into one predicate, SQLite
        // narrows on term_kind alone and reads every name and alias row.
        let sql = format!(
            "SELECT title_id FROM title_search_terms \
             WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
             AND literal_term IN ({placeholders}) \
             UNION \
             SELECT title_id FROM title_search_terms \
             WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
             AND stripped_year_key IN ({placeholders})"
        );
        let mut args = keys.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        args.extend(keys.iter().cloned().map(SqlArg::Text));
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let ids = rows
            .iter()
            .map(|row| row.text("title_id"))
            .collect::<AppResult<Vec<_>>>()?;
        self.titles_for_matching_by_ids(&ids).await
    }

    async fn monitored_library_scopes(&self) -> AppResult<Vec<(String, MediaFacet)>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT DISTINCT library_id, facet FROM titles WHERE monitored = TRUE \
             ORDER BY library_id, facet",
            &[],
        )
        .await?;
        // Same library and facet values the full title decode yields: a NULL
        // library falls back to the facet's default library.
        let mut scopes = Vec::with_capacity(rows.len());
        for row in &rows {
            let Some(facet) = readable_facet(row)? else {
                continue;
            };
            let library_id = row
                .opt_text("library_id")?
                .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet));
            scopes.push((library_id, facet));
        }
        scryer_application::sort_library_scopes(&mut scopes);
        scopes.dedup();
        Ok(scopes)
    }

    async fn find_titles_by_external_id(&self, source: &str, value: &str) -> AppResult<Vec<Title>> {
        let value = value.trim();
        if value.is_empty() {
            return Ok(Vec::new());
        }
        // Writers store the source lowercased and the id trimmed, so only the
        // id's case is left to compare loosely, through its own index.
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            FIND_TITLES_BY_EXTERNAL_ID_SQL,
            &[
                SqlArg::Text(source.trim().to_ascii_lowercase()),
                SqlArg::Text(value.to_string()),
            ],
        )
        .await?;
        let ids = rows
            .iter()
            .map(|row| row.text("title_id"))
            .collect::<AppResult<Vec<_>>>()?;
        self.titles_for_matching_by_ids(&ids).await
    }

    /// One grouped read over the year-stripped key column. The in-memory
    /// version of this was a map from every lookup key in the library to the
    /// titles claiming it, rebuilt whenever anything in the catalog changed.
    async fn lookup_keys_claimed_by_other_titles(
        &self,
        title_id: &str,
        keys: &[String],
    ) -> AppResult<Vec<String>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let shapes = keys
            .iter()
            .map(|key| scryer_domain::title_spelling::strip_trailing_year(key).to_string())
            .collect::<std::collections::BTreeSet<_>>();
        let placeholders = std::iter::repeat_n("{}", shapes.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT stripped_year_key, COUNT(*) AS claims FROM title_search_terms \
             WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
             AND title_id <> {{}} AND stripped_year_key IN ({placeholders}) \
             GROUP BY stripped_year_key"
        );
        let mut args = vec![SqlArg::Text(title_id.to_string())];
        args.extend(shapes.iter().cloned().map(SqlArg::Text));
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut claimed = std::collections::HashSet::new();
        for row in &rows {
            if row.i64("claims")? > 0 {
                claimed.insert(row.text("stripped_year_key")?);
            }
        }
        Ok(keys
            .iter()
            .filter(|key| claimed.contains(scryer_domain::title_spelling::strip_trailing_year(key)))
            .cloned()
            .collect())
    }

    async fn find_title_name_candidates(
        &self,
        query: scryer_application::TitleNameBucketQuery<'_>,
    ) -> AppResult<Vec<scryer_application::TitleNameCandidate>> {
        Ok(self
            .find_title_name_candidates_batch(std::slice::from_ref(&query))
            .await?
            .pop()
            .unwrap_or_default())
    }

    async fn find_title_name_candidates_batch(
        &self,
        queries: &[scryer_application::TitleNameBucketQuery<'_>],
    ) -> AppResult<Vec<Vec<scryer_application::TitleNameCandidate>>> {
        const CANDIDATE_COLUMNS: &str =
            "title_id, facet, raw_term, literal_term, match_term, match_year, language_tag";

        // The bounded-distance lane is not SQL at all: the fuzzy index
        // answers "within n edits of" and hands back term ids, and the
        // candidate columns are read from the same projection row the
        // equality lanes read, so a candidate is the same thing whichever
        // lane found it. The index must be complete before ambiguity is
        // evaluated; the batch checks that once and searches one generation
        // for every bucket.
        let fuzzy_queries = queries
            .iter()
            .enumerate()
            .filter_map(|(position, query)| {
                query.typo_distance.map(|distance| {
                    (
                        position,
                        scryer_infrastructure_library_search::fuzzy::ResolverFuzzyQuery {
                            facet: query.facet,
                            script: query.script,
                            numbers_key: query.numbers_key,
                            match_term: query.match_term,
                            distance,
                            limit: query.limit.max(0) as usize,
                        },
                    )
                })
            })
            .collect::<Vec<_>>();
        let mut fuzzy_term_ids = vec![Vec::new(); queries.len()];
        if !fuzzy_queries.is_empty() {
            let fuzzy = self
                .fuzzy
                .as_deref()
                .ok_or_else(|| AppError::Repository("title fuzzy index is not attached".into()))?;
            let (positions, fuzzy_queries): (Vec<_>, Vec<_>) = fuzzy_queries.into_iter().unzip();
            let found = fuzzy.resolver_candidates_batch(&fuzzy_queries).await?;
            for (position, term_ids) in positions.into_iter().zip(found) {
                fuzzy_term_ids[position] = term_ids;
            }
        }

        // The equality lanes, uncapped: a romanization or a locale-equal
        // spelling is not a bounded edit distance, so no length band can stand
        // in for them. Every query's lanes go into as few UNION ALL statements
        // as the bind and compound-select ceilings allow; each lane keeps its
        // own WHERE, and therefore its own index plan, and tags its rows with
        // the query they answer. Rows come back lane by lane, so each query
        // sees its rows in the order its own statement would return them.
        let mut equality = vec![Vec::new(); queries.len()];
        let mut next = 0;
        while next < queries.len() {
            let mut lanes = Vec::new();
            let mut args = Vec::new();
            while next < queries.len() {
                let (query_lanes, query_args) =
                    title_name_equality_lanes(&queries[next], Some(next));
                if !lanes.is_empty()
                    && (args.len() + query_args.len() > MATCHING_BATCH_BIND_LIMIT
                        || lanes.len() + query_lanes.len() > MATCHING_BATCH_LANE_LIMIT)
                {
                    break;
                }
                lanes.extend(query_lanes);
                args.extend(query_args);
                next += 1;
            }
            let sql = lanes.join(" UNION ALL ");
            for row in &SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                let position = usize::try_from(row.i64("batch_position")?)
                    .map_err(|_| AppError::Repository("invalid batch position".into()))?;
                equality
                    .get_mut(position)
                    .ok_or_else(|| AppError::Repository("batch position out of range".into()))?
                    .push(title_name_candidate_from_row(row)?);
            }
        }

        // The fuzzy lane's term ids, hydrated once for the whole batch from
        // the same projection rows the equality lanes read. Each query then
        // takes its own ids in ascending term id order, the order its own
        // `term_id IN (...)` read returned them in.
        let distinct_term_ids = fuzzy_term_ids
            .iter()
            .flatten()
            .copied()
            .collect::<BTreeSet<i64>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut hydrated = std::collections::HashMap::with_capacity(distinct_term_ids.len());
        for chunk in distinct_term_ids.chunks(MATCHING_BATCH_BIND_LIMIT) {
            let hydrate_sql = format!(
                "SELECT term_id, {CANDIDATE_COLUMNS} FROM title_search_terms \
                 WHERE term_id IN ({})",
                sql_placeholders(chunk.len())
            );
            let hydrate_args = chunk.iter().copied().map(SqlArg::I64).collect::<Vec<_>>();
            for row in
                &SqlRuntime::fetch_all(self.datastore.read_exec(), &hydrate_sql, &hydrate_args)
                    .await?
            {
                hydrated.insert(row.i64("term_id")?, title_name_candidate_from_row(row)?);
            }
        }

        let mut results = Vec::with_capacity(queries.len());
        for (rows, term_ids) in equality.into_iter().zip(fuzzy_term_ids) {
            let term_ids = term_ids.into_iter().collect::<BTreeSet<i64>>();
            let mut seen = std::collections::HashSet::new();
            let mut candidates = Vec::with_capacity(rows.len() + term_ids.len());
            for candidate in rows.into_iter().chain(
                term_ids
                    .iter()
                    .filter_map(|term_id| hydrated.get(term_id).cloned()),
            ) {
                if seen.insert((candidate.title_id.clone(), candidate.literal_term.clone())) {
                    candidates.push(candidate);
                }
            }
            results.push(candidates);
        }
        Ok(results)
    }

    async fn list_title_index_names(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_application::TitleNameCandidate>> {
        // The same term kinds the bucket lanes above read, so a name that can
        // discover a title is always one of the names returned for it.
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT title_id, facet, raw_term, literal_term, match_term, match_year, language_tag \
             FROM title_search_terms \
             WHERE title_id = {} AND term_kind IN ('name', 'alias', 'tagged_alias') \
             ORDER BY term_id",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        let mut seen = std::collections::HashSet::new();
        let mut names = Vec::with_capacity(rows.len());
        for row in &rows {
            let name = scryer_application::TitleNameCandidate {
                title_id: row.text("title_id")?,
                facet: MediaFacet::from_stored(&row.text("facet")?),
                raw_term: row.text("raw_term")?,
                literal_term: row.text("literal_term")?,
                match_term: row.text("match_term")?,
                match_year: row.opt_i32("match_year")?,
                language_tag: row.opt_text("language_tag")?,
            };
            if seen.insert(name.literal_term.clone()) {
                names.push(name);
            }
        }
        Ok(names)
    }

    /// Every title's index names in one read per chunk, each title's in the
    /// same term order and with the same dedup a single read applies.
    async fn list_title_index_names_batch(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<Vec<scryer_application::TitleNameCandidate>>> {
        let distinct = title_ids
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut names_by_title =
            std::collections::HashMap::<String, Vec<scryer_application::TitleNameCandidate>>::new();
        let mut seen = std::collections::HashSet::<(String, String)>::new();
        for chunk in distinct.chunks(MATCHING_BATCH_BIND_LIMIT) {
            let sql = format!(
                "SELECT title_id, facet, raw_term, literal_term, match_term, match_year, \
                 language_tag FROM title_search_terms \
                 WHERE title_id IN ({}) AND term_kind IN ('name', 'alias', 'tagged_alias') \
                 ORDER BY title_id, term_id",
                sql_placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in &SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                let name = title_name_candidate_from_row(row)?;
                if seen.insert((name.title_id.clone(), name.literal_term.clone())) {
                    names_by_title
                        .entry(name.title_id.clone())
                        .or_default()
                        .push(name);
                }
            }
        }
        Ok(title_ids
            .iter()
            .map(|title_id| names_by_title.get(title_id).cloned().unwrap_or_default())
            .collect())
    }

    /// Every key set's titles from one read of the projection per chunk of
    /// keys: the same two key columns a single call reads, with each row
    /// saying which key reached it, then one hydration of every title found.
    async fn find_titles_by_lookup_key_shapes_batch(
        &self,
        key_sets: &[Vec<String>],
    ) -> AppResult<Vec<Vec<Title>>> {
        let distinct_keys = key_sets
            .iter()
            .flatten()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut titles_by_key = std::collections::HashMap::<String, BTreeSet<String>>::new();
        // Each key is bound twice, once per key column.
        for chunk in distinct_keys.chunks(MATCHING_BATCH_BIND_LIMIT / 2) {
            let placeholders = sql_placeholders(chunk.len());
            let sql = format!(
                "SELECT literal_term AS probe, title_id FROM title_search_terms \
                 WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
                 AND literal_term IN ({placeholders}) \
                 UNION \
                 SELECT stripped_year_key AS probe, title_id FROM title_search_terms \
                 WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
                 AND stripped_year_key IN ({placeholders})"
            );
            let mut args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            for row in &SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                titles_by_key
                    .entry(row.text("probe")?)
                    .or_default()
                    .insert(row.text("title_id")?);
            }
        }

        let ids_per_set = key_sets
            .iter()
            .map(|keys| {
                keys.iter()
                    .filter_map(|key| titles_by_key.get(key))
                    .flatten()
                    .cloned()
                    .collect::<BTreeSet<_>>()
            })
            .collect::<Vec<_>>();
        let distinct_ids = ids_per_set
            .iter()
            .flatten()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut titles = Vec::with_capacity(distinct_ids.len());
        for chunk in distinct_ids.chunks(MATCHING_BATCH_BIND_LIMIT) {
            titles.extend(self.titles_for_matching_by_ids(chunk).await?);
        }
        Ok(ids_per_set
            .iter()
            .map(|ids| {
                titles
                    .iter()
                    .filter(|title| ids.contains(&title.id))
                    .cloned()
                    .collect()
            })
            .collect())
    }

    /// Every `(source, value)` pair's titles from one read per chunk of
    /// pairs, compared exactly as a single lookup compares them: source and
    /// value case-insensitively, the stored value trimmed of spaces.
    async fn find_titles_by_external_ids_batch(
        &self,
        lookups: &[(String, String)],
    ) -> AppResult<Vec<Vec<Title>>> {
        // Writers store the source lowercased and the id trimmed, so the
        // sources bind as plain equality and only the id folds case, through
        // `idx_title_external_ids_source_value_nocase`; its `LOWER(external_id)`
        // spelling must stay identical or the lookup scans the table. SQL
        // `LOWER` folds ASCII only on sqlite, so the pairing below folds and
        // trims the same way.
        let pair_key = |source: &str, value: &str| {
            (
                source.to_ascii_lowercase(),
                value.trim_matches(' ').to_ascii_lowercase(),
            )
        };
        let wanted = lookups
            .iter()
            .filter(|(_, value)| !value.trim().is_empty())
            .map(|(source, value)| pair_key(source, value.trim()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut ids_by_pair =
            std::collections::HashMap::<(String, String), BTreeSet<String>>::new();
        // Two binds per pair.
        for chunk in wanted.chunks(MATCHING_BATCH_BIND_LIMIT / 2) {
            let sources = chunk
                .iter()
                .map(|(source, _)| source.clone())
                .collect::<BTreeSet<_>>();
            let values = chunk
                .iter()
                .map(|(_, value)| value.clone())
                .collect::<BTreeSet<_>>();
            let sql = format!(
                "SELECT DISTINCT title_id, source, external_id FROM title_external_ids \
                 WHERE source IN ({}) AND LOWER(external_id) IN ({})",
                sql_placeholders(sources.len()),
                sql_placeholders(values.len())
            );
            let mut args = sources.into_iter().map(SqlArg::Text).collect::<Vec<_>>();
            args.extend(values.into_iter().map(SqlArg::Text));
            for row in &SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                let key = pair_key(&row.text("source")?, &row.text("external_id")?);
                if chunk.binary_search(&key).is_ok() {
                    ids_by_pair
                        .entry(key)
                        .or_default()
                        .insert(row.text("title_id")?);
                }
            }
        }

        let ids_per_lookup = lookups
            .iter()
            .map(|(source, value)| {
                if value.trim().is_empty() {
                    return BTreeSet::new();
                }
                ids_by_pair
                    .get(&pair_key(source, value.trim()))
                    .cloned()
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>();
        let distinct_ids = ids_per_lookup
            .iter()
            .flatten()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut titles = Vec::with_capacity(distinct_ids.len());
        for chunk in distinct_ids.chunks(MATCHING_BATCH_BIND_LIMIT) {
            titles.extend(self.titles_for_matching_by_ids(chunk).await?);
        }
        Ok(ids_per_lookup
            .iter()
            .map(|ids| {
                titles
                    .iter()
                    .filter(|title| ids.contains(&title.id))
                    .cloned()
                    .collect()
            })
            .collect())
    }

    /// Every request's claimed keys from one read of the year-stripped key
    /// column per chunk of shapes. A shape is claimed against a title when
    /// any *other* title holds it, which is what a single call counts.
    async fn lookup_keys_claimed_by_other_titles_batch(
        &self,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<Vec<Vec<String>>> {
        let shapes = requests
            .iter()
            .flat_map(|(_, keys)| keys)
            .map(|key| scryer_domain::title_spelling::strip_trailing_year(key).to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut claimants = std::collections::HashMap::<String, BTreeSet<String>>::new();
        for chunk in shapes.chunks(MATCHING_BATCH_BIND_LIMIT) {
            let sql = format!(
                "SELECT DISTINCT stripped_year_key, title_id FROM title_search_terms \
                 WHERE term_kind IN ('name', 'alias', 'tagged_alias') \
                 AND stripped_year_key IN ({})",
                sql_placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in &SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                claimants
                    .entry(row.text("stripped_year_key")?)
                    .or_default()
                    .insert(row.text("title_id")?);
            }
        }
        Ok(requests
            .iter()
            .map(|(title_id, keys)| {
                keys.iter()
                    .filter(|key| {
                        claimants
                            .get(scryer_domain::title_spelling::strip_trailing_year(key))
                            .is_some_and(|holders| holders.iter().any(|holder| holder != title_id))
                    })
                    .cloned()
                    .collect()
            })
            .collect())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<Title>> {
        self.get_by_id_internal(id, true).await
    }

    async fn get_by_id_without_external_ids(&self, id: &str) -> AppResult<Option<Title>> {
        self.get_by_id_internal(id, false).await
    }

    async fn get_by_ids(&self, ids: &[String]) -> AppResult<Vec<Title>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let (ids, per_statement) = id_list_statements(
            ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            TITLE_ID_LIST_BIND_CHUNK,
        );
        let mut titles = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(per_statement) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!("SELECT {TITLE_COLUMNS} FROM titles WHERE id IN ({placeholders})");
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
            titles.extend(decode_runtime_title_rows(
                &rows,
                PersistedTitleReadMode::Presentation,
                true,
            )?);
        }
        attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        Ok(titles)
    }

    async fn get_by_ids_with_projection(
        &self,
        ids: &[String],
        projection: TitleListProjection,
    ) -> AppResult<Vec<Title>> {
        if projection.include_external_ids
            || projection.row == scryer_application::TitleRowProjection::ALL
        {
            return self.get_by_ids(ids).await;
        }
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let columns = TITLE_COLUMNS
            .split(',')
            .map(str::trim)
            .filter(|column| title_column_selected(column, projection))
            .collect::<Vec<_>>()
            .join(", ");
        let (ids, per_statement) = id_list_statements(
            ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            TITLE_ID_LIST_BIND_CHUNK,
        );
        let base_path = normalized_base_path();
        let mut titles = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(per_statement) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!("SELECT {columns} FROM titles WHERE id IN ({placeholders})");
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
            for row in &rows {
                titles.extend(title_from_projection_row(
                    &SelectedTitleRow {
                        row,
                        projection,
                        child_lists: ChildLists::InRow,
                    },
                    PersistedTitleReadMode::Presentation,
                    false,
                    &base_path,
                )?);
            }
        }
        if projection.include_canonical_tags {
            attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        }
        Ok(titles)
    }

    async fn list_library_ids_for_titles(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let (ids, per_statement) = id_list_statements(
            ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            TITLE_ID_LIST_BIND_CHUNK,
        );
        let mut pairs = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(per_statement) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let sql =
                format!("SELECT id, library_id, facet FROM titles WHERE id IN ({placeholders})");
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                // A title whose facet cannot be read still exists, and callers
                // take an absent id for a deleted title, so it stays listed.
                let facet = MediaFacet::from_stored(&row.text("facet")?);
                let library_id =
                    stored_title_library_id(row.opt_text("library_id")?, facet.as_ref().ok());
                pairs.push((row.text("id")?, library_id));
            }
        }
        Ok(pairs)
    }

    async fn get_title_ratings(&self, title_id: &str) -> AppResult<TitleRatingSummary> {
        load_title_ratings(&self.datastore, title_id).await
    }

    async fn list_title_ratings(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, TitleRatingSummary)>> {
        load_title_ratings_batch(&self.datastore, title_ids).await
    }

    async fn list_title_content_ratings(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, Option<Vec<scryer_application::ContentRating>>)>> {
        let mut by_title = crate::media::title_content_ratings::load_title_content_ratings(
            self.datastore.read_exec(),
            title_ids,
        )
        .await?;
        Ok(title_ids
            .iter()
            .map(|id| (id.clone(), by_title.remove(id)))
            .collect())
    }

    async fn list_title_awards(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, Option<Vec<scryer_application::TitleAward>>)>> {
        let mut by_title =
            crate::media::title_awards::load_title_awards(self.datastore.read_exec(), title_ids)
                .await?;
        Ok(title_ids
            .iter()
            .map(|id| (id.clone(), by_title.remove(id)))
            .collect())
    }

    async fn list_title_episode_shapes(
        &self,
        title_ids: &[String],
        today: chrono::NaiveDate,
    ) -> AppResult<Vec<(String, scryer_application::TitleEpisodeShape)>> {
        load_title_episode_shapes(&self.datastore, title_ids, today).await
    }

    async fn list_title_aired_episode_counts(
        &self,
        title_ids: &[String],
        today: chrono::NaiveDate,
    ) -> AppResult<Vec<(String, i64)>> {
        load_title_aired_episode_counts(&self.datastore, title_ids, today).await
    }

    async fn list_title_match_episodes(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, scryer_application::TitleMatchEpisode)>> {
        load_title_match_episodes(&self.datastore, title_ids).await
    }

    async fn list_title_genres(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, Vec<String>)>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut by_id =
            crate::media::canonical_tags::load_title_metadata_tags_in_lowered_categories(
                self.datastore.read_exec(),
                title_ids,
                &["genre"],
            )
            .await?;
        Ok(title_ids
            .iter()
            .map(|id| {
                let genres = by_id
                    .remove(id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|tag| tag.name)
                    .collect();
                (id.clone(), genres)
            })
            .collect())
    }

    async fn list_title_content_signals(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<scryer_application::transcoding::content::TitleContentSignals>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }
        let (ids, per_statement) = id_list_statements(
            title_ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            TITLE_ID_LIST_BIND_CHUNK,
        );
        let mut signals = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(per_statement) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "SELECT id, facet, \
                        (SELECT labels FROM title_label_lists WHERE title_id = id) AS tags, \
                        external_ids \
                   FROM titles WHERE id IN ({placeholders})"
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                let Some(facet) = readable_facet(&row)? else {
                    continue;
                };
                signals.push(
                    scryer_application::transcoding::content::TitleContentSignals {
                        title_id: row.text("id")?,
                        facet,
                        tags: decode_title_json_or_default(&row, "tags")?,
                        external_ids: decode_title_json_or_default(&row, "external_ids")?,
                        genre_tags: Vec::new(),
                    },
                );
            }
        }
        let found = signals
            .iter()
            .map(|signal| signal.title_id.clone())
            .collect::<Vec<_>>();
        let mut genres = crate::media::canonical_tags::load_title_metadata_tags_with_key_prefix(
            self.datastore.read_exec(),
            &found,
            scryer_application::transcoding::content::GENRE_TAG_KEY_PREFIX,
        )
        .await?;
        for signal in &mut signals {
            signal.genre_tags = genres.remove(&signal.title_id).unwrap_or_default();
        }
        Ok(signals)
    }

    async fn get_title_credits(&self, title_id: &str) -> AppResult<Vec<TitleCredit>> {
        let mut credits =
            load_title_credits(self.datastore.read_exec(), &[title_id.to_string()]).await?;
        Ok(credits.remove(title_id).unwrap_or_default())
    }

    async fn get_by_facet_and_slug(
        &self,
        facet: MediaFacet,
        slug: &str,
    ) -> AppResult<Option<Title>> {
        let Some(normalized_slug) = normalize_lookup_slug(slug) else {
            return Ok(None);
        };
        let sql = format!(
            "SELECT {TITLE_COLUMNS}
               FROM titles
              WHERE facet = {{}}
                AND LOWER(TRIM(slug)) = LOWER({{}})
              ORDER BY id
              LIMIT 2"
        );
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(facet.as_str().to_string()),
                SqlArg::Text(normalized_slug.clone()),
            ],
        )
        .await?;
        let mut titles =
            decode_runtime_title_rows(&rows, PersistedTitleReadMode::Presentation, true)?;
        attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        single_slug_match(titles, &normalized_slug)
    }

    async fn get_by_facet_libraries_and_slug(
        &self,
        facet: MediaFacet,
        library_ids: &[String],
        slug: &str,
    ) -> AppResult<Option<Title>> {
        if library_ids.is_empty() {
            return Ok(None);
        }

        let Some(normalized_slug) = normalize_lookup_slug(slug) else {
            return Ok(None);
        };

        let placeholders = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT {TITLE_COLUMNS}
               FROM titles
              WHERE facet = {{}}
                AND LOWER(TRIM(slug)) = LOWER({{}})
                AND library_id IN ({placeholders})
              ORDER BY id
              LIMIT 2"
        );
        let mut args = vec![
            SqlArg::Text(facet.as_str().to_string()),
            SqlArg::Text(normalized_slug.clone()),
        ];
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut titles =
            decode_runtime_title_rows(&rows, PersistedTitleReadMode::Presentation, true)?;
        attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        single_slug_match(titles, &normalized_slug)
    }

    async fn find_by_external_id(&self, source: &str, value: &str) -> AppResult<Option<Title>> {
        let sql = format!(
            "SELECT {TITLE_COLUMNS}
               FROM titles
              WHERE id IN (
                    SELECT title_id
                      FROM title_external_ids
                     WHERE LOWER(source) = LOWER({{}})
                       AND external_id = {{}}
              )
                AND {READABLE_FACET_SQL}
              ORDER BY id
              LIMIT 1"
        );
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(source.to_string()),
                SqlArg::Text(value.to_string()),
            ],
        )
        .await?;
        let mut titles = decode_optional_runtime_title_row(
            row.as_ref(),
            PersistedTitleReadMode::Presentation,
            true,
        )?
        .into_iter()
        .collect::<Vec<_>>();
        attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        Ok(titles.pop())
    }

    async fn find_by_external_id_in_facet(
        &self,
        facet: MediaFacet,
        id: &ExternalId,
    ) -> AppResult<Option<Title>> {
        let mut args = vec![
            SqlArg::Text(facet.as_str().to_string()),
            SqlArg::Text(id.source.clone()),
            SqlArg::Text(id.value.clone()),
        ];
        // A kinded id matches rows of that kind and rows that carry no kind;
        // a kindless id matches any kind.
        let kind_clause = match id.normalized_kind() {
            Some(kind) => {
                args.push(SqlArg::Text(kind));
                "AND (external_kind = '' OR external_kind = {})"
            }
            None => "",
        };
        let sql = format!(
            "SELECT {TITLE_COLUMNS}
               FROM titles
              WHERE id IN (
                    SELECT title_id
                      FROM title_external_ids
                     WHERE facet = {{}}
                       AND LOWER(source) = LOWER({{}})
                       AND external_id = {{}}
                       {kind_clause}
                )
              ORDER BY id
              LIMIT 1"
        );
        let row = SqlRuntime::fetch_optional(self.datastore.read_exec(), &sql, &args).await?;
        let mut titles = decode_optional_runtime_title_row(
            row.as_ref(),
            PersistedTitleReadMode::Presentation,
            true,
        )?
        .into_iter()
        .collect::<Vec<_>>();
        attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        Ok(titles.pop())
    }

    async fn find_by_external_id_in_library_and_facet(
        &self,
        library_id: &str,
        facet: MediaFacet,
        source: &str,
        value: &str,
    ) -> AppResult<Option<Title>> {
        let library_id = library_id.trim();
        let source = source.trim().to_ascii_lowercase();
        let value = value.trim();
        if library_id.is_empty() || source.is_empty() || value.is_empty() {
            return Ok(None);
        }

        let sql = format!(
            "SELECT {TITLE_COLUMNS}
               FROM titles
              WHERE library_id = {{}}
                AND id IN (
                    SELECT title_id
                      FROM title_external_ids
                     WHERE library_id = {{}}
                       AND facet = {{}}
                       AND source = {{}}
                       AND external_id = {{}}
                )
              ORDER BY id
              LIMIT 1"
        );
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(library_id.to_string()),
                SqlArg::Text(library_id.to_string()),
                SqlArg::Text(facet.as_str().to_string()),
                SqlArg::Text(source),
                SqlArg::Text(value.to_string()),
            ],
        )
        .await?;
        let mut titles = decode_optional_runtime_title_row(
            row.as_ref(),
            PersistedTitleReadMode::Presentation,
            true,
        )?
        .into_iter()
        .collect::<Vec<_>>();
        attach_metadata_tags_to_titles(self.datastore.read_exec(), &mut titles).await?;
        Ok(titles.pop())
    }

    async fn list_existing_external_ids_in_library_and_facet(
        &self,
        library_id: &str,
        facet: MediaFacet,
        source: &str,
        values: &[String],
    ) -> AppResult<BTreeSet<String>> {
        let library_id = library_id.trim();
        let source = source.trim().to_ascii_lowercase();
        if library_id.is_empty() || source.is_empty() || values.is_empty() {
            return Ok(BTreeSet::new());
        }

        let requested = values
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if requested.is_empty() {
            return Ok(BTreeSet::new());
        }

        let requested_values = std::iter::repeat_n("({})", requested.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "WITH requested(external_id) AS (
                 VALUES {requested_values}
             )
             SELECT DISTINCT requested.external_id AS external_id
               FROM requested
               JOIN title_external_ids
                 ON title_external_ids.library_id = {{}}
                AND title_external_ids.facet = {{}}
                AND title_external_ids.source = {{}}
                AND title_external_ids.external_id = requested.external_id
              ORDER BY requested.external_id"
        );
        let mut args = Vec::with_capacity(requested.len() + 3);
        for value in requested {
            args.push(SqlArg::Text(value));
        }
        args.push(SqlArg::Text(library_id.to_string()));
        args.push(SqlArg::Text(facet.as_str().to_string()));
        args.push(SqlArg::Text(source));

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut existing = BTreeSet::new();
        for row in rows {
            existing.insert(row.text("external_id")?);
        }
        Ok(existing)
    }

    /// One read per chunk of libraries and identities, matched exactly as the
    /// single-library lookup matches: source lowercased, value trimmed, and
    /// served by `idx_title_external_ids_library_source_value`. Only the
    /// library id and the matched identity are read; no title is decoded.
    async fn list_existing_external_ids_in_libraries(
        &self,
        library_ids: &[String],
        lookups: &[scryer_application::TitleExternalIdPresenceLookup],
    ) -> AppResult<std::collections::HashSet<scryer_application::TitleExternalIdPresence>> {
        let mut present = std::collections::HashSet::new();
        let library_ids = library_ids
            .iter()
            .map(|library_id| library_id.trim())
            .filter(|library_id| !library_id.is_empty())
            .map(str::to_string)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let wanted = lookups
            .iter()
            .filter_map(|lookup| {
                let source = lookup.source.trim().to_ascii_lowercase();
                let value = lookup.value.trim().to_string();
                (!source.is_empty() && !value.is_empty())
                    .then(|| (lookup.facet.as_str().to_string(), source, value))
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if library_ids.is_empty() || wanted.is_empty() {
            return Ok(present);
        }
        let facet_by_name = lookups
            .iter()
            .map(|lookup| (lookup.facet.as_str().to_string(), lookup.facet.clone()))
            .collect::<BTreeMap<_, _>>();

        // Three binds per identity and one per library. Libraries are few;
        // the identity list takes whatever room they leave.
        let limit = max_binds(&self.datastore.read_exec());
        let (library_ids, libraries_per_statement) =
            id_list_statements(&library_ids, 1, 3, limit / 2, limit / 4);
        for library_chunk in library_ids.chunks(libraries_per_statement) {
            let lookups_per_statement = ((limit - library_chunk.len()) / 3).max(1);
            for lookup_chunk in wanted.chunks(lookups_per_statement) {
                let sql = external_id_presence_sql(lookup_chunk.len(), library_chunk.len());
                let mut args = Vec::with_capacity(lookup_chunk.len() * 3 + library_chunk.len());
                for (facet, source, value) in lookup_chunk {
                    args.push(SqlArg::Text(facet.clone()));
                    args.push(SqlArg::Text(source.clone()));
                    args.push(SqlArg::Text(value.clone()));
                }
                args.extend(library_chunk.iter().cloned().map(SqlArg::Text));
                for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                    let facet_name = row.text("facet")?;
                    let Some(facet) = facet_by_name.get(&facet_name) else {
                        continue;
                    };
                    present.insert(scryer_application::TitleExternalIdPresence {
                        library_id: row.text("library_id")?,
                        lookup: scryer_application::TitleExternalIdPresenceLookup {
                            facet: facet.clone(),
                            source: row.text("source")?,
                            value: row.text("external_id")?,
                        },
                    });
                }
            }
        }
        Ok(present)
    }

    async fn map_existing_external_ids_to_title_ids_in_library_and_facet(
        &self,
        library_id: &str,
        facet: MediaFacet,
        source: &str,
        values: &[String],
    ) -> AppResult<BTreeMap<String, String>> {
        let library_id = library_id.trim();
        let source = source.trim().to_ascii_lowercase();
        if library_id.is_empty() || source.is_empty() || values.is_empty() {
            return Ok(BTreeMap::new());
        }

        let requested = values
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if requested.is_empty() {
            return Ok(BTreeMap::new());
        }

        let requested_values = std::iter::repeat_n("({})", requested.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "WITH requested(external_id) AS (
                 VALUES {requested_values}
             )
             SELECT requested.external_id AS external_id,
                    title_external_ids.title_id AS title_id
               FROM requested
               JOIN title_external_ids
                 ON title_external_ids.library_id = {{}}
                AND title_external_ids.facet = {{}}
                AND title_external_ids.source = {{}}
                AND title_external_ids.external_id = requested.external_id
              ORDER BY requested.external_id, title_external_ids.title_id"
        );
        let mut args = Vec::with_capacity(requested.len() + 3);
        for value in requested {
            args.push(SqlArg::Text(value));
        }
        args.push(SqlArg::Text(library_id.to_string()));
        args.push(SqlArg::Text(facet.as_str().to_string()));
        args.push(SqlArg::Text(source));

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut existing = BTreeMap::new();
        for row in rows {
            existing
                .entry(row.text("external_id")?)
                .or_insert(row.text("title_id")?);
        }
        Ok(existing)
    }

    async fn create_or_get_existing_preserving_options(
        &self,
        title: Title,
        selection: MonitorSelection,
    ) -> AppResult<CreateTitleOutcome> {
        let external_ids = normalized_external_ids(&title.external_ids);
        let library_id = title.library_id.clone();
        let fallback_selection = selection.clone();
        let scope = TitleFolderWriteScope::open();
        let proof = scope.proof();
        let fallback_proof = proof.clone();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_title_preserving_existing",
            move |tx| {
                let title = title.clone();
                let selection = selection.clone();
                let proof = proof.clone();
                Box::pin(async move {
                    create_or_get_title_preserving_options_tx(tx, &proof, &title, &selection).await
                })
            },
        )
        .await;
        let result = match result {
            Err(error) if is_title_external_id_conflict_error(&error) => {
                match self
                    .find_existing_title_after_unique_conflict(&library_id, &external_ids)
                    .await?
                {
                    Some(title) => {
                        SqlRuntime::run_in_transaction(
                            &self.datastore,
                            "merge_selected_movie_after_conflict",
                            move |tx| {
                                let title = title.clone();
                                let selection = fallback_selection.clone();
                                let proof = fallback_proof.clone();
                                Box::pin(async move {
                                    create_or_get_title_preserving_options_tx(
                                        tx, &proof, &title, &selection,
                                    )
                                    .await
                                })
                            },
                        )
                        .await
                    }
                    None => Err(error),
                }
            }
            result => result,
        };
        drop(scope);
        result
    }

    async fn create_or_get_existing(&self, title: Title) -> AppResult<CreateTitleOutcome> {
        self.create_or_get_existing_with_options_patch(title, TitleOptionsPatch::default())
            .await
    }

    async fn create_or_get_existing_with_options_patch(
        &self,
        title: Title,
        options_patch: TitleOptionsPatch,
    ) -> AppResult<CreateTitleOutcome> {
        let external_ids = normalized_external_ids(&title.external_ids);
        let library_id = title.library_id.clone();
        let fallback_options_patch = options_patch.clone();
        let fallback_root_folder_id = title.root_folder_id.clone();
        let scope = TitleFolderWriteScope::open();
        let proof = scope.proof();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_or_get_existing_title",
            move |tx| {
                let title = title.clone();
                let options_patch = options_patch.clone();
                let proof = proof.clone();
                Box::pin(
                    async move { create_or_get_title_tx(tx, &proof, &title, &options_patch).await },
                )
            },
        )
        .await;
        drop(scope);

        match result {
            Ok(outcome) => Ok(outcome),
            Err(error) if is_title_external_id_conflict_error(&error) => {
                match self
                    .find_existing_title_after_unique_conflict(&library_id, external_ids.as_slice())
                    .await?
                {
                    Some(existing) => {
                        self.reconcile_existing_title_options_after_unique_conflict(
                            existing,
                            fallback_options_patch,
                            fallback_root_folder_id,
                        )
                        .await
                    }
                    None => Err(error),
                }
            }
            Err(error) => Err(error),
        }
    }

    async fn create_or_get_existing_and_bind_pending_import(
        &self,
        title: Title,
        pending_import_id: &str,
    ) -> AppResult<CreateTitleOutcome> {
        let external_ids = normalized_external_ids(&title.external_ids);
        let library_id = title.library_id.clone();
        let pending_import_id = pending_import_id.to_string();
        let scope = TitleFolderWriteScope::open();
        let proof = scope.proof();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_or_get_existing_title_and_bind_pending_import",
            move |tx| {
                let title = title.clone();
                let pending_import_id = pending_import_id.clone();
                let proof = proof.clone();
                Box::pin(async move {
                    if let Some(existing) = find_existing_title_for_create_tx(tx, &title).await? {
                        return Ok(CreateTitleOutcome {
                            title: existing,
                            reused_existing: true,
                        });
                    }

                    create_title_tx(tx, &proof, &title).await?;
                    let title = load_title_tx_or_not_found(tx, &title.id, true).await?;
                    resolve_pending_import_for_created_title_tx(tx, &pending_import_id, &title)
                        .await?;
                    Ok(CreateTitleOutcome {
                        title,
                        reused_existing: false,
                    })
                })
            },
        )
        .await;
        drop(scope);

        match result {
            Ok(outcome) => Ok(outcome),
            Err(error) if is_title_external_id_conflict_error(&error) => {
                match self
                    .find_existing_title_after_unique_conflict(&library_id, external_ids.as_slice())
                    .await?
                {
                    Some(existing) => Ok(CreateTitleOutcome {
                        title: existing,
                        reused_existing: true,
                    }),
                    None => Err(error),
                }
            }
            Err(error) => Err(error),
        }
    }

    async fn create(&self, title: Title) -> AppResult<Title> {
        let scope = TitleFolderWriteScope::open();
        let proof = scope.proof();
        let result = SqlRuntime::run_in_transaction(&self.datastore, "create_title", move |tx| {
            let title = title.clone();
            let proof = proof.clone();
            Box::pin(async move {
                create_title_tx(tx, &proof, &title).await?;
                let title = load_title_tx_or_not_found(tx, &title.id, true).await?;
                Ok(title)
            })
        })
        .await;
        drop(scope);
        result
    }

    async fn list_titles_due_for_hydration(
        &self,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<PendingTitleHydration>> {
        let mut sql = format!(
            "SELECT {TITLE_COLUMNS}, metadata_hydration_attempt_count
               FROM titles
              WHERE metadata_hydration_next_attempt_at IS NOT NULL
                AND metadata_hydration_next_attempt_at <= {{}}
                AND {READABLE_FACET_SQL}"
        );
        let mut args = vec![SqlArg::Timestamp(Utc::now())];
        if !excluded_facets.is_empty() {
            let placeholders = std::iter::repeat_n("{}", excluded_facets.len())
                .collect::<Vec<_>>()
                .join(", ");
            sql.push_str(&format!(" AND facet NOT IN ({placeholders})"));
            args.extend(
                excluded_facets
                    .iter()
                    .map(|facet| SqlArg::Text(facet.as_str().to_string())),
            );
        }
        sql.push_str(" ORDER BY metadata_hydration_next_attempt_at ASC, id ASC LIMIT {}");
        args.push(SqlArg::I64(limit as i64));

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut pending = Vec::with_capacity(rows.len());
        for row in &rows {
            let Some(title) = decode_optional_runtime_title_row(
                Some(row),
                PersistedTitleReadMode::Canonical,
                true,
            )?
            else {
                continue;
            };
            pending.push(PendingTitleHydration {
                title,
                attempt_count: row.i64("metadata_hydration_attempt_count")?,
            });
        }
        Ok(pending)
    }

    async fn list_movie_titles_missing_smg_id_after_id(
        &self,
        after_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<Title>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let after_id = after_id.unwrap_or_default().trim().to_string();
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {TITLE_COLUMNS}
                   FROM titles
                  WHERE facet = {{}}
                    AND (id > {{}} OR smg_identity_backfill_attempt_count = 0)
                    AND smg_identity_backfill_attempt_count < 5
                    AND EXISTS (
                        SELECT 1
                          FROM title_external_ids
                         WHERE title_id = titles.id
                           AND LOWER(source) IN ('tvdb', 'tmdb', 'imdb')
                           AND TRIM(external_id) <> ''
                    )
                    AND NOT EXISTS (
                        SELECT 1
                          FROM title_external_ids
                         WHERE title_id = titles.id
                           AND LOWER(source) = 'smg'
                    )
                  ORDER BY id ASC
                  LIMIT {{}}"
            ),
            &[
                SqlArg::Text(MediaFacet::Movie.as_str().to_string()),
                SqlArg::Text(after_id),
                SqlArg::I64(limit as i64),
            ],
        )
        .await?;
        decode_runtime_title_rows(&rows, PersistedTitleReadMode::Canonical, true)
    }

    async fn record_movie_smg_identity_backfill_unresolved(&self, title_id: &str) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_movie_smg_identity_backfill_unresolved",
            move |tx| {
                let title_id = title_id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE titles
                            SET smg_identity_backfill_attempt_count = smg_identity_backfill_attempt_count + 1
                          WHERE id = {} AND facet = {}",
                        &[
                            SqlArg::Text(title_id),
                            SqlArg::Text(MediaFacet::Movie.as_str().to_string()),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_title_ids_with_metadata_hydration_due(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
    ) -> AppResult<Vec<String>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut sql = format!(
            "SELECT id
               FROM titles
              WHERE metadata_hydration_next_attempt_at IS NOT NULL
                AND metadata_hydration_next_attempt_at <= {{}}
                AND {READABLE_FACET_SQL}"
        );
        let mut args = vec![SqlArg::Timestamp(Utc::now())];
        if let Some(facet) = facet {
            sql.push_str(" AND facet = {}");
            args.push(SqlArg::Text(facet.as_str().to_string()));
        }
        let placeholders = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        sql.push_str(&format!(" AND library_id IN ({placeholders})"));
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        sql.push_str(" ORDER BY metadata_hydration_next_attempt_at ASC, id ASC");

        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        rows.into_iter().map(|row| row.text("id")).collect()
    }

    async fn mark_title_metadata_hydration_due_now(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "mark_title_metadata_hydration_due_now",
            move |tx| {
                let id = id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE titles
                            SET metadata_hydration_next_attempt_at = {},
                                metadata_hydration_attempt_count = 0,
                                smg_identity_backfill_attempt_count = 0
                          WHERE id = {}",
                        &[SqlArg::Timestamp(Utc::now()), SqlArg::Text(id)],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn mark_titles_metadata_hydration_due_now(&self, ids: &[String]) -> AppResult<()> {
        if ids.is_empty() {
            return Ok(());
        }

        let ids = ids.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "mark_titles_metadata_hydration_due_now",
            move |tx| {
                let ids = ids.clone();
                Box::pin(async move {
                    let placeholders = std::iter::repeat_n("{}", ids.len())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let sql = format!(
                        "UPDATE titles
                            SET metadata_hydration_next_attempt_at = {{}},
                                metadata_hydration_attempt_count = 0,
                                smg_identity_backfill_attempt_count = 0
                          WHERE id IN ({placeholders})"
                    );
                    let mut args = vec![SqlArg::Timestamp(Utc::now())];
                    args.extend(ids.into_iter().map(SqlArg::Text));
                    SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn schedule_title_metadata_hydration_retry(
        &self,
        id: &str,
        next_attempt_at: &str,
        attempt_count: i64,
    ) -> AppResult<()> {
        let id = id.to_string();
        let next_attempt_at = parse_utc_datetime(next_attempt_at)?;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "schedule_title_metadata_hydration_retry",
            move |tx| {
                let id = id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE titles
                            SET metadata_hydration_next_attempt_at = {},
                                metadata_hydration_attempt_count = {}
                          WHERE id = {}",
                        &[
                            SqlArg::Timestamp(next_attempt_at),
                            SqlArg::I64(attempt_count),
                            SqlArg::Text(id),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn clear_title_metadata_hydration_retry_state(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "clear_title_metadata_hydration_retry_state",
            move |tx| {
                let id = id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE titles
                            SET metadata_hydration_next_attempt_at = NULL,
                                metadata_hydration_attempt_count = 0
                          WHERE id = {}",
                        &[SqlArg::Text(id)],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn persist_smg_id(
        &self,
        title_id: &str,
        smg_id: i64,
        redirected_from: Option<i64>,
    ) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "persist_smg_title_id", move |tx| {
            let title_id = title_id.clone();
            Box::pin(async move {
                let mut title = load_title_canonical_tx_or_not_found(tx, &title_id, true).await?;
                if redirected_from.is_some() {
                    title
                        .external_ids
                        .retain(|external_id| !external_id.source.eq_ignore_ascii_case("smg"));
                }
                merge_title_external_ids(
                    &mut title.external_ids,
                    vec![ExternalId::new("smg".to_string(), smg_id.to_string())],
                );
                persist_title_tx(
                    tx,
                    &title,
                    HydrationStateWrite::Preserve,
                    MissingLabels::LeaveOut,
                )
                .await
            })
        })
        .await
    }

    async fn update_monitored(&self, id: &str, monitored: bool) -> AppResult<Title> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "update_title_monitored", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                let mut title = load_title_canonical_tx_or_not_found(tx, &id, true).await?;
                title.monitored = monitored;
                persist_title_tx(
                    tx,
                    &title,
                    HydrationStateWrite::Preserve,
                    MissingLabels::LeaveOut,
                )
                .await?;
                load_title_tx_or_not_found(tx, &id, true).await
            })
        })
        .await
    }

    async fn set_titles_monitored(&self, ids: &[String], monitored: bool) -> AppResult<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let ids = ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "set_titles_monitored", move |tx| {
            let ids = ids.clone();
            Box::pin(async move {
                for chunk in ids.chunks(SET_TITLES_MONITORED_BIND_CHUNK) {
                    let placeholders = std::iter::repeat_n("{}", chunk.len())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let sql =
                        format!("UPDATE titles SET monitored = {{}} WHERE id IN ({placeholders})");
                    let mut args = vec![SqlArg::Bool(monitored)];
                    args.extend(chunk.iter().cloned().map(SqlArg::Text));
                    tx.execute(&sql, &args).await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn update_metadata(
        &self,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        settings: Option<scryer_domain::TitleSettingsPatch>,
        root_folder_id: Option<String>,
    ) -> AppResult<Title> {
        self.update_metadata_with(
            id,
            name,
            facet,
            settings,
            root_folder_id,
            NumberingChange::NoFiles,
        )
        .await
    }

    async fn update_metadata_for_numbering_switch(
        &self,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        settings: Option<scryer_domain::TitleSettingsPatch>,
        root_folder_id: Option<String>,
    ) -> AppResult<Title> {
        self.update_metadata_with(
            id,
            name,
            facet,
            settings,
            root_folder_id,
            NumberingChange::Switch,
        )
        .await
    }

    async fn update_title_hydrated_metadata(
        &self,
        id: &str,
        metadata: TitleMetadataUpdate,
    ) -> AppResult<Title> {
        let metadata_marks_fetched = metadata
            .metadata_fetched_at
            .as_deref()
            .is_some_and(|value| !value.is_empty());
        let id = id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_title_hydrated_metadata",
            move |tx| {
                let id = id.clone();
                let metadata = metadata.clone();
                Box::pin(async move {
                    let ratings = metadata.ratings.clone();
                    let content_ratings = metadata.content_ratings.clone();
                    let production_companies = metadata.production_companies.clone();
                    let awards = metadata.awards.clone();
                    let credits = metadata.credits.clone();
                    let canonical_tags = metadata.canonical_tags.clone();
                    let mut metadata = metadata;
                    // With SMG's artworks in hand the catalog decides the two
                    // addresses below; SMG's own pick stands in only for a
                    // kind it lists no artworks of, and need not be listed.
                    let artworks = metadata.artworks.take();
                    let (smg_poster, smg_background) = if artworks.is_some() {
                        (metadata.poster_url.take(), metadata.background_url.take())
                    } else {
                        (None, None)
                    };
                    let mut title = load_title_canonical_tx_or_not_found(tx, &id, true).await?;
                    apply_title_metadata_update(&mut title, metadata)?;
                    let hydration_state = if metadata_marks_fetched {
                        HydrationStateWrite::Clear
                    } else {
                        HydrationStateWrite::Preserve
                    };
                    persist_title_tx(tx, &title, hydration_state, MissingLabels::LeaveOut).await?;
                    // A fetched metadata payload is authoritative even when the gateway
                    // returns no normalized tags. Partial/manual updates omit the fetched
                    // marker and preserve the existing title-owned snapshot.
                    if metadata_marks_fetched || !canonical_tags.is_empty() {
                        replace_title_metadata_tags_tx(tx, &title.id, &canonical_tags).await?;
                    }
                    // Full SMG metadata responses pass Some(...), including an empty
                    // summary when SMG reports no ratings; None is reserved for callers
                    // that are not updating ratings and must preserve existing rows.
                    if let Some(ratings) = ratings {
                        replace_title_metadata_ratings_tx(tx, &title.id, &ratings).await?;
                    }
                    // Same Some/None contract as ratings: SMG hydration replaces the
                    // whole credit set (including an empty one), other callers pass
                    // None and keep the cached rows.
                    if let Some(credits) = credits {
                        replace_title_credits_tx(tx, &title.id, &credits).await?;
                    }
                    // Same Some/None contract again: hydration replaces the set.
                    if let Some(content_ratings) = content_ratings {
                        crate::media::title_content_ratings::replace_title_content_ratings_tx(
                            tx,
                            &title.id,
                            &content_ratings,
                        )
                        .await?;
                    }
                    if let Some(awards) = awards {
                        crate::media::title_awards::replace_title_awards_tx(tx, &title.id, &awards)
                            .await?;
                    }
                    if let Some(production_companies) = production_companies {
                        crate::media::title_production_companies::replace_title_production_companies_tx(
                            tx,
                            &title.id,
                            &production_companies,
                        )
                        .await?;
                    }
                    if let Some(artworks) = artworks {
                        replace_and_resolve_title_artworks_tx(
                            tx,
                            &[TitleArtworkSet {
                                title_id: &title.id,
                                listings: &artworks,
                                poster_url: smg_poster.as_deref(),
                                background_url: smg_background.as_deref(),
                            }],
                        )
                        .await?;
                    }
                    load_title_tx_or_not_found(tx, &id, true).await
                })
            },
        )
        .await
    }

    async fn replace_match_state(
        &self,
        id: &str,
        external_ids: Vec<ExternalId>,
    ) -> AppResult<Title> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "replace_title_match_state", move |tx| {
            let id = id.clone();
            let external_ids = external_ids.clone();
            Box::pin(async move {
                let mut title = load_title_canonical_tx_or_not_found(tx, &id, true).await?;
                title.external_ids = external_ids;
                // The anime facts were of the old match.
                title.anime_facts = scryer_domain::AnimeFacts::default();
                title.year = None;
                title.overview = None;
                title.poster_url = None;
                title.poster_source_url = None;
                title.background_url = None;
                title.background_source_url = None;
                title.sort_title = None;
                title.slug = None;
                title.imdb_id = None;
                title.runtime_minutes = None;
                title.popularity = None;
                title.content_status = None;
                title.language = None;
                title.first_aired = None;
                title.network = None;
                title.studio = None;
                title.country = None;
                title.aliases.clear();
                title.tagged_aliases.clear();
                title.metadata_language = None;
                title.metadata_fetched_at = None;
                title.digital_release_date = None;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM title_images WHERE title_id = {}",
                    &[SqlArg::Text(title.id.clone())],
                )
                .await?;
                // The artworks and the choice were of the old match.
                crate::media::images::title_artwork_store::clear_title_artworks_tx(tx, &title.id)
                    .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE titles
                        SET poster_local_path = NULL,
                            background_local_path = NULL
                      WHERE id = {}",
                    &[SqlArg::Text(title.id.clone())],
                )
                .await?;
                persist_title_tx(
                    tx,
                    &title,
                    HydrationStateWrite::Reschedule,
                    MissingLabels::LeaveOut,
                )
                .await?;
                replace_title_metadata_tags_tx(tx, &title.id, &[]).await?;
                replace_title_metadata_ratings_tx(tx, &title.id, &TitleRatingSummary::default())
                    .await?;
                replace_title_credits_tx(tx, &title.id, &[]).await?;
                // A rematch leaves both sets not stored, so rules read them as
                // unknown until the new match is hydrated.
                crate::media::title_content_ratings::clear_title_content_ratings_tx(tx, &title.id)
                    .await?;
                crate::media::title_awards::clear_title_awards_tx(tx, &title.id).await?;
                crate::media::title_production_companies::replace_title_production_companies_tx(
                    tx,
                    &title.id,
                    &[],
                )
                .await?;
                // Frozen layout seasons belong to the old match's entries.
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM title_library_layout_assignments WHERE title_id = {}",
                    &[SqlArg::Text(title.id.clone())],
                )
                .await?;
                load_title_tx_or_not_found(tx, &id, true).await
            })
        })
        .await
    }

    async fn replace_title_monitor_selection(
        &self,
        title_id: &str,
        selection: Option<MonitorSelection>,
    ) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_title_monitor_selection",
            move |tx| {
                let title_id = title_id.clone();
                let selection = selection.clone();
                Box::pin(async move {
                    replace_monitor_selection_tx(
                        tx,
                        OWNER_KIND_TITLE,
                        &title_id,
                        selection.as_ref(),
                    )
                    .await
                })
            },
        )
        .await
    }

    async fn get_title_monitor_selection(
        &self,
        title_id: &str,
    ) -> AppResult<Option<MonitorSelection>> {
        load_monitor_selection(self.datastore.read_exec(), OWNER_KIND_TITLE, title_id).await
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        self.delete_title_row(id, None).await
    }

    async fn delete_recording_recycle_purge(
        &self,
        id: &str,
        recorded_at: DateTime<Utc>,
    ) -> AppResult<()> {
        self.delete_title_row(id, Some(recorded_at)).await
    }

    async fn list_recycle_purges(
        &self,
        limit: usize,
    ) -> AppResult<Vec<scryer_application::TitleRecyclePurge>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT title_id, library_id, recorded_at FROM title_recycle_purges
             ORDER BY recorded_at, title_id LIMIT {}",
            &[SqlArg::I64(limit.min(i64::MAX as usize) as i64)],
        )
        .await?;
        rows.iter()
            .map(|row| {
                Ok(scryer_application::TitleRecyclePurge {
                    title_id: row.text("title_id")?,
                    library_id: row.text("library_id")?,
                    recorded_at: row.timestamp("recorded_at")?,
                })
            })
            .collect()
    }

    async fn drop_recycle_purges_recorded_before(
        &self,
        cutoff: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<u32> {
        // A read first, so a pass with nothing that old writes nothing.
        let expired = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT title_id FROM title_recycle_purges WHERE recorded_at < {} LIMIT 1",
            &[SqlArg::Timestamp(cutoff)],
        )
        .await?;
        if expired.is_none() {
            return Ok(0);
        }
        let dropped = SqlRuntime::execute_write(
            &self.datastore,
            "drop_expired_recycle_purges",
            "DELETE FROM title_recycle_purges WHERE title_id IN (
               SELECT title_id FROM title_recycle_purges
                WHERE recorded_at < {}
                ORDER BY recorded_at, title_id
                LIMIT {}
             )",
            vec![
                SqlArg::Timestamp(cutoff),
                SqlArg::I64(limit.min(i64::MAX as usize) as i64),
            ],
        )
        .await?;
        Ok(u32::try_from(dropped).unwrap_or(u32::MAX))
    }

    async fn clear_recycle_purges(&self, title_ids: &[String]) -> AppResult<()> {
        if title_ids.is_empty() {
            return Ok(());
        }
        let title_ids = title_ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "clear_recycle_purges", move |tx| {
            let title_ids = title_ids.clone();
            Box::pin(async move {
                let (ids, per_statement) = id_list_statements(
                    &title_ids,
                    1,
                    0,
                    max_binds(&SqlExec::Tx(tx)),
                    TITLE_ID_LIST_BIND_CHUNK,
                );
                for chunk in ids.chunks(per_statement) {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "DELETE FROM title_recycle_purges WHERE title_id IN ({})",
                            sql_placeholders(chunk.len())
                        ),
                        &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn delete_titles_with_records(
        &self,
        ids: &[String],
        recycle_purge_recorded_at: Option<DateTime<Utc>>,
    ) -> AppResult<bool> {
        if ids.is_empty() {
            return Ok(true);
        }
        let ids = ids.to_vec();
        let cache_keys = ids.clone();
        let scope = TitleFolderWriteScope::marked();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_titles_with_records",
            move |tx| {
                let ids = ids.clone();
                Box::pin(async move {
                    let (ids, per_statement) = id_list_statements(
                        &ids,
                        1,
                        1,
                        max_binds(&SqlExec::Tx(tx)),
                        TITLE_ID_LIST_BIND_CHUNK,
                    );
                    let title_args = |chunk: &[String]| {
                        chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>()
                    };
                    // The rows the title-by-title cleanup removes after the
                    // downloads, in its order, then the title rows themselves.
                    const BY_TITLE: &[&str] = &[
                        "DELETE FROM manual_import_selection_candidates
                         WHERE selection_id IN (
                           SELECT id FROM manual_import_selections WHERE title_id IN ({ids})
                         )",
                        "DELETE FROM manual_import_selections WHERE title_id IN ({ids})",
                        "DELETE FROM pending_releases WHERE title_id IN ({ids})",
                        "DELETE FROM wanted_items WHERE title_id IN ({ids})",
                        "DELETE FROM download_submission_episode_links
                         WHERE download_id IN (
                             SELECT id FROM download_submissions WHERE title_id IN ({ids})
                         )",
                        "DELETE FROM download_submissions WHERE title_id IN ({ids})",
                        "DELETE FROM blocklist WHERE title_id IN ({ids})",
                        "DELETE FROM library_probe_signatures WHERE title_id IN ({ids})",
                        "DELETE FROM library_scan_unmatched_items WHERE title_id IN ({ids})",
                        "DELETE FROM indexer_search_learning WHERE title_id IN ({ids})",
                    ];
                    for chunk in ids.chunks(per_statement) {
                        let placeholders = sql_placeholders(chunk.len());
                        if let Some(recorded_at) = recycle_purge_recorded_at {
                            record_title_recycle_purges_tx(tx, chunk, recorded_at).await?;
                        }
                        for statement in BY_TITLE {
                            SqlRuntime::execute(
                                SqlExec::Tx(tx),
                                &statement.replace("{ids}", &placeholders),
                                &title_args(chunk),
                            )
                            .await?;
                        }
                        end_disc_titles_of_titles_tx(tx, chunk, Utc::now()).await?;
                        for id in chunk {
                            delete_title_search_projection_sql_tx(tx, id).await?;
                        }
                        let mut args = vec![SqlArg::Text(OWNER_KIND_TITLE.to_string())];
                        args.extend(title_args(chunk));
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!(
                                "DELETE FROM monitor_selections
                                 WHERE owner_kind = {{}} AND owner_id IN ({placeholders})"
                            ),
                            &args,
                        )
                        .await?;
                        let rows = SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!("DELETE FROM titles WHERE id IN ({placeholders})"),
                            &title_args(chunk),
                        )
                        .await?;
                        if rows != chunk.len() as u64 {
                            return Err(AppError::not_found_reason(
                                crate::error_reasons::TitleStoreReason::NotFound,
                                "a title in the batch no longer exists".to_string(),
                            ));
                        }
                    }
                    Ok(())
                })
            },
        )
        .await;
        drop(scope);
        // `title_anime_numbering_bridges` cascades with the title rows.
        for key in &cache_keys {
            self.invalidate_anime_numbering_bridge(key);
        }
        result.map(|()| true)
    }

    async fn assign_title_folders(&self, writes: &[TitleFolderWrite]) -> AppResult<()> {
        self.assign_title_folders_with_generation(writes).await.0
    }

    async fn assign_title_folders_with_generation(
        &self,
        writes: &[TitleFolderWrite],
    ) -> (AppResult<()>, Option<u64>) {
        if writes.is_empty() {
            return (Ok(()), None);
        }
        let writes = writes.to_vec();
        let scope = TitleFolderWriteScope::open();
        let proof = scope.proof();
        let result =
            SqlRuntime::run_in_transaction(&self.datastore, "assign_title_folders", move |tx| {
                let writes = writes.clone();
                let proof = proof.clone();
                Box::pin(async move { assign_title_folders_tx(tx, &proof, &writes).await })
            })
            .await;
        (result, scope.end())
    }

    fn title_folder_write_generation(&self) -> Option<u64> {
        title_folder_write_generation()
    }

    async fn list_title_folder_owners(&self) -> AppResult<Vec<(String, String)>> {
        // The order and the filter of `list_delete_preview_info` and its
        // callers' empty-folder filter, with only the two columns used.
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, folder_path FROM titles \
             WHERE folder_path IS NOT NULL AND folder_path <> '' ORDER BY id",
            &[],
        )
        .await?
        .into_iter()
        .map(|row| Ok((row.text("id")?, row.text("folder_path")?)))
        .collect()
    }

    async fn check_title_folder_writes(&self, writes: &[TitleFolderWrite]) -> AppResult<()> {
        if writes.is_empty() {
            return Ok(());
        }
        read_title_folder_write_plan(
            &mut TitleFolderPlanSource::Read(self.datastore.read_exec()),
            writes,
        )
        .await
        .map(|_| ())
    }

    async fn transfer_to_library(
        &self,
        id: &str,
        library_id: &str,
        root_folder_id: &str,
        facet: Option<MediaFacet>,
        drop_tag_prefixes: &[String],
    ) -> AppResult<()> {
        let id = id.to_string();
        let library_id = library_id.trim().to_string();
        let root_folder_id = root_folder_id.trim().to_string();
        let drop_tag_prefixes = drop_tag_prefixes.to_vec();
        if library_id.is_empty() || root_folder_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::LibraryStoreReason::TransferDestinationRequired,
                "a transfer needs both a destination library and a destination root".to_string(),
            ));
        }
        SqlRuntime::run_in_transaction(&self.datastore, "transfer_title_to_library", move |tx| {
            let id = id.clone();
            let library_id = library_id.clone();
            let root_folder_id = root_folder_id.clone();
            let facet = facet.clone();
            let drop_tag_prefixes = drop_tag_prefixes.clone();
            Box::pin(async move {
                let library = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT id FROM libraries WHERE id = {}",
                    &[SqlArg::Text(library_id.clone())],
                )
                .await?;
                if library.is_none() {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::LibraryStoreReason::DestinationLibraryNotFound,
                        format!("library {library_id} does not exist"),
                    ));
                }

                // Facet compatibility is the classifier's rule (FR-017) and is
                // settled before a plan can be confirmed; this write must not
                // second-guess it. What it does write, when the caller asks for
                // it, is the series↔anime conversion (FR-057) — in this same
                // transaction, because a row whose facet and library facet
                // disagree is rejected by every later root resolution.
                let mut title = load_title_canonical_tx_or_not_found(tx, &id, true).await?;
                title.library_id = library_id;
                title.root_folder_id = root_folder_id;
                if let Some(facet) = facet {
                    title.facet = facet;
                    // Values hydrated under the facet being left. The caller
                    // supplies the list; the store only applies it.
                    if !drop_tag_prefixes.is_empty() {
                        drop_title_values_by_legacy_prefix(&mut title, &drop_tag_prefixes);
                    }
                }
                // `persist_title_tx` rewrites the search and external-id
                // projections from the row it is given, so
                // `title_external_ids.library_id` *and* `.facet` follow the
                // title in the same transaction rather than being left pointing
                // at the library and facet it left (FR-055's match key).
                persist_title_tx(
                    tx,
                    &title,
                    HydrationStateWrite::Preserve,
                    MissingLabels::LeaveOut,
                )
                .await?;
                // Claims belong to the title's current library, including
                // historical claims surfaced to library-scoped operators.
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE lifecycle_claims SET library_id = {} WHERE title_id = {}",
                    &[
                        SqlArg::Text(title.library_id.clone()),
                        SqlArg::Text(id.clone()),
                    ],
                )
                .await?;
                // A title's choices for added quality profiles name its
                // library's keys; the ones the destination library does not
                // add would otherwise wait to revive under a later key of the
                // same name. Configuration rows only: files and acquisition
                // state are left as they are.
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM title_quality_profile_slots
                      WHERE title_id = {}
                        AND profile_slot NOT IN (
                            SELECT ls.profile_slot FROM library_quality_profile_slots ls
                             WHERE ls.library_id = {}
                        )",
                    &[
                        SqlArg::Text(id.clone()),
                        SqlArg::Text(title.library_id.clone()),
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn clear_metadata_language_for_all(&self) -> AppResult<u64> {
        let row_lock = match title_catalog_dialect_for_datastore(&self.datastore) {
            TitleCatalogSqlDialect::Sqlite => "",
            TitleCatalogSqlDialect::Postgres => " FOR UPDATE",
        };
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "clear_metadata_language_for_all",
            move |tx| {
                Box::pin(async move {
                    let mut after_id: Option<String> = None;
                    let mut cleared = 0;
                    loop {
                        let (sql, args) = match after_id.as_ref() {
                            Some(id) => (
                                "SELECT id, name FROM titles WHERE metadata_language IS NOT NULL AND id > {} ORDER BY id LIMIT 1000",
                                vec![SqlArg::Text(id.clone())],
                            ),
                            None => (
                                "SELECT id, name FROM titles WHERE metadata_language IS NOT NULL ORDER BY id LIMIT 1000",
                                vec![],
                            ),
                        };
                        let sql = format!("{sql}{row_lock}");
                        let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await?;
                        if rows.is_empty() {
                            break;
                        }
                        for row in rows {
                            let id = row.text("id")?;
                            let name = row.text("name")?;
                            cleared += SqlRuntime::execute(
                                SqlExec::Tx(tx),
                                "UPDATE titles SET metadata_language = NULL, catalog_sort_key = {}, catalog_name_tie_key = {} WHERE id = {}",
                                &[
                                    SqlArg::Text(title_catalog_sort_key(&name, None)),
                                    SqlArg::Text(title_catalog_name_tie_key(&name)),
                                    SqlArg::Text(id.clone()),
                                ],
                            )
                            .await?;
                            after_id = Some(id);
                        }
                    }
                    Ok(cleared)
                })
            },
        )
        .await
    }
}

async fn list_titles_via_sqlite_title_search_query(
    pool: &sqlx::SqlitePool,
    facet: Option<MediaFacet>,
    query: &str,
    include_external_ids: bool,
    fuzzy: Option<&scryer_infrastructure_library_search::TitleFuzzyIndex>,
) -> AppResult<Vec<Title>> {
    let Some(search_plan) = build_title_search_plan(facet, query) else {
        return Ok(Vec::new());
    };

    let match_ranks =
        scryer_infrastructure_library_search::resolve_title_match_ranks(fuzzy, &search_plan)
            .await?;
    let mut builder = QueryBuilder::<Sqlite>::new("");
    push_title_match_ranks_cte(&mut builder, &match_ranks);
    builder.push(format!(
        "SELECT {TITLE_COLUMNS} FROM ranked_title_matches
         JOIN titles ON titles.id = ranked_title_matches.title_id
         ORDER BY ranked_title_matches.rank ASC, LOWER(titles.name) ASC, titles.id ASC"
    ));

    let rows = builder
        .build()
        .fetch_all(pool)
        .await
        .map_err(repo_err)?
        .into_iter()
        .map(SqlRow::Sqlite)
        .collect::<Vec<_>>();

    decode_runtime_title_rows(
        &rows,
        PersistedTitleReadMode::Presentation,
        include_external_ids,
    )
}

fn normalize_lookup_slug(slug: &str) -> Option<String> {
    let trimmed = slug.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn single_slug_match(mut titles: Vec<Title>, slug: &str) -> AppResult<Option<Title>> {
    match titles.len() {
        0 => Ok(None),
        1 => Ok(titles.pop()),
        _ => Err(AppError::validation_refused(
            crate::error_reasons::TitleStoreReason::SlugAmbiguous,
            format!("slug '{slug}' maps to multiple titles"),
        )),
    }
}

/// One projected external identity: `(source, kind, value)`, all normalized.
///
/// `kind` is `""` when the id carries none, which is what the projection
/// column stores for user, plugin and pre-kind rows.
type NormalizedExternalId = (String, String, String);

/// The entries of `external_ids` that should be projected, with the index of
/// the `ExternalId` each one came from.
///
/// Besides trimming and lowercasing, this drops two kinds of redundancy:
/// exact repeats of the same triple, and a kindless `(source, value)` that a
/// kinded entry for the same `(source, value)` already covers -- the kinded
/// one is strictly more specific, so keeping both would project the same
/// identity twice.
fn normalized_external_id_entries(
    external_ids: &[ExternalId],
) -> Vec<(usize, NormalizedExternalId)> {
    let mut kinded = std::collections::HashSet::new();
    for external_id in external_ids {
        if let Some(kind) = external_id.normalized_kind() {
            let source = external_id.source.trim().to_ascii_lowercase();
            let value = external_id.value.trim().to_string();
            if !source.is_empty() && !value.is_empty() && !kind.is_empty() {
                kinded.insert((source, value));
            }
        }
    }

    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (index, external_id) in external_ids.iter().enumerate() {
        let source = external_id.source.trim().to_ascii_lowercase();
        let value = external_id.value.trim().to_string();
        if source.is_empty() || value.is_empty() {
            continue;
        }
        let kind = external_id.normalized_kind().unwrap_or_default();
        if kind.is_empty() && kinded.contains(&(source.clone(), value.clone())) {
            continue;
        }
        if seen.insert((source.clone(), kind.clone(), value.clone())) {
            out.push((index, (source, kind, value)));
        }
    }
    out
}

/// The probe-scoped ownership read, binding the three probe arrays and then
/// `library_count` library ids.
pub(crate) fn catalog_owned_title_records_matching_sql(
    postgres: bool,
    library_count: usize,
) -> String {
    let library_placeholders = std::iter::repeat_n("{}", library_count)
        .collect::<Vec<_>>()
        .join(", ");
    // Each branch is one indexed lookup (migration 0328); the union is
    // bounded by what the probe names, never by the catalog.
    format!(
        "WITH {ctes},
         matched(title_id) AS (
            SELECT external_ids.title_id
            FROM title_external_ids external_ids
            WHERE {external_value} IN (SELECT value FROM probe_values)
            UNION
            SELECT external_ids.title_id
            FROM title_external_ids external_ids
            WHERE {external_number} IN (SELECT value FROM probe_numbers)
            UNION
            SELECT titles.id
            FROM titles
            WHERE titles.imdb_id IS NOT NULL
              AND {imdb_value} IN (SELECT value FROM probe_values)
            UNION
            SELECT titles.id
            FROM titles
            WHERE titles.imdb_id IS NOT NULL
              AND {imdb_number} IN (SELECT value FROM probe_numbers)
            UNION
            SELECT id FROM probe_titles
         )
         SELECT titles.id AS title_id,
                titles.facet AS facet,
                titles.imdb_id AS imdb_id,
                external_ids.source AS external_source,
                external_ids.external_id AS external_id
           FROM matched
           JOIN titles
             ON titles.id = matched.title_id
           LEFT JOIN title_external_ids external_ids
             ON external_ids.title_id = titles.id
          WHERE titles.library_id IN ({library_placeholders})
          ORDER BY titles.id ASC, external_ids.source ASC, external_ids.external_id ASC",
        ctes = owned_probe::probe_ctes(postgres),
        external_value = owned_probe::probe_value_expression("external_ids.external_id"),
        external_number =
            owned_probe::probe_numeric_expression(postgres, "external_ids.external_id"),
        imdb_value = owned_probe::probe_value_expression("titles.imdb_id"),
        imdb_number = owned_probe::probe_numeric_expression(postgres, "titles.imdb_id"),
    )
}

fn catalog_owned_title_records_from_rows(
    rows: Vec<SqlRow>,
) -> AppResult<Vec<CatalogOwnedTitleRecord>> {
    let mut titles = Vec::<CatalogOwnedTitleRecord>::new();
    for row in rows {
        let Some(facet) = readable_facet(&row)? else {
            continue;
        };
        let title_id = row.text("title_id")?;
        if titles.last().is_none_or(|title| title.id != title_id) {
            titles.push(CatalogOwnedTitleRecord {
                id: title_id.clone(),
                facet,
                imdb_id: row.opt_text("imdb_id")?,
                external_ids: Vec::new(),
            });
        }
        let (Some(source), Some(value)) = (
            row.opt_text("external_source")?,
            row.opt_text("external_id")?,
        ) else {
            continue;
        };
        if let Some(title) = titles.last_mut() {
            title
                .external_ids
                .push(CatalogOwnedExternalIdRecord { source, value });
        }
    }
    Ok(titles)
}

fn normalized_external_ids(external_ids: &[ExternalId]) -> Vec<NormalizedExternalId> {
    normalized_external_id_entries(external_ids)
        .into_iter()
        .map(|(_, triple)| triple)
        .collect()
}

/// Titles in any library claiming an id, the id compared without case. The
/// `LOWER(external_id)` spelling must match the expression of
/// `idx_title_external_ids_source_value_nocase`, or the lookup scans the table.
const FIND_TITLES_BY_EXTERNAL_ID_SQL: &str = "SELECT DISTINCT title_id FROM title_external_ids \
     WHERE source = {} AND LOWER(external_id) = LOWER({})";

/// `source:kind:id`, matching `ExternalId::key` and SMG's own rendering.
fn external_id_key(source: &str, kind: &str, value: &str) -> String {
    if kind.is_empty() {
        format!("{source}:{value}")
    } else {
        format!("{source}:{kind}:{value}")
    }
}

/// The name a selected column is read by: its alias for a list read through a
/// view.
fn title_column_name(column: &str) -> &str {
    column
        .rsplit_once(" AS ")
        .map_or(column, |(_, alias)| alias)
}

/// Whether a column is a list kept in child rows.
fn is_title_child_list(name: &str) -> bool {
    matches!(name, "tags" | "search_languages" | "search_aliases")
}

/// Fill in the labels, search languages and search aliases of titles whose
/// rows were read without them.
async fn attach_title_child_lists(
    datastore: &StoreDatastore,
    titles: &mut [Title],
) -> AppResult<()> {
    let columns = TITLE_COLUMNS
        .split(',')
        .map(str::trim)
        .filter(|column| is_title_child_list(title_column_name(column)))
        .collect::<Vec<_>>()
        .join(", ");
    for titles in titles.chunks_mut(max_binds(&datastore.read_exec())) {
        let ids = titles
            .iter()
            .map(|title| SqlArg::Text(title.id.clone()))
            .collect::<Vec<_>>();
        let placeholders = std::iter::repeat_n("{}", ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let rows = SqlRuntime::fetch_all(
            datastore.read_exec(),
            &format!("SELECT id, {columns} FROM titles WHERE id IN ({placeholders})"),
            &ids,
        )
        .await?;
        let mut lists = std::collections::HashMap::with_capacity(rows.len());
        for row in &rows {
            lists.insert(row.text("id")?, row);
        }
        for title in titles {
            // A title deleted since its page was read keeps empty lists.
            let Some(row) = lists.get(&title.id).copied() else {
                continue;
            };
            title.tags = decode_title_json_or_default(row, "tags")?;
            if let Some(languages) = title.options.search_languages.as_mut() {
                *languages = decode_title_json_or_default(row, "search_languages")?;
            }
            title.options.search_aliases = decode_title_json_or_default(row, "search_aliases")?;
        }
    }
    Ok(())
}

fn title_column_selected(column: &str, projection: TitleListProjection) -> bool {
    let p = projection.row;
    match title_column_name(column) {
        "id" | "library_id" | "facet" => true,
        "external_ids" => projection.include_external_ids,
        "name" => p.name,
        "monitored" => p.monitored,
        "tags" => p.tags,
        "root_folder_id" => p.root_folder_id,
        "created_by" => p.created_by,
        "created_at" => p.created_at,
        "year" => p.year,
        "overview" => p.overview,
        "poster_url" | "poster_local_path" => p.poster,
        "background_url" | "background_local_path" => p.background,
        "sort_title" => p.sort_title,
        "catalog_sort_key" => p.catalog_sort_key,
        "slug" => p.slug,
        "imdb_id" => p.imdb_id,
        "runtime_minutes" => p.runtime_minutes,
        "popularity" => p.popularity,
        "content_status" => p.content_status,
        "language" => p.language,
        "first_aired" => p.first_aired,
        "network" => p.network,
        "studio" => p.studio,
        "country" => p.country,
        "aliases" => p.aliases,
        "tagged_aliases_json" => p.tagged_aliases,
        "metadata_language" => p.metadata_language,
        "metadata_fetched_at" => p.metadata_fetched_at,
        "min_availability" => p.min_availability,
        "digital_release_date" => p.digital_release_date,
        "movie_release_dates_json" => p.movie_release_dates,
        "folder_path" => p.folder_path,
        // The title's settings and anime facts travel with its labels.
        "quality_profile_id"
        | "release_numbering"
        | "monitor_type"
        | "monitor_specials"
        | "inter_season_movies"
        | "filler_policy"
        | "recap_policy"
        | "search_languages_override"
        | "search_languages"
        | "search_aliases"
        | "use_season_folders"
        | "library_numbering"
        | "library_layout_applied"
        | "community_layout_available"
        | "anime_mal_score"
        | "anime_media_type"
        | "anime_status" => p.tags,
        _ => unreachable!("unknown title projection column"),
    }
}

/// Only list projections may supply defaults for deliberately unread columns.
/// Full-record reads retain strict decoding and still reject missing columns.
struct SelectedTitleRow<'a> {
    row: &'a SqlRow,
    projection: TitleListProjection,
    child_lists: ChildLists,
}

/// Where a title row's label and search lists come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChildLists {
    /// The row holds them.
    InRow,
    /// [`attach_title_child_lists`] fills them in.
    ReadAfter,
}

impl TitleProjectionRow for SelectedTitleRow<'_> {
    fn text(&self, column: &str) -> AppResult<String> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::text(self.row, column)
        } else {
            Ok(String::new())
        }
    }
    fn opt_text(&self, column: &str) -> AppResult<Option<String>> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::opt_text(self.row, column)
        } else {
            Ok(None)
        }
    }
    fn bool(&self, column: &str) -> AppResult<bool> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::bool(self.row, column)
        } else {
            Ok(false)
        }
    }
    fn timestamp(&self, column: &str) -> AppResult<DateTime<Utc>> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::timestamp(self.row, column)
        } else {
            Ok(DateTime::UNIX_EPOCH)
        }
    }
    fn opt_timestamp(&self, column: &str) -> AppResult<Option<DateTime<Utc>>> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::opt_timestamp(self.row, column)
        } else {
            Ok(None)
        }
    }
    fn opt_i32(&self, column: &str) -> AppResult<Option<i32>> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::opt_i32(self.row, column)
        } else {
            Ok(None)
        }
    }
    fn opt_f64(&self, column: &str) -> AppResult<Option<f64>> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::opt_f64(self.row, column)
        } else {
            Ok(None)
        }
    }
    fn opt_bool(&self, column: &str) -> AppResult<Option<bool>> {
        if title_column_selected(column, self.projection) {
            TitleProjectionRow::opt_bool(self.row, column)
        } else {
            Ok(None)
        }
    }
    fn opt_json_as<T: DeserializeOwned>(&self, column: &str) -> AppResult<Option<T>> {
        let read_after = self.child_lists == ChildLists::ReadAfter && is_title_child_list(column);
        if !read_after && title_column_selected(column, self.projection) {
            TitleProjectionRow::opt_json_as(self.row, column)
        } else {
            Ok(None)
        }
    }
}

trait TitleProjectionRow {
    fn text(&self, column: &str) -> AppResult<String>;
    fn opt_text(&self, column: &str) -> AppResult<Option<String>>;
    fn bool(&self, column: &str) -> AppResult<bool>;
    fn timestamp(&self, column: &str) -> AppResult<DateTime<Utc>>;
    fn opt_timestamp(&self, column: &str) -> AppResult<Option<DateTime<Utc>>>;
    fn opt_i32(&self, column: &str) -> AppResult<Option<i32>>;
    fn opt_f64(&self, column: &str) -> AppResult<Option<f64>>;
    fn opt_bool(&self, column: &str) -> AppResult<Option<bool>>;
    fn opt_json_as<T: DeserializeOwned>(&self, column: &str) -> AppResult<Option<T>>;
}

impl TitleProjectionRow for sqlx::sqlite::SqliteRow {
    fn text(&self, column: &str) -> AppResult<String> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_text(&self, column: &str) -> AppResult<Option<String>> {
        self.try_get(column).map_err(repo_err)
    }

    fn bool(&self, column: &str) -> AppResult<bool> {
        let value: i64 = self.try_get(column).map_err(repo_err)?;
        Ok(value != 0)
    }

    fn timestamp(&self, column: &str) -> AppResult<DateTime<Utc>> {
        let raw: String = self.try_get(column).map_err(repo_err)?;
        parse_utc_datetime(&raw)
    }

    fn opt_timestamp(&self, column: &str) -> AppResult<Option<DateTime<Utc>>> {
        let raw: Option<String> = self.try_get(column).map_err(repo_err)?;
        match raw {
            Some(value) => parse_utc_datetime(&value).map(Some),
            None => Ok(None),
        }
    }

    fn opt_i32(&self, column: &str) -> AppResult<Option<i32>> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_f64(&self, column: &str) -> AppResult<Option<f64>> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_bool(&self, column: &str) -> AppResult<Option<bool>> {
        let value: Option<i64> = self.try_get(column).map_err(repo_err)?;
        Ok(value.map(|value| value != 0))
    }

    fn opt_json_as<T: DeserializeOwned>(&self, column: &str) -> AppResult<Option<T>> {
        decode_sqlite_title_json(self, column)
    }
}

impl TitleProjectionRow for PgRow {
    fn text(&self, column: &str) -> AppResult<String> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_text(&self, column: &str) -> AppResult<Option<String>> {
        self.try_get(column).map_err(repo_err)
    }

    fn bool(&self, column: &str) -> AppResult<bool> {
        self.try_get(column).map_err(repo_err)
    }

    fn timestamp(&self, column: &str) -> AppResult<DateTime<Utc>> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_timestamp(&self, column: &str) -> AppResult<Option<DateTime<Utc>>> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_i32(&self, column: &str) -> AppResult<Option<i32>> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_f64(&self, column: &str) -> AppResult<Option<f64>> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_bool(&self, column: &str) -> AppResult<Option<bool>> {
        self.try_get(column).map_err(repo_err)
    }

    fn opt_json_as<T: DeserializeOwned>(&self, column: &str) -> AppResult<Option<T>> {
        scryer_infrastructure_sql::runtime::postgres_row_json_as(self, column)
    }
}

impl TitleProjectionRow for SqlRow {
    fn text(&self, column: &str) -> AppResult<String> {
        SqlRow::text(self, column)
    }

    fn opt_text(&self, column: &str) -> AppResult<Option<String>> {
        match self {
            SqlRow::Sqlite(row) => row.try_get(column).map_err(repo_err),
            SqlRow::Postgres(row) => row.try_get(column).map_err(repo_err),
        }
    }

    fn bool(&self, column: &str) -> AppResult<bool> {
        SqlRow::bool(self, column)
    }

    fn timestamp(&self, column: &str) -> AppResult<DateTime<Utc>> {
        SqlRow::timestamp(self, column)
    }

    fn opt_timestamp(&self, column: &str) -> AppResult<Option<DateTime<Utc>>> {
        match self {
            SqlRow::Sqlite(row) => {
                let raw: Option<String> = row.try_get(column).map_err(repo_err)?;
                raw.map(|value| parse_utc_datetime(&value)).transpose()
            }
            SqlRow::Postgres(row) => row.try_get(column).map_err(repo_err),
        }
    }

    fn opt_i32(&self, column: &str) -> AppResult<Option<i32>> {
        self.opt_i64(column)?
            .map(|value| {
                i32::try_from(value).map_err(|_| {
                    AppError::Repository(format!(
                        "value out of range for i32 column {column}: {value}"
                    ))
                })
            })
            .transpose()
    }

    fn opt_f64(&self, column: &str) -> AppResult<Option<f64>> {
        SqlRow::opt_f64(self, column)
    }

    fn opt_bool(&self, column: &str) -> AppResult<Option<bool>> {
        match self {
            SqlRow::Sqlite(row) => TitleProjectionRow::opt_bool(row, column),
            SqlRow::Postgres(row) => TitleProjectionRow::opt_bool(row, column),
        }
    }

    fn opt_json_as<T: DeserializeOwned>(&self, column: &str) -> AppResult<Option<T>> {
        match self {
            SqlRow::Sqlite(row) => decode_sqlite_title_json(row, column),
            SqlRow::Postgres(row) => {
                scryer_infrastructure_sql::runtime::postgres_row_json_as(row, column)
            }
        }
    }
}

/// A title JSON column on SQLite: NULL reads as absent, and any other text,
/// blank included, must be JSON. Every title writer binds a serialized value,
/// so blank text is a corrupt row and is returned as an error.
fn decode_sqlite_title_json<T: DeserializeOwned>(
    row: &sqlx::sqlite::SqliteRow,
    column: &str,
) -> AppResult<Option<T>> {
    let raw: Option<&str> = row.try_get(column).map_err(repo_err)?;
    raw.map(scryer_infrastructure_sql::json::decode_stored_json)
        .transpose()
}

fn decode_title_json_or_default<T, R>(row: &R, column: &str) -> AppResult<T>
where
    T: DeserializeOwned + Default,
    R: TitleProjectionRow,
{
    Ok(row.opt_json_as(column)?.unwrap_or_default())
}

fn decode_runtime_title_rows(
    rows: &[SqlRow],
    mode: PersistedTitleReadMode,
    include_external_ids: bool,
) -> AppResult<Vec<Title>> {
    let base_path = normalized_base_path();
    rows.iter()
        .filter_map(|row| {
            title_from_projection_row(row, mode, include_external_ids, &base_path).transpose()
        })
        .collect()
}

fn decode_optional_runtime_title_row(
    row: Option<&SqlRow>,
    mode: PersistedTitleReadMode,
    include_external_ids: bool,
) -> AppResult<Option<Title>> {
    let base_path = normalized_base_path();
    row.map(|row| title_from_projection_row(row, mode, include_external_ids, &base_path))
        .transpose()
        .map(Option::flatten)
}

/// `None` for a row whose stored facet this build cannot read: no title can be
/// made of it, so lists leave it out and single reads answer not found.
fn title_from_projection_row<R>(
    row: &R,
    mode: PersistedTitleReadMode,
    include_external_ids: bool,
    base_path: &str,
) -> AppResult<Option<Title>>
where
    R: TitleProjectionRow,
{
    let Ok(facet) = MediaFacet::from_stored(&row.text("facet")?) else {
        return Ok(None);
    };
    let title = Title {
        id: row.text("id")?,
        library_id: row
            .opt_text("library_id")?
            .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet)),
        name: row.text("name")?,
        facet,
        monitored: row.bool("monitored")?,
        tags: decode_title_json_or_default(row, "tags")?,
        external_ids: if include_external_ids {
            decode_title_json_or_default(row, "external_ids")?
        } else {
            Vec::new()
        },
        root_folder_id: row.text("root_folder_id")?,
        created_by: row.opt_text("created_by")?,
        created_at: row.timestamp("created_at")?,
        year: row.opt_i32("year")?,
        overview: row.opt_text("overview")?,
        poster_url: row.opt_text("poster_url")?,
        poster_source_url: None,
        background_url: row.opt_text("background_url")?,
        background_source_url: None,
        sort_title: row.opt_text("sort_title")?,
        catalog_sort_key: row.text("catalog_sort_key")?,
        slug: row.opt_text("slug")?,
        imdb_id: row.opt_text("imdb_id")?,
        runtime_minutes: row.opt_i32("runtime_minutes")?,
        popularity: row.opt_f64("popularity")?,
        canonical_tags: vec![],
        content_status: row.opt_text("content_status")?,
        language: row.opt_text("language")?,
        first_aired: row.opt_text("first_aired")?,
        network: row.opt_text("network")?,
        studio: row.opt_text("studio")?,
        country: row.opt_text("country")?,
        aliases: decode_title_json_or_default(row, "aliases")?,
        tagged_aliases: decode_title_json_or_default(row, "tagged_aliases_json")?,
        metadata_language: row.opt_text("metadata_language")?,
        metadata_fetched_at: row.opt_timestamp("metadata_fetched_at")?,
        min_availability: row.opt_text("min_availability")?,
        digital_release_date: row.opt_text("digital_release_date")?,
        movie_release_dates: row
            .opt_text("movie_release_dates_json")?
            .map(|value| scryer_codec::json::from_str(&value).map_err(repo_err))
            .transpose()?,
        folder_path: row.opt_text("folder_path")?,
        options: decode_title_options(row)?,
        anime_facts: scryer_domain::AnimeFacts {
            mal_score: row.opt_f64("anime_mal_score")?,
            media_type: row
                .opt_text("anime_media_type")?
                .as_deref()
                .map(scryer_domain::AnimeMediaType::from_code),
            status: row
                .opt_text("anime_status")?
                .as_deref()
                .map(scryer_domain::AnimeStatus::from_code),
        },
    };

    let poster_local_path = row.opt_text("poster_local_path")?;
    let background_local_path = row.opt_text("background_local_path")?;

    Ok(Some(finalize_persisted_title(
        title,
        PersistedTitleDecodeOptions {
            mode,
            include_external_ids,
            base_path,
            poster_local_path: poster_local_path.as_deref(),
            background_local_path: background_local_path.as_deref(),
        },
    )))
}

/// A title's own settings from its columns and list views. A stored code
/// this build does not know reads as unset, so the title falls back to the
/// default the setting has when unset.
fn decode_title_options<R: TitleProjectionRow>(row: &R) -> AppResult<scryer_domain::TitleOptions> {
    use scryer_domain::{
        FillerPolicy, LibraryNumbering, MonitorType, RecapPolicy, ReleaseNumbering,
    };
    let code = |column: &str| row.opt_text(column);
    Ok(scryer_domain::TitleOptions {
        quality_profile_id: code("quality_profile_id")?,
        release_numbering: code("release_numbering")?
            .as_deref()
            .and_then(ReleaseNumbering::from_code),
        monitor_type: code("monitor_type")?
            .as_deref()
            .and_then(MonitorType::from_code),
        monitor_specials: row.opt_bool("monitor_specials")?,
        inter_season_movies: row.opt_bool("inter_season_movies")?,
        filler_policy: code("filler_policy")?
            .as_deref()
            .and_then(FillerPolicy::from_code),
        recap_policy: code("recap_policy")?
            .as_deref()
            .and_then(RecapPolicy::from_code),
        search_languages: if row.bool("search_languages_override")? {
            Some(decode_title_json_or_default(row, "search_languages")?)
        } else {
            None
        },
        search_aliases: decode_title_json_or_default(row, "search_aliases")?,
        use_season_folders: row.opt_bool("use_season_folders")?,
        library_numbering: code("library_numbering")?
            .as_deref()
            .and_then(LibraryNumbering::from_code),
        library_layout_applied: row.bool("library_layout_applied")?,
        community_layout_available: row.bool("community_layout_available")?,
    })
}

/// A `titles` row whose stored facet this build can read. For a statement that
/// has already narrowed its rows and pages, limits or returns bare ids.
const READABLE_FACET_SQL: &str = "LOWER(facet) IN ('anime', 'movie', 'series')";

/// The same condition for the catalog's page and counts, which can cover the
/// whole table: the few unreadable rows are found once, by the gaps between
/// the known facets in the facet index, so the count of a library still reads
/// only its own index.
const CATALOG_READABLE_FACET_SQL: &str = "titles.id NOT IN (SELECT unreadable.id FROM titles unreadable \
     WHERE (unreadable.facet < 'anime' \
        OR (unreadable.facet > 'anime' AND unreadable.facet < 'movie') \
        OR (unreadable.facet > 'movie' AND unreadable.facet < 'series') \
        OR unreadable.facet > 'series') \
       AND LOWER(unreadable.facet) NOT IN ('anime', 'movie', 'series'))";

/// The row's facet, or `None` when this build cannot read it.
fn readable_facet(row: &SqlRow) -> AppResult<Option<MediaFacet>> {
    Ok(MediaFacet::from_stored(&row.text("facet")?).ok())
}

/// The library a stored title belongs to. A row without one falls back to its
/// facet's default library; when the facet cannot be read either, the title
/// belongs to no library this build knows, which the empty id says.
fn stored_title_library_id(library_id: Option<String>, facet: Option<&MediaFacet>) -> String {
    library_id.unwrap_or_else(|| {
        facet
            .map(scryer_domain::default_library_id_for_facet)
            .unwrap_or_default()
    })
}

/// Keeps a row whose facet cannot be read: these reads decide whose folder a
/// path is, and a title left out would leave its folder unprotected.
fn delete_preview_info_from_row(row: &SqlRow) -> AppResult<TitleDeletePreviewInfo> {
    let facet = MediaFacet::from_stored(&row.text("facet")?);
    Ok(TitleDeletePreviewInfo {
        title_id: row.text("id")?,
        library_id: stored_title_library_id(row.opt_text("library_id")?, facet.as_ref().ok()),
        title_name: row.text("name")?,
        facet,
        folder_path: row.opt_text("folder_path")?,
    })
}

fn apply_title_metadata_update(title: &mut Title, metadata: TitleMetadataUpdate) -> AppResult<()> {
    if let Some(name) = metadata.name.filter(|value| !value.is_empty()) {
        title.name = name;
    }
    if metadata.year.is_some() {
        title.year = metadata.year;
    }
    merge_optional_title_text(&mut title.overview, metadata.overview);
    merge_optional_title_text(&mut title.poster_url, metadata.poster_url);
    merge_optional_title_text(&mut title.background_url, metadata.background_url);
    merge_optional_title_text(&mut title.sort_title, metadata.sort_title);
    merge_optional_title_text(&mut title.slug, metadata.slug);
    merge_optional_title_text(&mut title.imdb_id, metadata.imdb_id);
    if metadata.runtime_minutes.is_some() {
        title.runtime_minutes = metadata.runtime_minutes;
    }
    title.popularity = metadata.popularity;
    merge_optional_title_text(&mut title.content_status, metadata.content_status);
    match metadata.language {
        MetadataFieldUpdate::Unchanged => {}
        MetadataFieldUpdate::Set(language) => title.language = Some(language),
        MetadataFieldUpdate::Clear => title.language = None,
    }
    merge_optional_title_text(&mut title.first_aired, metadata.first_aired);
    merge_optional_title_text(&mut title.network, metadata.network);
    merge_optional_title_text(&mut title.studio, metadata.studio);
    merge_optional_title_text(&mut title.country, metadata.country);
    if !metadata.aliases.is_empty() {
        title.aliases = metadata.aliases;
    }
    if !metadata.tagged_aliases.is_empty() {
        title.tagged_aliases = metadata.tagged_aliases;
    }
    merge_optional_title_text(&mut title.metadata_language, metadata.metadata_language);
    if let Some(raw) = metadata.metadata_fetched_at
        && !raw.is_empty()
    {
        title.metadata_fetched_at = Some(parse_utc_datetime(&raw)?);
    }
    merge_optional_title_text(
        &mut title.digital_release_date,
        metadata.digital_release_date,
    );
    if let Some(min_availability) = metadata.min_availability {
        title.min_availability = min_availability;
    }
    if let Some(movie_release_dates) = metadata.movie_release_dates {
        title.movie_release_dates = Some(movie_release_dates);
    }
    merge_title_external_ids(&mut title.external_ids, metadata.extra_external_ids);
    let facts = metadata.anime_facts;
    if facts.mal_score.is_some() {
        title.anime_facts.mal_score = facts.mal_score;
    }
    if facts.media_type.is_some() {
        title.anime_facts.media_type = facts.media_type;
    }
    if facts.status.is_some() {
        title.anime_facts.status = facts.status;
    }
    if let Some(available) = metadata.community_layout_available {
        title.options.community_layout_available = available;
    }
    Ok(())
}

/// Whether a title write should queue background hydration. This must accept
/// every title `MovieTitleRef::from_title` / `SeriesTitleRef::from_title`
/// accepts, or the worker never sees a title it could hydrate. Accepting one
/// it then rejects costs a warning: the worker logs it and clears retry state.
fn title_has_supported_hydration_identity(title: &Title) -> bool {
    external_ids_support_title_hydration(&title.facet, &title.external_ids)
        // Both title refs fall back to the stored IMDb id.
        || title
            .imdb_id
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
}

fn external_ids_support_title_hydration(facet: &MediaFacet, external_ids: &[ExternalId]) -> bool {
    external_ids.iter().any(|external_id| {
        if external_id.value.trim().is_empty() {
            return false;
        }
        match external_id.source.trim().to_ascii_lowercase().as_str() {
            "tvdb" | "smg" => true,
            // A series or anime title also carries its mapped movies' TMDB and
            // IMDb ids, so only ids not kinded as something else name it.
            "tmdb" | "imdb" => {
                scryer_application::facet_definition(facet).metadata_entity
                    == scryer_application::MetadataEntity::Movie
                    || external_id.kind.as_deref().is_none_or(|kind| {
                        let kind = kind.trim();
                        kind.is_empty()
                            || kind.eq_ignore_ascii_case(
                                scryer_application::MetadataEntity::Series.as_str(),
                            )
                    })
            }
            // The anime catalogues name a series SMG can answer or create; a
            // movie is never looked up by them.
            "anidb" | "mal" | "anilist" => {
                scryer_application::facet_definition(facet).metadata_entity
                    == scryer_application::MetadataEntity::Series
                    && external_id
                        .value
                        .trim()
                        .parse::<i64>()
                        .is_ok_and(|id| id > 0)
                    && external_id.kind.as_deref().is_none_or(|kind| {
                        let kind = kind.trim();
                        kind.is_empty()
                            || kind.eq_ignore_ascii_case(
                                scryer_application::MetadataEntity::Series.as_str(),
                            )
                            || kind.eq_ignore_ascii_case(ExternalId::ANIME_KIND)
                    })
            }
            _ => false,
        }
    })
}

fn merge_optional_title_text(target: &mut Option<String>, incoming: Option<String>) {
    if let Some(incoming) = incoming
        && !incoming.is_empty()
    {
        *target = Some(incoming);
    }
}

fn merge_title_external_ids(target: &mut Vec<ExternalId>, incoming: Vec<ExternalId>) {
    // Replace each provider's previous set once, not once per incoming id:
    // a provider can supply several identities with distinct entity kinds.
    target.retain(|candidate| {
        !incoming
            .iter()
            .any(|external_id| external_id.source == candidate.source)
    });
    for external_id in incoming {
        if !target.contains(&external_id) {
            target.push(external_id);
        }
    }
}

const TITLE_TAG_DEFINITION_COLUMNS: &str = "tag_definition.id AS id,
    tag_definition.label AS label,
    tag_definition.description AS description,
    tag_definition.created_by AS created_by,
    tag_definition.created_at AS created_at,
    tag_definition.updated_at AS updated_at";

fn decode_title_tag_definition(row: &SqlRow) -> AppResult<TitleTagDefinition> {
    Ok(TitleTagDefinition {
        id: row.text("id")?,
        label: row.text("label")?,
        description: row.opt_text("description")?,
        created_by: row.opt_text("created_by")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn duplicate_title_tag_label_error(label: &str) -> AppError {
    AppError::validation_refused(
        crate::error_reasons::TitleTagReason::AlreadyExists,
        format!("a tag named '{label}' already exists"),
    )
}

async fn load_title_tag_definition_tx(
    tx: &mut SqlTx<'_>,
    id: &str,
) -> AppResult<Option<TitleTagDefinition>> {
    let sql = format!(
        "SELECT {TITLE_TAG_DEFINITION_COLUMNS}
           FROM title_tag_definitions AS tag_definition
          WHERE tag_definition.id = {{}}"
    );
    SqlRuntime::fetch_optional(SqlExec::Tx(tx), &sql, &[SqlArg::Text(id.to_string())])
        .await?
        .as_ref()
        .map(decode_title_tag_definition)
        .transpose()
}

async fn load_title_tag_definition_tx_or_not_found(
    tx: &mut SqlTx<'_>,
    id: &str,
) -> AppResult<TitleTagDefinition> {
    load_title_tag_definition_tx(tx, id).await?.ok_or_else(|| {
        AppError::not_found_reason(
            crate::error_reasons::TitleTagReason::NotFound,
            format!("title tag {id}"),
        )
    })
}

async fn load_title_tag_definition_by_label_tx(
    tx: &mut SqlTx<'_>,
    label: &str,
) -> AppResult<Option<TitleTagDefinition>> {
    let sql = format!(
        "SELECT {TITLE_TAG_DEFINITION_COLUMNS}
           FROM title_tag_definitions AS tag_definition
          WHERE tag_definition.label = {{}}"
    );
    SqlRuntime::fetch_optional(SqlExec::Tx(tx), &sql, &[SqlArg::Text(label.to_string())])
        .await?
        .as_ref()
        .map(decode_title_tag_definition)
        .transpose()
}

/// Apply an add/remove patch to an owner's labels.
///
/// Removals run first so a label named in both lists survives, which is what an
/// "add these, remove those" form submitting its whole state means.
pub(crate) fn apply_user_tag_patch(
    tags: &mut Vec<String>,
    add: &[String],
    remove: &[String],
) -> AppResult<()> {
    let stored = tags.len();
    tags.retain(|tag| !remove.iter().any(|removed| removed == tag));
    for label in add {
        if !tags.iter().any(|tag| tag == label) {
            tags.push(label.clone());
        }
    }

    let user_tag_count = tags.len();
    if !title_tag_count_allowed(user_tag_count, stored) {
        return Err(AppError::validation_refused(
            crate::error_reasons::TitleTagReason::LimitExceeded,
            format!(
                "a title can carry at most {MAX_USER_TAGS_PER_TITLE} tags; this change would leave it with {user_tag_count}"
            ),
        ));
    }
    Ok(())
}

fn build_name_filtered_title_list_sql(
    facet: Option<MediaFacet>,
    library_ids: Option<&[String]>,
    query: &str,
) -> (String, Vec<SqlArg>) {
    let mut sql = format!("SELECT {TITLE_COLUMNS} FROM titles");
    let mut where_clauses = Vec::<String>::new();
    let mut args = Vec::new();

    if let Some(library_ids) = library_ids {
        if library_ids.is_empty() {
            where_clauses.push("1 = 0".to_string());
        } else {
            let placeholders = std::iter::repeat_n("{}", library_ids.len())
                .collect::<Vec<_>>()
                .join(", ");
            where_clauses.push(format!("library_id IN ({placeholders})"));
            args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        }
    }

    if let Some(facet) = facet {
        where_clauses.push("facet = {}".to_string());
        args.push(SqlArg::Text(facet.as_str().to_string()));
    }

    where_clauses.push("LOWER(name) LIKE {}".to_string());
    args.push(SqlArg::Text(format!("%{}%", query.to_lowercase())));

    sql.push_str(" WHERE ");
    sql.push_str(&where_clauses.join(" AND "));
    sql.push_str(" ORDER BY LOWER(name), id");
    (sql, args)
}

fn build_plain_title_list_sql(
    facet: Option<MediaFacet>,
    library_ids: Option<&[String]>,
) -> (String, Vec<SqlArg>) {
    build_title_list_sql_selecting(TITLE_COLUMNS, facet, library_ids)
}

fn build_title_list_sql_selecting(
    columns: &str,
    facet: Option<MediaFacet>,
    library_ids: Option<&[String]>,
) -> (String, Vec<SqlArg>) {
    let mut sql = format!("SELECT {columns} FROM titles");
    let mut where_clauses = Vec::<String>::new();
    let mut args = Vec::new();

    if let Some(facet) = facet {
        where_clauses.push("facet = {}".to_string());
        args.push(SqlArg::Text(facet.as_str().to_string()));
    }

    if let Some(library_ids) = library_ids {
        if library_ids.is_empty() {
            where_clauses.push("1 = 0".to_string());
        } else {
            let placeholders = std::iter::repeat_n("{}", library_ids.len())
                .collect::<Vec<_>>()
                .join(", ");
            where_clauses.push(format!("library_id IN ({placeholders})"));
            args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        }
    }

    if !where_clauses.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&where_clauses.join(" AND "));
    }
    sql.push_str(" ORDER BY LOWER(name), id");
    (sql, args)
}

fn build_title_catalog_count_sql(
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    filter: &TitleCatalogFilter,
    dialect: TitleCatalogSqlDialect,
) -> (String, Vec<SqlArg>) {
    let mut sql = "SELECT COUNT(*) AS count FROM titles".to_string();
    let (where_sql, args) =
        build_title_catalog_where_sql(facet, library_ids, query, filter, dialect);
    if !where_sql.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&where_sql);
    }
    (sql, args)
}

async fn fetch_title_catalog_count(
    datastore: &StoreDatastore,
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    filter: &TitleCatalogFilter,
) -> AppResult<usize> {
    let (sql, args) = build_title_catalog_count_sql(
        facet,
        library_ids,
        query,
        filter,
        title_catalog_dialect_for_datastore(datastore),
    );
    Ok(
        SqlRuntime::fetch_optional(datastore.read_exec(), &sql, &args)
            .await?
            .map(|row| row.i64("count"))
            .transpose()?
            .unwrap_or(0)
            .max(0) as usize,
    )
}

/// Each library's managed bytes in one grouped statement. The scope is the
/// unfiltered catalog's and the sizes are its media-size subquery's, so every
/// total equals the managed bytes that library's own catalog reports.
async fn fetch_library_managed_bytes(
    datastore: &StoreDatastore,
    library_ids: &[String],
) -> AppResult<Vec<scryer_application::LibraryManagedBytes>> {
    let (sql, args) =
        library_managed_bytes_sql(title_catalog_dialect_for_datastore(datastore), library_ids);
    SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args)
        .await?
        .iter()
        .map(|row| {
            Ok(scryer_application::LibraryManagedBytes {
                library_id: row.text("library_id")?,
                managed_bytes: row.i64("managed_bytes")?.max(0),
            })
        })
        .collect()
}

/// The statement [`fetch_library_managed_bytes`] runs. Each title's files are
/// read through `idx_media_files_title_path_size`, which holds every column
/// the sum reads, so the wide file rows are not visited.
fn library_managed_bytes_sql(
    dialect: TitleCatalogSqlDialect,
    library_ids: &[String],
) -> (String, Vec<SqlArg>) {
    let (scope_sql, args) = build_title_catalog_where_sql(
        None,
        library_ids,
        None,
        &TitleCatalogFilter::default(),
        dialect,
    );
    let media_size_sql =
        title_catalog_media_size_subquery_scoped(dialect, TITLE_CATALOG_SCOPED_MEDIA_FILE_JOIN);
    let sql = format!(
        "WITH scoped_titles AS (SELECT id, library_id FROM titles WHERE {scope_sql}) \
         SELECT scoped_titles.library_id, \
                CAST(COALESCE(SUM(catalog_media_size.total_size_bytes), 0) AS BIGINT) AS managed_bytes \
           FROM ({media_size_sql}) catalog_media_size \
           JOIN scoped_titles ON scoped_titles.id = catalog_media_size.title_id \
          GROUP BY scoped_titles.library_id"
    );
    (sql, args)
}

/// Each library's managed bytes per root folder its titles record, in one
/// grouped statement over the scope and media-size subquery of
/// [`fetch_library_managed_bytes`], so a library's rows add up to its total.
async fn fetch_library_root_managed_bytes(
    datastore: &StoreDatastore,
    library_ids: &[String],
) -> AppResult<Vec<scryer_application::LibraryRootManagedBytes>> {
    let (sql, args) =
        library_root_managed_bytes_sql(title_catalog_dialect_for_datastore(datastore), library_ids);
    SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args)
        .await?
        .iter()
        .map(|row| {
            Ok(scryer_application::LibraryRootManagedBytes {
                library_id: row.text("library_id")?,
                root_folder_id: row
                    .opt_text("root_folder_id")?
                    .filter(|id| !id.trim().is_empty()),
                managed_bytes: row.i64("managed_bytes")?.max(0),
            })
        })
        .collect()
}

/// The statement [`fetch_library_root_managed_bytes`] runs: that of
/// [`library_managed_bytes_sql`], grouped by the title's root folder as well.
/// The root folder is read from the title rows the scope already visits.
fn library_root_managed_bytes_sql(
    dialect: TitleCatalogSqlDialect,
    library_ids: &[String],
) -> (String, Vec<SqlArg>) {
    let (scope_sql, args) = build_title_catalog_where_sql(
        None,
        library_ids,
        None,
        &TitleCatalogFilter::default(),
        dialect,
    );
    let media_size_sql =
        title_catalog_media_size_subquery_scoped(dialect, TITLE_CATALOG_SCOPED_MEDIA_FILE_JOIN);
    let sql = format!(
        "WITH scoped_titles AS (SELECT id, library_id, root_folder_id FROM titles WHERE {scope_sql}) \
         SELECT scoped_titles.library_id, scoped_titles.root_folder_id, \
                CAST(COALESCE(SUM(catalog_media_size.total_size_bytes), 0) AS BIGINT) AS managed_bytes \
           FROM ({media_size_sql}) catalog_media_size \
           JOIN scoped_titles ON scoped_titles.id = catalog_media_size.title_id \
          GROUP BY scoped_titles.library_id, scoped_titles.root_folder_id"
    );
    (sql, args)
}

async fn fetch_title_catalog_managed_bytes(
    datastore: &StoreDatastore,
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    filter: &TitleCatalogFilter,
) -> AppResult<i64> {
    if library_ids.is_empty() {
        return Ok(0);
    }

    let dialect = title_catalog_dialect_for_datastore(datastore);
    let (scope_sql, args) =
        build_title_catalog_where_sql(facet, library_ids, query, filter, dialect);
    let media_size_sql =
        title_catalog_media_size_subquery_scoped(dialect, TITLE_CATALOG_SCOPED_MEDIA_FILE_JOIN);
    let sql = format!(
        "WITH scoped_titles AS (SELECT id FROM titles WHERE {scope_sql}) \
         SELECT CAST(COALESCE(SUM(catalog_media_size.total_size_bytes), 0) AS BIGINT) AS managed_bytes \
           FROM ({media_size_sql}) catalog_media_size"
    );

    Ok(
        SqlRuntime::fetch_optional(datastore.read_exec(), &sql, &args)
            .await?
            .map(|row| row.i64("managed_bytes"))
            .transpose()?
            .unwrap_or(0)
            .max(0),
    )
}

/// The four file counts for one catalogue scope.
#[derive(Debug, Default)]
struct TitleCatalogFileCounts {
    missing: usize,
    partial: usize,
    complete: usize,
    needs_attention: usize,
}

/// Builds the single-scan query behind [`fetch_title_catalog_file_counts`].
fn build_title_catalog_file_counts_sql(
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    active_filter: &TitleCatalogFilter,
    dialect: TitleCatalogSqlDialect,
) -> (String, Vec<SqlArg>) {
    let mut scoped = active_filter.clone();
    scoped.presences.clear();
    scoped.needs_attention = None;
    let (where_sql, args) =
        build_title_catalog_where_sql(facet, library_ids, query, &scoped, dialect);

    // A dimension that a count is not swapping stays exactly as the operator left
    // it, including when they left it off.
    let active_presence = if active_filter.presences.is_empty() {
        "1 = 1".to_string()
    } else {
        format!(
            "({})",
            active_filter
                .presences
                .iter()
                .map(|presence| title_catalog_presence_predicate(*presence, dialect))
                .collect::<Vec<_>>()
                .join(" OR ")
        )
    };
    let active_attention = match active_filter.needs_attention {
        None => "1 = 1".to_string(),
        Some(true) => title_catalog_needs_attention_predicate(dialect),
        Some(false) => format!("NOT {}", title_catalog_needs_attention_predicate(dialect)),
    };
    let counted = |condition: &str, keep: &str| {
        format!("COALESCE(SUM(CASE WHEN ({condition}) AND ({keep}) THEN 1 ELSE 0 END), 0)")
    };

    let sql = format!(
        "SELECT {} AS missing, {} AS partial, {} AS complete, {} AS needs_attention \
           FROM titles{where_clause}",
        counted(
            &title_catalog_presence_predicate(TitleCatalogPresence::Missing, dialect),
            &active_attention
        ),
        counted(
            &title_catalog_presence_predicate(TitleCatalogPresence::Partial, dialect),
            &active_attention
        ),
        counted(
            &title_catalog_presence_predicate(TitleCatalogPresence::Complete, dialect),
            &active_attention
        ),
        counted(
            title_catalog_needs_attention_predicate(dialect).as_str(),
            &active_presence
        ),
        where_clause = if where_sql.is_empty() {
            String::new()
        } else {
            format!(" WHERE {where_sql}")
        },
    );
    (sql, args)
}

/// The four file counts in one scan.
///
/// Each is the page predicate with one dimension swapped, which is the convention
/// the monitored and status counts already follow: every count answers "how many
/// would I see if this were the one I picked", with the operator's other filters
/// still applied. They differ only in the condition each one counts, so four separate
/// COUNT queries would read the same rows four times over.
///
/// The swapped dimensions move out of the WHERE clause and into the conditions
/// being counted, which is what makes one scan enough. Every expression names the
/// joined episode progress, so this query always carries that join even when the
/// operator has no presence filter active.
async fn fetch_title_catalog_file_counts(
    datastore: &StoreDatastore,
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    active_filter: &TitleCatalogFilter,
) -> AppResult<TitleCatalogFileCounts> {
    let (sql, args) = build_title_catalog_file_counts_sql(
        facet,
        library_ids,
        query,
        active_filter,
        title_catalog_dialect_for_datastore(datastore),
    );

    let row = SqlRuntime::fetch_optional(datastore.read_exec(), &sql, &args).await?;
    let count = |column: &str| -> AppResult<usize> {
        Ok(row
            .as_ref()
            .map(|row| row.i64(column))
            .transpose()?
            .unwrap_or(0)
            .max(0) as usize)
    };
    Ok(TitleCatalogFileCounts {
        missing: count("missing")?,
        partial: count("partial")?,
        complete: count("complete")?,
        needs_attention: count("needs_attention")?,
    })
}

/// Builds the single scan behind the monitored and status counts and the page total.
///
/// The WHERE clause is the page predicate with the monitored and status dimensions
/// dropped; each count puts back the dimensions it does not swap as its CASE
/// condition. `total` puts both back, so it equals the page's own COUNT(*).
fn build_title_catalog_dimension_counts_sql(
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    active_filter: &TitleCatalogFilter,
    dialect: TitleCatalogSqlDialect,
) -> (String, Vec<SqlArg>) {
    let scoped = TitleCatalogFilter {
        monitored: None,
        content_statuses: Vec::new(),
        ..active_filter.clone()
    };
    let (where_sql, where_args) =
        build_title_catalog_where_sql(facet, library_ids, query, &scoped, dialect);

    // The SELECT list precedes the WHERE clause, so its binds come first, in the
    // order the placeholders appear.
    let mut args = Vec::new();
    let active_statuses = active_filter.content_statuses.as_slice();
    let mut counted = |monitored: Option<bool>, statuses: &[TitleCatalogContentStatus]| {
        let monitored_condition = match monitored {
            Some(value) => {
                args.push(SqlArg::Bool(value));
                "monitored = {}".to_string()
            }
            None => "1 = 1".to_string(),
        };
        let values = title_catalog_content_status_values(statuses);
        let status_condition = if values.is_empty() {
            "1 = 1".to_string()
        } else {
            let placeholders = std::iter::repeat_n("{}", values.len())
                .collect::<Vec<_>>()
                .join(", ");
            args.extend(values.into_iter().map(SqlArg::Text));
            format!("LOWER(TRIM(COALESCE(content_status, ''))) IN ({placeholders})")
        };
        format!(
            "COALESCE(SUM(CASE WHEN ({monitored_condition}) AND ({status_condition}) \
             THEN 1 ELSE 0 END), 0)"
        )
    };

    let monitored = counted(Some(true), active_statuses);
    let unmonitored = counted(Some(false), active_statuses);
    let continuing = counted(
        active_filter.monitored,
        &[TitleCatalogContentStatus::Continuing],
    );
    let ended = counted(active_filter.monitored, &[TitleCatalogContentStatus::Ended]);
    let total = counted(active_filter.monitored, active_statuses);
    args.extend(where_args);

    let sql = format!(
        "SELECT COUNT(*) AS all_count, {monitored} AS monitored, {unmonitored} AS unmonitored, \
                {continuing} AS continuing, {ended} AS ended, {total} AS total \
           FROM titles{where_clause}",
        where_clause = if where_sql.is_empty() {
            String::new()
        } else {
            format!(" WHERE {where_sql}")
        },
    );
    (sql, args)
}

/// The monitored and status counts and the page total, from one statement.
async fn fetch_title_catalog_dimension_counts(
    datastore: &StoreDatastore,
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    active_filter: &TitleCatalogFilter,
) -> AppResult<(TitleCatalogFilterCounts, usize)> {
    let (sql, args) = build_title_catalog_dimension_counts_sql(
        facet,
        library_ids,
        query,
        active_filter,
        title_catalog_dialect_for_datastore(datastore),
    );
    let row = SqlRuntime::fetch_optional(datastore.read_exec(), &sql, &args).await?;
    let count = |column: &str| -> AppResult<usize> {
        Ok(row
            .as_ref()
            .map(|row| row.i64(column))
            .transpose()?
            .unwrap_or(0)
            .max(0) as usize)
    };
    Ok((
        TitleCatalogFilterCounts {
            all: count("all_count")?,
            monitored: count("monitored")?,
            unmonitored: count("unmonitored")?,
            continuing: count("continuing")?,
            ended: count("ended")?,
            ..TitleCatalogFilterCounts::default()
        },
        count("total")?,
    ))
}

/// Returns the filter counts and the page total. The four file-state counts run
/// only when `include_file_states` is set.
async fn fetch_title_catalog_filter_counts(
    datastore: &StoreDatastore,
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    active_filter: &TitleCatalogFilter,
    include_file_states: bool,
) -> AppResult<(TitleCatalogFilterCounts, usize)> {
    let (mut counts, total) = fetch_title_catalog_dimension_counts(
        datastore,
        facet.clone(),
        library_ids,
        query,
        active_filter,
    )
    .await?;
    if include_file_states {
        let file_counts =
            fetch_title_catalog_file_counts(datastore, facet, library_ids, query, active_filter)
                .await?;
        counts.missing = file_counts.missing;
        counts.partial = file_counts.partial;
        counts.complete = file_counts.complete;
        counts.needs_attention = file_counts.needs_attention;
    }
    Ok((counts, total))
}

async fn fetch_title_catalog_filter_options(
    datastore: &StoreDatastore,
    facet: Option<MediaFacet>,
    library_ids: &[String],
    root_folder_ids: &[String],
) -> AppResult<TitleCatalogFilterOptions> {
    if library_ids.is_empty() {
        return Ok(TitleCatalogFilterOptions::default());
    }
    let (scope_sql, scope_args) =
        build_title_catalog_options_scope_sql(facet, library_ids, root_folder_ids);
    let tags_sql = format!(
        "SELECT catalog_tag.tag_key AS tag_key,
                LOWER(TRIM(catalog_tag.category)) AS category,
                MIN(catalog_tag.name) AS name
           FROM titles
           JOIN title_metadata_tags catalog_tag
             ON catalog_tag.title_id = titles.id
          WHERE {scope_sql}
            AND LOWER(TRIM(catalog_tag.category)) IN ('genre', 'theme')
          GROUP BY catalog_tag.tag_key, LOWER(TRIM(catalog_tag.category))
          ORDER BY category, LOWER(MIN(catalog_tag.name)), catalog_tag.tag_key"
    );
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), &tags_sql, &scope_args).await?;
    let mut genres = Vec::new();
    let mut tags = Vec::new();
    for row in rows {
        let option = TitleCatalogTagFilterOption {
            key: row.text("tag_key")?,
            name: row.text("name")?,
        };
        match row.text("category")?.as_str() {
            "genre" => genres.push(option),
            "theme" => tags.push(option),
            _ => {}
        }
    }

    let years_sql = format!(
        "SELECT MIN(titles.year) AS minimum_year,
                MAX(titles.year) AS maximum_year
           FROM titles
          WHERE {scope_sql}"
    );
    let years = SqlRuntime::fetch_optional(datastore.read_exec(), &years_sql, &scope_args).await?;

    Ok(TitleCatalogFilterOptions {
        genres,
        tags,
        minimum_year: years
            .as_ref()
            .map(|row| row.opt_i32("minimum_year"))
            .transpose()?
            .flatten(),
        maximum_year: years
            .as_ref()
            .map(|row| row.opt_i32("maximum_year"))
            .transpose()?
            .flatten(),
    })
}

fn build_title_catalog_options_scope_sql(
    facet: Option<MediaFacet>,
    library_ids: &[String],
    root_folder_ids: &[String],
) -> (String, Vec<SqlArg>) {
    let mut clauses = Vec::new();
    let mut args = Vec::new();
    let library_placeholders = std::iter::repeat_n("{}", library_ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    clauses.push(format!("titles.library_id IN ({library_placeholders})"));
    args.extend(library_ids.iter().cloned().map(SqlArg::Text));

    if let Some(facet) = facet {
        clauses.push("titles.facet = {}".to_string());
        args.push(SqlArg::Text(facet.as_str().to_string()));
    } else {
        clauses.push(CATALOG_READABLE_FACET_SQL.to_string());
    }
    if !root_folder_ids.is_empty() {
        let root_placeholders = std::iter::repeat_n("{}", root_folder_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        clauses.push(format!("titles.root_folder_id IN ({root_placeholders})"));
        args.extend(root_folder_ids.iter().cloned().map(SqlArg::Text));
    }

    (clauses.join(" AND "), args)
}

#[expect(
    clippy::too_many_arguments,
    reason = "title catalog SQL assembly mirrors the catalog query filter, sort, pagination, and dialect inputs"
)]
fn build_title_catalog_page_sql(
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    filter: &TitleCatalogFilter,
    sort: TitleCatalogSort,
    limit: usize,
    offset: usize,
    dialect: TitleCatalogSqlDialect,
    projection: TitleListProjection,
) -> (String, Vec<SqlArg>) {
    // A sorted page reads its label and search lists afterwards, for the
    // titles it shows ([`attach_title_child_lists`]): as columns, SQLite would
    // read them for every title it ranks ahead of the page's end.
    let columns = TITLE_COLUMNS
        .split(',')
        .map(str::trim)
        .filter(|column| title_column_selected(column, projection))
        .filter(|column| !is_title_child_list(title_column_name(column)))
        .collect::<Vec<_>>()
        .join(", ");
    let (where_sql, mut args) =
        build_title_catalog_where_sql(facet, library_ids, query, filter, dialect);
    let mut sql = String::new();
    if title_catalog_sort_join_is_scoped(sort.key) {
        // The sort's aggregate reads only the titles this page can show. The scope
        // is evaluated once, in the CTE, and the page reads it back, so the binds
        // stay in the order the WHERE clause pushed them.
        let scope_sql = if where_sql.is_empty() {
            "1 = 1"
        } else {
            where_sql.as_str()
        };
        sql.push_str(&format!(
            "WITH scoped_titles AS (SELECT id FROM titles WHERE {scope_sql}) \
             SELECT {columns} FROM titles"
        ));
        sql.push_str(&build_title_catalog_sort_join_sql(
            &sort, dialect, &mut args,
        ));
        sql.push_str(" WHERE titles.id IN (SELECT id FROM scoped_titles)");
    } else {
        sql.push_str(&format!("SELECT {columns} FROM titles"));
        // The join comes ahead of the WHERE clause, so its binds do too.
        let mut join_args = Vec::new();
        sql.push_str(&build_title_catalog_sort_join_sql(
            &sort,
            dialect,
            &mut join_args,
        ));
        join_args.append(&mut args);
        args = join_args;
        if !where_sql.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&where_sql);
        }
    }
    let exact_name_first = query
        .filter(|_| sort.exact_name_first)
        .and_then(|search| search.exact_name_first_order("titles.id"))
        .map(|(term, ids)| {
            // Ahead of the order's own binds, as the term is of its terms.
            args.push(SqlArg::Text(ids));
            format!("ORDER BY {term}, ")
        });
    let order_sql = build_title_catalog_order_sql(&sort, dialect, &mut args);
    sql.push(' ');
    match exact_name_first {
        Some(leading) => sql.push_str(&order_sql.replacen("ORDER BY ", &leading, 1)),
        None => sql.push_str(&order_sql),
    }
    sql.push_str(" LIMIT {} OFFSET {}");
    args.push(SqlArg::I64(limit as i64));
    args.push(SqlArg::I64(offset as i64));
    (sql, args)
}

/// The file test that tells a title with nothing on disk from one with
/// something.
///
/// "On disk" is the same notion the size column already counts: a file of any
/// role that is not parked in the recycle bin or staged as an upgrade
/// replacement. A movie whose only file is an alternate cut, which a scan
/// records as Additional, therefore holds a file here; whether acquisition
/// still wants its Primary is the Wanted page's question. A file whose scan
/// failed or that needs review also counts as present, and shows up under
/// [`title_catalog_needs_attention_predicate`] instead.
fn title_catalog_live_file_exists(dialect: TitleCatalogSqlDialect, alias: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM media_files {alias} \
          WHERE {alias}.title_id = titles.id \
            AND {})",
        title_catalog_live_media_file_predicate(dialect, alias)
    )
}

/// A monitored episode that has aired and holds no live primary file: exactly the
/// work [`TitleCatalogPresence`] disagrees about.
///
/// This is a correlated lookup rather than a join against a per-title count of the
/// whole library. The episode-progress aggregate the Episodes sort already pays for
/// was the obvious reuse, but pairing it with the page means every catalogue load
/// that shows counts joins a grouped scan of every episode in the library, whether
/// or not a presence filter is selected. Two index probes per monitored episode of
/// the titles in scope answer the same question, and `episodes.title_id` and
/// `file_episode_map.episode_id` are both indexed.
///
/// The episodes counted are the ones the progress counts use: specials, placeholders
/// and episodes without a date are left out. On top of that they have to have aired,
/// so an announced season is not work yet, and they are compared against the same
/// live-file rule presence uses, so a failed scan in the recycle bin stays absent.
fn title_catalog_outstanding_episode_exists(dialect: TitleCatalogSqlDialect) -> String {
    format!(
        "EXISTS (SELECT 1 FROM episodes catalog_episode \
           JOIN collections catalog_episode_collection \
             ON catalog_episode_collection.id = catalog_episode.collection_id \
          WHERE catalog_episode.title_id = titles.id \
            AND catalog_episode_collection.collection_type <> 'specials' \
            AND catalog_episode_collection.collection_index <> '0' \
            AND trim(COALESCE(catalog_episode.title, '')) <> '' \
            AND upper(trim(catalog_episode.title)) NOT IN ('TBA', 'TBD') \
            AND {} \
            AND {} \
            AND NOT EXISTS (SELECT 1 FROM file_episode_map catalog_episode_file \
                   JOIN media_files catalog_episode_media \
                     ON catalog_episode_media.id = catalog_episode_file.file_id \
                  WHERE catalog_episode_file.episode_id = catalog_episode.id \
                    AND catalog_episode_media.role = 'primary' \
                    AND {}))",
        title_catalog_aired_episode_predicate(dialect, "catalog_episode"),
        title_catalog_bool_column_is_true(dialect, "catalog_episode.monitored"),
        title_catalog_live_media_file_predicate(dialect, "catalog_episode_media")
    )
}

/// One file-presence state as SQL. The three partition the catalogue, so nothing
/// falls between them: a title holds no file, or it holds one and is short of a
/// monitored episode that has aired, or it holds one and is not short of anything.
fn title_catalog_presence_predicate(
    presence: TitleCatalogPresence,
    dialect: TitleCatalogSqlDialect,
) -> String {
    let file_exists = title_catalog_live_file_exists(dialect, "catalog_presence_file");
    match presence {
        TitleCatalogPresence::Missing => format!("NOT {file_exists}"),
        TitleCatalogPresence::Partial => format!(
            "({file_exists} AND {})",
            title_catalog_outstanding_episode_exists(dialect)
        ),
        TitleCatalogPresence::Complete => format!(
            "({file_exists} AND NOT {})",
            title_catalog_outstanding_episode_exists(dialect)
        ),
    }
}

/// The two states a file can be stuck in and need a person.
///
/// The file has to be one presence counts, or a failed scan parked in the recycle bin
/// or replaced by a staged upgrade would keep the title flagged while the catalogue
/// says it holds nothing.
///
/// `imported` is left out on purpose: a file waiting to be analysed is work the
/// system does on its own, and counting it would light this filter up across a fresh
/// library.
fn title_catalog_needs_attention_predicate(dialect: TitleCatalogSqlDialect) -> String {
    format!(
        "EXISTS (SELECT 1 FROM media_files catalog_attention \
          WHERE catalog_attention.title_id = titles.id \
            AND catalog_attention.role = 'primary' \
            AND catalog_attention.scan_status IN ('scan_failed', 'review_required') \
            AND {})",
        title_catalog_live_media_file_predicate(dialect, "catalog_attention")
    )
}

/// An episode that has already aired by today, by the rule every episode count
/// uses: a full air date on or before the day. An announced season is not missing
/// work yet, and neither is an episode dated only by its year or month.
fn title_catalog_aired_episode_predicate(dialect: TitleCatalogSqlDialect, alias: &str) -> String {
    match dialect {
        TitleCatalogSqlDialect::Sqlite => episode_aired_by_sql(alias, "CURRENT_DATE"),
        TitleCatalogSqlDialect::Postgres => {
            episode_aired_by_sql(alias, "CAST(CURRENT_DATE AS TEXT)")
        }
    }
}

fn build_title_catalog_where_sql(
    facet: Option<MediaFacet>,
    library_ids: &[String],
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    filter: &TitleCatalogFilter,
    dialect: TitleCatalogSqlDialect,
) -> (String, Vec<SqlArg>) {
    build_title_catalog_where_sql_scoped(Some(library_ids), facet, query, filter, dialect)
}

/// The catalog predicate on `titles` for a caller that has already scoped
/// the title to its libraries, such as a join from another table.
pub(crate) fn build_title_catalog_condition_sql(
    filter: &TitleCatalogFilter,
    dialect: TitleCatalogSqlDialect,
) -> (String, Vec<SqlArg>) {
    build_title_catalog_where_sql_scoped(None, None, None, filter, dialect)
}

fn build_title_catalog_where_sql_scoped(
    library_ids: Option<&[String]>,
    facet: Option<MediaFacet>,
    query: Option<&crate::queries::title_search::ResolvedTitleSearch>,
    filter: &TitleCatalogFilter,
    dialect: TitleCatalogSqlDialect,
) -> (String, Vec<SqlArg>) {
    let mut clauses = Vec::<String>::new();
    let mut args = Vec::new();

    match library_ids {
        None => {}
        Some([]) => clauses.push("1 = 0".to_string()),
        Some(library_ids) => {
            let placeholders = std::iter::repeat_n("{}", library_ids.len())
                .collect::<Vec<_>>()
                .join(", ");
            clauses.push(format!("library_id IN ({placeholders})"));
            args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        }
    }

    if let Some(facet) = facet {
        clauses.push("facet = {}".to_string());
        args.push(SqlArg::Text(facet.as_str().to_string()));
    } else {
        clauses.push(CATALOG_READABLE_FACET_SQL.to_string());
    }

    if let Some(query) = query {
        let (predicate, search_args) = query.predicate("titles.id");
        clauses.push(predicate);
        args.extend(search_args.into_iter().map(SqlArg::Text));
    }

    if !filter.root_folder_ids.is_empty() {
        let placeholders = std::iter::repeat_n("{}", filter.root_folder_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        clauses.push(format!("titles.root_folder_id IN ({placeholders})"));
        args.extend(filter.root_folder_ids.iter().cloned().map(SqlArg::Text));
    }

    if !filter.title_ids.is_empty() {
        let placeholders = std::iter::repeat_n("{}", filter.title_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        clauses.push(format!("titles.id IN ({placeholders})"));
        args.extend(filter.title_ids.iter().cloned().map(SqlArg::Text));
    }

    if let Some(minimum_year) = filter.minimum_year {
        clauses.push("titles.year >= {}".to_string());
        args.push(SqlArg::I32(minimum_year));
    }
    if let Some(maximum_year) = filter.maximum_year {
        clauses.push("titles.year <= {}".to_string());
        args.push(SqlArg::I32(maximum_year));
    }

    if let Some(clause) =
        title_catalog_tag_filter_clause("genre", &filter.genre_tag_keys, &mut args)
    {
        clauses.push(clause);
    }
    if let Some(clause) =
        title_catalog_tag_filter_clause("theme", &filter.theme_tag_keys, &mut args)
    {
        clauses.push(clause);
    }

    if let Some(clause) = title_catalog_user_tag_filter_clause(&filter.user_tags, &mut args) {
        clauses.push(clause);
    }

    if let Some(minimum_rating) = filter.minimum_rating {
        clauses.push(
            "EXISTS (
                SELECT 1
                  FROM title_metadata_rating_summaries catalog_rating
                 WHERE catalog_rating.title_id = titles.id
                   AND catalog_rating.rating >= {}
            )"
            .to_string(),
        );
        args.push(SqlArg::F64(minimum_rating));
    }

    if let Some(monitored) = filter.monitored {
        clauses.push("monitored = {}".to_string());
        args.push(SqlArg::Bool(monitored));
    }

    // Presence and attention are facts about rows in `media_files`, so they are
    // predicates here rather than a set the application layer derives. Nothing about
    // either depends on acquisition policy, a facet registry, or a setting, which is
    // what lets the page query, the total count, and the per-facet counts stay one
    // predicate over one table.
    //
    // Any-of, because the states are toggles an operator combines: asking for the
    // titles that are missing *or* half-downloaded is one question, not two.
    if !filter.presences.is_empty() {
        let any_of = filter
            .presences
            .iter()
            .map(|presence| title_catalog_presence_predicate(*presence, dialect))
            .collect::<Vec<_>>()
            .join(" OR ");
        clauses.push(format!("({any_of})"));
    }

    if let Some(needs_attention) = filter.needs_attention {
        let attention = title_catalog_needs_attention_predicate(dialect);
        clauses.push(if needs_attention {
            attention
        } else {
            format!("NOT {attention}")
        });
    }

    let statuses = title_catalog_content_status_values(&filter.content_statuses);
    if !statuses.is_empty() {
        let placeholders = std::iter::repeat_n("{}", statuses.len())
            .collect::<Vec<_>>()
            .join(", ");
        clauses.push(format!(
            "LOWER(TRIM(COALESCE(content_status, ''))) IN ({placeholders})"
        ));
        args.extend(statuses.into_iter().map(SqlArg::Text));
    }

    if let Some(window) = filter.release_date_window.as_ref()
        && let Some(clause) = title_catalog_release_date_window_clause(window, &mut args)
    {
        clauses.push(clause);
    }

    catalog_conditions::push_condition_clauses(
        &filter.conditions,
        dialect,
        &mut clauses,
        &mut args,
    );

    if clauses.is_empty() {
        clauses.push("1 = 1".to_string());
    }
    (clauses.join(" AND "), args)
}

/// Titles holding a stored release date that may fall inside `window`. See
/// [`scryer_application::TitleReleaseDateWindow`] for what "may" admits.
///
/// Reads `title_release_days`, which triggers on `titles` derive from the two
/// date columns and the movie release date lists: one row per distinct day,
/// and `release_day = ''` for a title holding a value the store cannot judge,
/// which every window keeps. Both arms are range reads of the
/// `(release_day, title_id)` index.
fn title_catalog_release_date_window_clause(
    window: &scryer_application::TitleReleaseDateWindow,
    args: &mut Vec<SqlArg>,
) -> Option<String> {
    if window.earliest.is_none() && window.latest.is_none() {
        return None;
    }
    let mut bounds = Vec::new();
    if let Some(earliest) = window.earliest.as_ref() {
        bounds.push("release_day >= {}");
        args.push(SqlArg::Text(earliest.clone()));
    }
    if let Some(latest) = window.latest.as_ref() {
        bounds.push("release_day <= {}");
        args.push(SqlArg::Text(latest.clone()));
    }
    let bounds = bounds.join(" AND ");
    Some(format!(
        "titles.id IN (
            SELECT title_id FROM title_release_days WHERE {bounds}
            UNION ALL
            SELECT title_id FROM title_release_days WHERE release_day = ''
        )"
    ))
}

fn title_catalog_tag_filter_clause(
    category: &str,
    tag_keys: &[String],
    args: &mut Vec<SqlArg>,
) -> Option<String> {
    if tag_keys.is_empty() {
        return None;
    }
    let placeholders = std::iter::repeat_n("{}", tag_keys.len())
        .collect::<Vec<_>>()
        .join(", ");
    args.push(SqlArg::Text(category.to_string()));
    args.extend(tag_keys.iter().cloned().map(SqlArg::Text));
    Some(format!(
        "EXISTS (
            SELECT 1
              FROM title_metadata_tags catalog_tag
             WHERE catalog_tag.title_id = titles.id
               AND LOWER(TRIM(catalog_tag.category)) = {{}}
               AND catalog_tag.tag_key IN ({placeholders})
        )"
    ))
}

/// Any-of over the title's labels, joined to the registry by id.
fn title_catalog_user_tag_filter_clause(
    labels: &[String],
    args: &mut Vec<SqlArg>,
) -> Option<String> {
    if labels.is_empty() {
        return None;
    }
    let placeholders = std::iter::repeat_n("{}", labels.len())
        .collect::<Vec<_>>()
        .join(", ");
    args.extend(labels.iter().cloned().map(SqlArg::Text));
    Some(format!(
        "EXISTS (
            SELECT 1
              FROM title_tags AS catalog_user_tag
              JOIN title_tag_definitions AS catalog_user_tag_definition
                ON catalog_user_tag_definition.id = catalog_user_tag.tag_id
             WHERE catalog_user_tag.title_id = titles.id
               AND catalog_user_tag_definition.label IN ({placeholders})
        )"
    ))
}

fn title_catalog_content_status_values(statuses: &[TitleCatalogContentStatus]) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::new();
    for status in statuses {
        let values = match status {
            TitleCatalogContentStatus::Continuing => ["continuing", "returning"],
            TitleCatalogContentStatus::Ended => ["ended", "finished"],
        };
        for value in values {
            if !normalized
                .iter()
                .any(|candidate| candidate.as_str() == value)
            {
                normalized.push(value.to_string());
            }
        }
    }
    normalized
}

/// Sorts whose join aggregates or ranks per-title rows. Their join reads
/// `scoped_titles`, which [`build_title_catalog_page_sql`] defines from the page's
/// own scope, so the join covers only the titles the page can show instead of the
/// whole database. Each value is per title, so a title in scope gets the same
/// value either way.
fn title_catalog_sort_join_is_scoped(key: TitleCatalogSortKey) -> bool {
    matches!(
        key,
        TitleCatalogSortKey::Size
            | TitleCatalogSortKey::Episodes
            | TitleCatalogSortKey::Quality
            | TitleCatalogSortKey::MediaResolution
            | TitleCatalogSortKey::MediaHdr
            | TitleCatalogSortKey::MediaAudioCodec
    ) || title_catalog_rating_sources_for_sort_key(key).is_some()
}

const TITLE_CATALOG_SCOPED_EXTERNAL_RATING_JOIN: &str =
    "JOIN scoped_titles ON scoped_titles.id = ter.title_id";

const TITLE_CATALOG_SCOPED_MEDIA_FILE_JOIN: &str =
    "JOIN scoped_titles ON scoped_titles.id = mf.title_id";

/// The sort's join, pushing any binds it holds onto `args`.
fn build_title_catalog_sort_join_sql(
    sort: &TitleCatalogSort,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    if sort.key == TitleCatalogSortKey::Episodes {
        args.push(title_catalog_episodes_aired_through(sort));
    }
    match sort.key {
        TitleCatalogSortKey::Library => " LEFT JOIN (
                SELECT id AS sort_library_id, name AS sort_library_name
                  FROM libraries
            ) title_catalog_library ON title_catalog_library.sort_library_id = titles.library_id"
            .to_string(),
        TitleCatalogSortKey::Size => format!(
            " LEFT JOIN ({}) catalog_media_size ON catalog_media_size.title_id = titles.id",
            title_catalog_media_size_subquery_scoped(dialect, TITLE_CATALOG_SCOPED_MEDIA_FILE_JOIN)
        ),
        TitleCatalogSortKey::Episodes => format!(
            " LEFT JOIN ({}) catalog_episode_progress ON catalog_episode_progress.title_id = titles.id",
            title_catalog_episode_progress_subquery_scoped(
                dialect,
                "JOIN scoped_titles ON scoped_titles.id = e.title_id"
            )
        ),
        TitleCatalogSortKey::Root => " LEFT JOIN library_roots title_catalog_root
               ON title_catalog_root.id = titles.root_folder_id
              AND title_catalog_root.library_id = titles.library_id"
            .to_string(),
        TitleCatalogSortKey::Quality => format!(
            " LEFT JOIN ({}) catalog_media_quality ON catalog_media_quality.title_id = titles.id",
            title_catalog_media_quality_subquery_scoped(
                dialect,
                TITLE_CATALOG_SCOPED_MEDIA_FILE_JOIN
            )
        ),
        TitleCatalogSortKey::MediaResolution
        | TitleCatalogSortKey::MediaHdr
        | TitleCatalogSortKey::MediaAudioCodec => format!(
            " LEFT JOIN ({}) catalog_movie_media ON catalog_movie_media.title_id = titles.id",
            title_catalog_movie_media_subquery_scoped(
                dialect,
                TITLE_CATALOG_SCOPED_MEDIA_FILE_JOIN
            )
        ),
        // A title has at most one summary (unique on `title_id`), so this is a plain
        // join. The two columns are projected rather than the table joined bare
        // because the summary's own `created_at` would make the page's unqualified
        // `created_at` ambiguous; both planners flatten the projection.
        TitleCatalogSortKey::RatingScryer => " LEFT JOIN (
                SELECT title_id, rating FROM title_metadata_rating_summaries
            ) catalog_rating_scryer ON catalog_rating_scryer.title_id = titles.id"
            .to_string(),
        key @ (TitleCatalogSortKey::RatingImdb
        | TitleCatalogSortKey::RatingRottenTomatoes
        | TitleCatalogSortKey::RatingPopcornmeter
        | TitleCatalogSortKey::RatingMetacritic
        | TitleCatalogSortKey::RatingMetacriticUser
        | TitleCatalogSortKey::RatingLetterboxd
        | TitleCatalogSortKey::RatingTmdb
        | TitleCatalogSortKey::RatingTvdb
        | TitleCatalogSortKey::RatingTrakt
        | TitleCatalogSortKey::RatingMyanimelist
        | TitleCatalogSortKey::RatingAnilist
        | TitleCatalogSortKey::RatingAnidb
        | TitleCatalogSortKey::RatingMdblist) => {
            let sources = title_catalog_rating_sources_for_sort_key(key).unwrap_or(&[]);
            format!(
                " LEFT JOIN ({}) catalog_external_rating ON catalog_external_rating.title_id = titles.id",
                title_catalog_external_rating_subquery_scoped(
                    sources,
                    TITLE_CATALOG_SCOPED_EXTERNAL_RATING_JOIN
                )
            )
        }
        TitleCatalogSortKey::Title
        | TitleCatalogSortKey::Monitored
        | TitleCatalogSortKey::Profile
        | TitleCatalogSortKey::Status
        | TitleCatalogSortKey::Added
        | TitleCatalogSortKey::Year
        | TitleCatalogSortKey::Runtime
        | TitleCatalogSortKey::Popularity => String::new(),
    }
}

fn build_title_catalog_order_sql(
    sort: &TitleCatalogSort,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    let direction = match sort.direction {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
    };
    match sort.key {
        TitleCatalogSortKey::Title => format!(
            "ORDER BY {}",
            title_catalog_title_order_sql(dialect, direction)
        ),
        TitleCatalogSortKey::Library => format!(
            "ORDER BY LOWER(COALESCE(NULLIF(TRIM(title_catalog_library.sort_library_name), ''), titles.library_id)) {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::Monitored => format!(
            "ORDER BY monitored {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::Quality => {
            title_catalog_numeric_sort_order_sql("catalog_media_quality.quality_rank", direction, dialect)
        }
        TitleCatalogSortKey::Profile => {
            let names = sort.profile_names.as_ref();
            let missing = title_catalog_profile_name_expression(names, args);
            let name = title_catalog_profile_name_expression(names, args);
            format!(
                "ORDER BY CASE WHEN {missing} IS NULL THEN 1 ELSE 0 END ASC, \
                 LOWER({name}) {direction}, {}",
                title_catalog_ascending_tie_order_sql(dialect)
            )
        }
        // A title with no episodes has no progress and sorts as -1; one with
        // nothing expected yet is complete.
        TitleCatalogSortKey::Episodes => format!(
            "ORDER BY CASE
                 WHEN catalog_episode_progress.title_id IS NULL THEN -1.0
                 WHEN catalog_episode_progress.expected_episodes > 0
                 THEN (catalog_episode_progress.on_disk_episodes * 1.0) / catalog_episode_progress.expected_episodes
                 ELSE 1.0
             END {direction},
             COALESCE(catalog_episode_progress.expected_episodes, 0) {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::Status => {
            let missing_direction = nullable_text_missing_direction(sort.direction);
            let raw_expression = "LOWER(TRIM(COALESCE(content_status, '')))";
            let expression = format!(
                "CASE {raw_expression} \
                 WHEN 'returning' THEN 'continuing' \
                 WHEN 'finished' THEN 'ended' \
                 ELSE {raw_expression} END"
            );
            format!(
                "ORDER BY CASE WHEN {expression} = '' THEN 1 ELSE 0 END {missing_direction}, \
                 {expression} {direction}, {}",
                title_catalog_ascending_tie_order_sql(dialect)
            )
        }
        TitleCatalogSortKey::Size => format!(
            "ORDER BY COALESCE(catalog_media_size.total_size_bytes, -1) {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::Added => format!(
            "ORDER BY created_at {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        // Rows that tie on the two leading terms hold the same year, so the title
        // order's own year terms could never break a tie here and are left out:
        // the terms are then exactly the keys of `idx_titles_library_year_order_*`.
        TitleCatalogSortKey::Year => format!(
            "ORDER BY CASE WHEN year IS NULL THEN 1 ELSE 0 END ASC, year {direction}, {}",
            title_catalog_ascending_name_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::Runtime => format!(
            "ORDER BY CASE WHEN runtime_minutes IS NULL THEN 1 ELSE 0 END ASC, runtime_minutes {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::Root => format!(
            "ORDER BY CASE WHEN NULLIF(TRIM(COALESCE(title_catalog_root.path, '')), '') IS NULL THEN 1 ELSE 0 END ASC,
             LOWER(TRIM(COALESCE(title_catalog_root.path, ''))) {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::Popularity => format!(
            "ORDER BY CASE WHEN popularity IS NULL THEN 1 ELSE 0 END ASC, popularity {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::MediaResolution => format!(
            "ORDER BY CASE WHEN catalog_movie_media.resolution_rank IS NULL THEN 1 ELSE 0 END ASC,
             catalog_movie_media.resolution_rank {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::MediaHdr => format!(
            "ORDER BY CASE WHEN catalog_movie_media.hdr_rank IS NULL THEN 1 ELSE 0 END ASC,
             catalog_movie_media.hdr_rank {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::MediaAudioCodec => format!(
            "ORDER BY CASE WHEN NULLIF(TRIM(COALESCE(catalog_movie_media.audio_codec, '')), '') IS NULL THEN 1 ELSE 0 END ASC,
             LOWER(TRIM(COALESCE(catalog_movie_media.audio_codec, ''))) {direction}, {}",
            title_catalog_ascending_tie_order_sql(dialect)
        ),
        TitleCatalogSortKey::RatingScryer => title_catalog_numeric_sort_order_sql(
            "catalog_rating_scryer.rating",
            direction,
            dialect,
        ),
        TitleCatalogSortKey::RatingImdb
        | TitleCatalogSortKey::RatingRottenTomatoes
        | TitleCatalogSortKey::RatingPopcornmeter
        | TitleCatalogSortKey::RatingMetacritic
        | TitleCatalogSortKey::RatingMetacriticUser
        | TitleCatalogSortKey::RatingLetterboxd
        | TitleCatalogSortKey::RatingTmdb
        | TitleCatalogSortKey::RatingTvdb
        | TitleCatalogSortKey::RatingTrakt
        | TitleCatalogSortKey::RatingMyanimelist
        | TitleCatalogSortKey::RatingAnilist
        | TitleCatalogSortKey::RatingAnidb
        | TitleCatalogSortKey::RatingMdblist => {
            title_catalog_numeric_sort_order_sql("catalog_external_rating.normalized", direction, dialect)
        }
    }
}

fn title_catalog_numeric_sort_order_sql(
    expression: &str,
    direction: &str,
    dialect: TitleCatalogSqlDialect,
) -> String {
    format!(
        "ORDER BY CASE WHEN {expression} IS NULL THEN 1 ELSE 0 END ASC, {expression} {direction}, {}",
        title_catalog_ascending_tie_order_sql(dialect)
    )
}

fn sql_string_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn title_catalog_title_order_sql(dialect: TitleCatalogSqlDialect, direction: &str) -> String {
    let collation = match dialect {
        TitleCatalogSqlDialect::Sqlite => "BINARY",
        TitleCatalogSqlDialect::Postgres => "\"C\"",
    };
    format!(
        "catalog_sort_key COLLATE {collation} {direction}, \
         catalog_name_tie_key COLLATE {collation} {direction}, \
         CASE WHEN year IS NULL THEN 1 ELSE 0 END ASC, year {direction}, \
         titles.id COLLATE {collation} {direction}"
    )
}

fn title_catalog_ascending_tie_order_sql(dialect: TitleCatalogSqlDialect) -> String {
    title_catalog_title_order_sql(dialect, "ASC")
}

/// [`title_catalog_ascending_tie_order_sql`] without its year terms, for an
/// order whose leading terms already fix the year.
fn title_catalog_ascending_name_tie_order_sql(dialect: TitleCatalogSqlDialect) -> String {
    let collation = match dialect {
        TitleCatalogSqlDialect::Sqlite => "BINARY",
        TitleCatalogSqlDialect::Postgres => "\"C\"",
    };
    format!(
        "catalog_sort_key COLLATE {collation} ASC, \
         catalog_name_tie_key COLLATE {collation} ASC, \
         titles.id COLLATE {collation} ASC"
    )
}

fn nullable_text_missing_direction(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
    }
}

pub(crate) fn title_catalog_dialect_for_datastore(
    datastore: &StoreDatastore,
) -> TitleCatalogSqlDialect {
    match datastore {
        StoreDatastore::Sqlite { .. } => TitleCatalogSqlDialect::Sqlite,
        StoreDatastore::Postgres { .. } => TitleCatalogSqlDialect::Postgres,
    }
}

fn title_catalog_live_media_file_predicate(dialect: TitleCatalogSqlDialect, alias: &str) -> String {
    match dialect {
        TitleCatalogSqlDialect::Sqlite => {
            format!(
                "(instr({alias}.file_path, '{RECYCLE_BIN_PATH_SEGMENT}') = 0
                  AND instr({alias}.file_path, '/{UPGRADE_REPLACEMENT_PREFIX}') = 0
                  AND instr({alias}.file_path, '/{LEGACY_UPGRADE_REPLACEMENT_PREFIX}') = 0)"
            )
        }
        TitleCatalogSqlDialect::Postgres => {
            format!(
                "(POSITION('{RECYCLE_BIN_PATH_SEGMENT}' IN {alias}.file_path) = 0
                  AND POSITION('/{UPGRADE_REPLACEMENT_PREFIX}' IN {alias}.file_path) = 0
                  AND POSITION('/{LEGACY_UPGRADE_REPLACEMENT_PREFIX}' IN {alias}.file_path) = 0)"
            )
        }
    }
}

fn title_catalog_total_size_sum_expression(
    dialect: TitleCatalogSqlDialect,
    expression: &str,
) -> String {
    match dialect {
        TitleCatalogSqlDialect::Sqlite => format!("COALESCE(SUM({expression}), 0)"),
        TitleCatalogSqlDialect::Postgres => format!("COALESCE(SUM({expression}), 0)::BIGINT"),
    }
}

fn title_catalog_bool_column_is_true(dialect: TitleCatalogSqlDialect, column: &str) -> String {
    match dialect {
        TitleCatalogSqlDialect::Sqlite => format!("{column} = 1"),
        TitleCatalogSqlDialect::Postgres => column.to_string(),
    }
}

/// A title's own quality profile, as `idx_titles_quality_profile_id` is built;
/// NULL when it follows its library. Stored values carry no outer whitespace.
const TITLE_CATALOG_QUALITY_PROFILE_SQL: &str = "LOWER(titles.quality_profile_id)";

/// The title's effective quality-profile name, resolved through the same
/// scopes as `TitleCatalogProfileNames::name_for`. NULL when nothing resolves.
///
/// Pushes its bind values onto `args`, so build one per use in the SQL.
fn title_catalog_profile_name_expression(
    profile_names: Option<&TitleCatalogProfileNames>,
    args: &mut Vec<SqlArg>,
) -> String {
    let Some(profile_names) = profile_names else {
        return "CAST(NULL AS TEXT)".to_string();
    };
    let mut scopes = Vec::new();
    let mut push_case = |subject: String, names: &std::collections::BTreeMap<String, String>| {
        if names.is_empty() {
            return;
        }
        let arms = names
            .iter()
            .map(|(key, name)| {
                args.push(SqlArg::Text(key.clone()));
                args.push(SqlArg::Text(name.clone()));
                "WHEN CAST({} AS TEXT) THEN CAST({} AS TEXT)"
            })
            .collect::<Vec<_>>()
            .join(" ");
        scopes.push(format!("CASE {subject} {arms} END"));
    };
    push_case(
        TITLE_CATALOG_QUALITY_PROFILE_SQL.to_string(),
        &profile_names.by_profile_id,
    );
    push_case(
        "titles.library_id".to_string(),
        &profile_names.by_library_id,
    );
    push_case("titles.facet".to_string(), &profile_names.by_facet);
    if let Some(global) = &profile_names.global {
        args.push(SqlArg::Text(global.clone()));
        scopes.push("CAST({} AS TEXT)".to_string());
    }
    match scopes.len() {
        0 => "CAST(NULL AS TEXT)".to_string(),
        1 => scopes.remove(0),
        _ => format!("COALESCE({})", scopes.join(", ")),
    }
}

fn title_catalog_rating_sources_for_sort_key(
    key: TitleCatalogSortKey,
) -> Option<&'static [&'static str]> {
    match key {
        TitleCatalogSortKey::RatingImdb => Some(&["imdb"]),
        TitleCatalogSortKey::RatingRottenTomatoes => Some(&["rottentomatoes", "tomatoes"]),
        TitleCatalogSortKey::RatingPopcornmeter => Some(&["popcornmeter", "popcorn", "audience"]),
        TitleCatalogSortKey::RatingMetacritic => Some(&["metacritic"]),
        TitleCatalogSortKey::RatingMetacriticUser => Some(&["metacriticuser", "mcuser"]),
        TitleCatalogSortKey::RatingLetterboxd => Some(&["letterboxd"]),
        TitleCatalogSortKey::RatingTmdb => Some(&["tmdb"]),
        TitleCatalogSortKey::RatingTvdb => Some(&["tvdb", "thetvdb"]),
        TitleCatalogSortKey::RatingTrakt => Some(&["trakt"]),
        TitleCatalogSortKey::RatingMyanimelist => Some(&["mal", "myanimelist", "myanimelistnet"]),
        TitleCatalogSortKey::RatingAnilist => Some(&["anilist"]),
        TitleCatalogSortKey::RatingAnidb => Some(&["anidb"]),
        TitleCatalogSortKey::RatingMdblist => Some(&["mdblist"]),
        _ => None,
    }
}

fn title_catalog_normalized_rating_source_expression(alias: &str) -> String {
    format!("LOWER(REPLACE(REPLACE(REPLACE(TRIM({alias}.source), ' ', ''), '_', ''), '-', ''))")
}

/// A title's best rating from the given sources, on the 0-10 scale.
///
/// The source test is the expression `idx_title_metadata_external_ratings_title_source_key`
/// is built on, so it must stay spelled exactly as that index spells it.
/// `scope_join` narrows the ratings read to whole titles; the value is per title,
/// so a title it keeps gets the same one it would unscoped.
fn title_catalog_external_rating_subquery_scoped(sources: &[&str], scope_join: &str) -> String {
    let source_list = sources
        .iter()
        .map(|source| sql_string_literal(source))
        .collect::<Vec<_>>()
        .join(", ");
    let source_expression = title_catalog_normalized_rating_source_expression("ter");
    format!(
        "SELECT ter.title_id,
                MAX(CASE
                    WHEN ter.normalized <= 1.0 THEN ter.normalized * 10.0
                    ELSE ter.normalized
                END) AS normalized
           FROM title_metadata_external_ratings ter
           {scope_join}
          WHERE {source_expression} IN ({source_list})
          GROUP BY ter.title_id"
    )
}

/// Where the catalog reads a file's picture size and quality label: its source's
/// when it has one, so a file made from another file sorts and filters by the
/// quality it came from. Queries using it add `facts.source_join(alias)`.
const fn title_catalog_quality_facts(alias: &str) -> QualityFacts<'_> {
    QualityFacts::Ranked {
        alias,
        source: "mfs",
    }
}

// Mirrors `quality_from_video_dimensions` in scryer-application; the two must change together.
fn title_catalog_movie_media_resolution_expression(facts: QualityFacts<'_>) -> String {
    let width = facts.column("video_width");
    let height = facts.column("video_height");
    let quality_id = facts.column("quality_id");
    format!(
        "CASE
            WHEN {width} >= 7680 OR {height} >= 4200 THEN '4320P'
            WHEN {width} >= 3200 OR {height} >= 2100 THEN '2160P'
            WHEN {width} >= 2400 OR {height} >= 1300 THEN '1440P'
            WHEN {width} >= 1800 OR {height} >= 1000 THEN '1080P'
            WHEN {width} >= 1200 OR {height} >= 700 THEN '720P'
            WHEN {width} >= 1000 OR {height} >= 560 THEN '576P'
            WHEN {width} > 0 AND {height} > 0 THEN '480P'
            WHEN TRIM(COALESCE({quality_id}, '')) = '' THEN NULL
            ELSE UPPER(TRIM({quality_id}))
         END"
    )
}

// Mirrors `quality_from_video_dimensions` in scryer-application; the two must change together.
fn title_catalog_movie_media_resolution_rank_expression(facts: QualityFacts<'_>) -> String {
    let width = facts.column("video_width");
    let height = facts.column("video_height");
    let quality_id = facts.column("quality_id");
    format!(
        "CASE
            WHEN {width} >= 7680 OR {height} >= 4200 THEN 4320
            WHEN {width} >= 3200 OR {height} >= 2100 THEN 2160
            WHEN {width} >= 2400 OR {height} >= 1300 THEN 1440
            WHEN {width} >= 1800 OR {height} >= 1000 THEN 1080
            WHEN {width} >= 1200 OR {height} >= 700 THEN 720
            WHEN {width} >= 1000 OR {height} >= 560 THEN 576
            WHEN {width} > 0 AND {height} > 0 THEN 480
            ELSE CASE UPPER(TRIM(COALESCE({quality_id}, '')))
                WHEN '4320P' THEN 4320
                WHEN '2160P' THEN 2160
                WHEN '1440P' THEN 1440
                WHEN '1080P' THEN 1080
                WHEN '1080I' THEN 1080
                WHEN '720P' THEN 720
                WHEN '576P' THEN 576
                WHEN '480P' THEN 480
                WHEN '360P' THEN 360
                ELSE NULL
            END
         END"
    )
}

fn title_catalog_movie_media_hdr_rank_expression(alias: &str) -> String {
    format!(
        "CASE
            WHEN UPPER(TRIM(COALESCE({alias}.video_hdr_format, ''))) LIKE '%DOLBY%'
              OR UPPER(TRIM(COALESCE({alias}.video_hdr_format, ''))) = 'DV' THEN 4
            WHEN UPPER(TRIM(COALESCE({alias}.video_hdr_format, ''))) LIKE '%HDR10+%' THEN 3
            WHEN UPPER(TRIM(COALESCE({alias}.video_hdr_format, ''))) LIKE '%HDR10%' THEN 2
            WHEN TRIM(COALESCE({alias}.video_hdr_format, '')) <> '' THEN 1
            ELSE 0
         END"
    )
}

/// Ranks a file's quality tier, higher is better; 0 for a tier outside the
/// known ladder. Mirrors the tiers `normalized_quality_expression` reports.
// Mirrors `quality_from_video_dimensions` in scryer-application; the two must change together.
fn title_catalog_media_quality_rank_expression(facts: QualityFacts<'_>) -> String {
    let width = facts.column("video_width");
    let height = facts.column("video_height");
    let quality_id = facts.column("quality_id");
    format!(
        "CASE
            WHEN {width} >= 7680 OR {height} >= 4200 THEN 9
            WHEN {width} >= 3200 OR {height} >= 2100 THEN 8
            WHEN {width} >= 2400 OR {height} >= 1300 THEN 7
            WHEN {width} >= 1800 OR {height} >= 1000 THEN 6
            WHEN {width} >= 1200 OR {height} >= 700 THEN 4
            WHEN {width} >= 1000 OR {height} >= 560 THEN 3
            WHEN {width} > 0 AND {height} > 0 THEN 2
            ELSE CASE UPPER(TRIM(COALESCE({quality_id}, '')))
                WHEN '4320P' THEN 9
                WHEN '2160P' THEN 8
                WHEN '1440P' THEN 7
                WHEN '1080P' THEN 6
                WHEN '1080I' THEN 5
                WHEN '720P' THEN 4
                WHEN '576P' THEN 3
                WHEN '480P' THEN 2
                WHEN '360P' THEN 1
                ELSE 0
            END
         END"
    )
}

/// The quality rank of the file the catalog shows as a title's quality: its
/// lowest-quality primary file, or its best additional file when it has no
/// primary, among the main quality profile's files. An added quality profile's
/// files never set the title's quality. Keep the file choice in step with
/// `list_title_quality_summaries`.
///
/// `scope_join` narrows the files read to whole titles; every window partition is
/// one title, so a title it keeps ranks exactly as it would unscoped.
fn title_catalog_media_quality_subquery_scoped(
    dialect: TitleCatalogSqlDialect,
    scope_join: &str,
) -> String {
    let facts = title_catalog_quality_facts("mf");
    let quality_rank = title_catalog_media_quality_rank_expression(facts);
    let source_join = facts.source_join("mf");
    let width = facts.column("video_width");
    let height = facts.column("video_height");
    let quality_id = facts.column("quality_id");
    format!(
        "SELECT title_id, quality_rank
           FROM (
                SELECT mf.title_id,
                       {quality_rank} AS quality_rank,
                       ROW_NUMBER() OVER (
                          PARTITION BY mf.title_id
                          ORDER BY CASE WHEN mf.role = 'primary' THEN 0 ELSE 1 END ASC,
                                   CASE WHEN mf.role = 'primary' THEN {quality_rank} ELSE -({quality_rank}) END ASC,
                                   mf.created_at DESC,
                                   mf.id DESC
                       ) AS quality_row
                  FROM media_files mf
                  {scope_join}{source_join}
                 WHERE {}
                   AND mf.profile_slot = ''
                   AND mf.role IN ('primary', 'additional')
                   AND mf.scan_status <> 'review_required'
                   AND (
                       {width} >= 1000
                       OR {height} >= 560
                       OR ({width} > 0 AND {height} > 0)
                       OR TRIM(COALESCE({quality_id}, '')) <> ''
                   )
           ) ranked
          WHERE quality_row = 1",
        title_catalog_live_media_file_predicate(dialect, "mf")
    )
}

/// The file a movie's media columns describe: its largest live primary file
/// of the main quality profile. An added quality profile's file, however large,
/// never takes over the columns.
///
/// `scope_join` narrows the files read to whole titles; every window partition is
/// one title, so a title it keeps picks the same file it would unscoped.
fn title_catalog_movie_media_subquery_scoped(
    dialect: TitleCatalogSqlDialect,
    scope_join: &str,
) -> String {
    let facts = title_catalog_quality_facts("mf");
    let resolution = title_catalog_movie_media_resolution_expression(facts);
    let resolution_rank = title_catalog_movie_media_resolution_rank_expression(facts);
    let hdr_rank = title_catalog_movie_media_hdr_rank_expression("mf");
    let source_join = facts.source_join("mf");
    format!(
        "SELECT title_id, resolution, hdr_format, audio_codec, resolution_rank, hdr_rank
           FROM (
                SELECT mf.title_id,
                       {resolution} AS resolution,
                       NULLIF(TRIM(mf.video_hdr_format), '') AS hdr_format,
                       COALESCE(NULLIF(TRIM(mf.audio_codec_parsed), ''), NULLIF(TRIM(mf.audio_codec), '')) AS audio_codec,
                       {resolution_rank} AS resolution_rank,
                       {hdr_rank} AS hdr_rank,
                       ROW_NUMBER() OVER (
                          PARTITION BY mf.title_id
                          ORDER BY CASE WHEN mf.size_bytes > 0 THEN mf.size_bytes ELSE 0 END DESC,
                                   mf.created_at DESC,
                                   mf.id DESC
                       ) AS media_row
                  FROM media_files mf
                  {scope_join}
                  JOIN titles t ON t.id = mf.title_id{source_join}
                 WHERE t.facet = 'movie'
                   AND {}
                   AND mf.profile_slot = ''
                   AND mf.role = 'primary'
           ) ranked
          WHERE media_row = 1",
        title_catalog_live_media_file_predicate(dialect, "mf")
    )
}

/// Per-title bytes of the live files linked to an episode, a collection's ordered
/// path, or a series-movie link. Each file counts once: the links are asked as
/// EXISTS, so a file with several of them is still one row and needs no DISTINCT.
fn title_catalog_media_size_subquery_scoped(
    dialect: TitleCatalogSqlDialect,
    scope_join: &str,
) -> String {
    let total_size_expression = title_catalog_total_size_sum_expression(
        dialect,
        "CASE WHEN mf.size_bytes > 0 THEN mf.size_bytes ELSE 0 END",
    );
    format!(
        "SELECT mf.title_id,
                {total_size_expression} AS total_size_bytes
           FROM media_files mf
           {scope_join}
          WHERE {}
            AND (
                EXISTS (SELECT 1 FROM file_episode_map fem WHERE fem.file_id = mf.id)
                OR EXISTS (
                    SELECT 1
                      FROM collections c
                     WHERE c.title_id = mf.title_id
                       AND c.ordered_path = mf.file_path
                )
                OR EXISTS (
                    SELECT 1 FROM file_series_movie_link_map fsmlm WHERE fsmlm.file_id = mf.id
                )
            )
          GROUP BY mf.title_id",
        title_catalog_live_media_file_predicate(dialect, "mf")
    )
}

/// Per-title series progress: episodes on disk over episodes expected, where an
/// episode is expected once it is monitored and has aired, or as soon as it has
/// a file. Every episode counts, specials included, so the sort agrees with the
/// progress shown on the card.
///
/// The aired-through day is the subquery's only bind. `scope_join` narrows the
/// episodes read to whole titles, and each count is per title, so a title it
/// keeps counts exactly as it would unscoped.
fn title_catalog_episode_progress_subquery_scoped(
    dialect: TitleCatalogSqlDialect,
    scope_join: &str,
) -> String {
    format!(
        // A file is asked as EXISTS rather than joined through
        // `file_episode_map`: an episode can map to several files, and the join
        // would fan it out and need COUNT(DISTINCT e.id) to undo it. Without
        // the fan-out each episode is one row, so COUNT counts episodes.
        "SELECT episode.title_id,
                COUNT(CASE WHEN episode.has_file = 1
                             OR (episode.monitored = 1 AND episode.aired = 1)
                           THEN 1 END) AS expected_episodes,
                COUNT(CASE WHEN episode.has_file = 1 THEN 1 END) AS on_disk_episodes
           FROM (
                SELECT e.title_id,
                       CASE WHEN {} THEN 1 ELSE 0 END AS monitored,
                       CASE WHEN {aired} THEN 1 ELSE 0 END AS aired,
                       CASE WHEN EXISTS (
                            SELECT 1
                              FROM file_episode_map fem
                              JOIN media_files mf ON mf.id = fem.file_id
                             WHERE fem.episode_id = e.id
                               AND {}
                               AND fem.role = 'primary'
                               AND mf.scan_status <> 'review_required'
                       ) THEN 1 ELSE 0 END AS has_file
                  FROM episodes e
                  {scope_join}
           ) episode
          GROUP BY episode.title_id",
        title_catalog_bool_column_is_true(dialect, "e.monitored"),
        title_catalog_live_media_file_predicate(dialect, "mf"),
        aired = episode_aired_by_sql("e", "{}"),
    )
}

/// The day an `Episodes` sort counts episodes as aired through, as bound text.
fn title_catalog_episodes_aired_through(sort: &TitleCatalogSort) -> SqlArg {
    let day = sort
        .episodes_aired_through
        .unwrap_or_else(|| chrono::Utc::now().date_naive());
    SqlArg::Text(day.format("%Y-%m-%d").to_string())
}

/// An empty `library_ids` pages every library. Otherwise a row with no library
/// is read too: it decodes to its facet's default library, so the caller
/// filters on the decoded title.
fn build_title_page_after_id_sql(
    after_id: Option<&str>,
    library_ids: &[String],
    excluded_facets: &[MediaFacet],
    limit: usize,
) -> (String, Vec<SqlArg>) {
    let mut sql = format!("SELECT {TITLE_COLUMNS} FROM titles");
    let mut args = Vec::new();
    let mut conditions = Vec::new();
    if let Some(after_id) = after_id {
        conditions.push("id > {}".to_string());
        args.push(SqlArg::Text(after_id.to_string()));
    }
    if !library_ids.is_empty() {
        let placeholders = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        conditions.push(format!(
            "(library_id IN ({placeholders}) OR library_id IS NULL)"
        ));
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));
    }
    if !excluded_facets.is_empty() {
        let placeholders = vec!["{}"; excluded_facets.len()].join(", ");
        conditions.push(format!("facet NOT IN ({placeholders})"));
        args.extend(
            excluded_facets
                .iter()
                .map(|facet| SqlArg::Text(facet.as_str().to_string())),
        );
    }
    if !conditions.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&conditions.join(" AND "));
    }
    sql.push_str(" ORDER BY id LIMIT {}");
    args.push(SqlArg::I64(limit as i64));
    (sql, args)
}

/// The ranked search page. The facet is already in `match_ranks`: the lanes
/// that produced them were asked for it.
fn build_ranked_title_list_sql(
    library_ids: Option<&[String]>,
    match_ranks: &[(String, i64)],
    postgres: bool,
) -> (String, Vec<SqlArg>) {
    let mut sql = format!(
        "SELECT {TITLE_COLUMNS}
           FROM titles
           JOIN ({ranks}) ranked_titles ON ranked_titles.title_id = titles.id",
        ranks = scryer_infrastructure_library_search::title_match_ranks_rows_sql(postgres),
    );
    let mut args = vec![SqlArg::Text(
        scryer_infrastructure_library_search::title_match_ranks_json(match_ranks),
    )];

    if let Some(library_ids) = library_ids {
        if library_ids.is_empty() {
            sql.push_str(" WHERE 1 = 0");
        } else {
            let placeholders = std::iter::repeat_n("{}", library_ids.len())
                .collect::<Vec<_>>()
                .join(", ");
            sql.push_str(&format!(" WHERE library_id IN ({placeholders})"));
            args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        }
    }

    sql.push_str(" ORDER BY ranked_titles.rank, LOWER(name), id");
    (sql, args)
}

async fn load_title_tx(
    tx: &mut SqlTx<'_>,
    id: &str,
    include_external_ids: bool,
) -> AppResult<Option<Title>> {
    load_title_tx_with_mode(
        tx,
        id,
        include_external_ids,
        PersistedTitleReadMode::Presentation,
    )
    .await
}

async fn load_title_tx_with_mode(
    tx: &mut SqlTx<'_>,
    id: &str,
    include_external_ids: bool,
    mode: PersistedTitleReadMode,
) -> AppResult<Option<Title>> {
    let sql = format!("SELECT {TITLE_COLUMNS} FROM titles WHERE id = {{}}");
    let row =
        SqlRuntime::fetch_optional(SqlExec::Tx(tx), &sql, &[SqlArg::Text(id.to_string())]).await?;
    let mut title = decode_optional_runtime_title_row(row.as_ref(), mode, include_external_ids)?;
    if let Some(title) = title.as_mut() {
        attach_metadata_tags_to_titles(SqlExec::Tx(tx), std::slice::from_mut(title)).await?;
    }
    Ok(title)
}

async fn load_title_tx_or_not_found(
    tx: &mut SqlTx<'_>,
    id: &str,
    include_external_ids: bool,
) -> AppResult<Title> {
    load_title_tx(tx, id, include_external_ids)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::TitleStoreReason::NotFound,
                format!("title {id}"),
            )
        })
}

async fn load_title_canonical_tx_or_not_found(
    tx: &mut SqlTx<'_>,
    id: &str,
    include_external_ids: bool,
) -> AppResult<Title> {
    load_title_tx_with_mode(
        tx,
        id,
        include_external_ids,
        PersistedTitleReadMode::Canonical,
    )
    .await?
    .ok_or_else(|| {
        AppError::not_found_reason(
            crate::error_reasons::TitleStoreReason::NotFound,
            format!("title {id}"),
        )
    })
}

async fn list_existing_title_ids_for_external_ids_tx(
    tx: &mut SqlTx<'_>,
    library_id: &str,
    external_ids: &[NormalizedExternalId],
) -> AppResult<Vec<String>> {
    if external_ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut sql =
        "SELECT DISTINCT title_id FROM title_external_ids WHERE library_id = {}".to_string();
    let mut args = vec![SqlArg::Text(library_id.to_string())];
    sql.push_str(" AND (");
    for (index, (source, kind, value)) in external_ids.iter().enumerate() {
        if index > 0 {
            sql.push_str(" OR ");
        }
        // An id that names its entity kind matches only that kind: tvdb movie
        // 7373 is not tvdb series 7373. An id without a kind keeps the old
        // behaviour and matches any kind, which is what user, plugin and
        // pre-kind callers supply.
        if kind.is_empty() {
            sql.push_str("(LOWER(source) = LOWER({}) AND external_id = {})");
            args.push(SqlArg::Text(source.clone()));
            args.push(SqlArg::Text(value.clone()));
        } else {
            sql.push_str("(LOWER(source) = LOWER({}) AND external_kind = {} AND external_id = {})");
            args.push(SqlArg::Text(source.clone()));
            args.push(SqlArg::Text(kind.clone()));
            args.push(SqlArg::Text(value.clone()));
        }
    }
    sql.push(')');

    SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args)
        .await?
        .into_iter()
        .map(|row| row.text("title_id"))
        .collect()
}

async fn find_existing_title_for_create_tx(
    tx: &mut SqlTx<'_>,
    title: &Title,
) -> AppResult<Option<Title>> {
    let external_ids = normalized_external_ids(&title.external_ids);
    if !external_ids.is_empty() {
        let title_ids =
            list_existing_title_ids_for_external_ids_tx(tx, &title.library_id, &external_ids)
                .await?;
        match title_ids.as_slice() {
            [] => {}
            // Refused, never created beside a title that cannot be read.
            [existing_id] => {
                return load_title_tx_or_not_found(tx, existing_id, true)
                    .await
                    .map(Some);
            }
            _ => {
                return Err(AppError::validation_refused(
                    crate::error_reasons::TitleStoreReason::ExternalIdAmbiguous,
                    "external ids already map to multiple titles".to_string(),
                ));
            }
        }
    }

    Ok(None)
}

pub(crate) async fn create_or_get_title_preserving_options_tx(
    tx: &mut SqlTx<'_>,
    proof: &TitleFolderWriteProof,
    title: &Title,
    selection: &MonitorSelection,
) -> AppResult<CreateTitleOutcome> {
    if let Some(existing) = find_existing_title_for_create_tx(tx, title).await? {
        // Several movies can be admitted before their shared container hydrates.
        // Extend only its advanced selection, retaining seasons and siblings.
        // Existing links (including explicit unmonitored overrides) are untouched.
        if existing.monitored && existing.options.effective_monitor_type().uses_selection() {
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                "UPDATE titles SET id = id WHERE id = {}",
                &[SqlArg::Text(existing.id.clone())],
            )
            .await?;
            let current = load_title_tx_or_not_found(tx, &existing.id, true).await?;
            if !current.monitored || !current.options.effective_monitor_type().uses_selection() {
                return Ok(CreateTitleOutcome {
                    title: current,
                    reused_existing: true,
                });
            }
            let mut merged =
                load_monitor_selection(SqlExec::Tx(tx), OWNER_KIND_TITLE, &existing.id)
                    .await?
                    .unwrap_or_default();
            let before = merged.clone();
            for movie in &selection.series_movies {
                let mut conditions = Vec::new();
                let mut args = vec![SqlArg::Text(existing.id.clone())];
                for id in &movie.external_ids {
                    let column = match id.source.as_str() {
                        "tvdb" => "tvdb_id",
                        "tmdb" => "tmdb_id",
                        "imdb" => "imdb_id",
                        "mal" => "mal_id",
                        "anidb" => "anidb_id",
                        _ => continue,
                    };
                    conditions.push(format!("me.{column} = {{}}"));
                    args.push(SqlArg::Text(id.value.clone()));
                }
                if conditions.is_empty() {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::TitleStoreReason::MovieIdentityUnsupported,
                        "selected movie has no supported identity",
                    ));
                }
                let present = SqlRuntime::fetch_optional(SqlExec::Tx(tx), &format!(
                    "SELECT sml.id FROM series_movie_links sml JOIN movie_entities me ON me.id = sml.movie_entity_id WHERE sml.series_title_id = {{}} AND ({}) LIMIT 1",
                    conditions.join(" OR ")
                ), &args).await?.is_some();
                if !present {
                    merged.series_movies.push(movie.clone());
                }
            }
            let merged = merged.normalized();
            if merged != before {
                replace_monitor_selection_tx(tx, OWNER_KIND_TITLE, &existing.id, Some(&merged))
                    .await?;
            }
        }
        return Ok(CreateTitleOutcome {
            title: existing,
            reused_existing: true,
        });
    }
    create_title_tx(tx, proof, title).await?;
    replace_monitor_selection_tx(tx, OWNER_KIND_TITLE, &title.id, Some(selection)).await?;
    Ok(CreateTitleOutcome {
        title: load_title_tx_or_not_found(tx, &title.id, true).await?,
        reused_existing: false,
    })
}

pub(crate) async fn create_or_get_title_tx(
    tx: &mut SqlTx<'_>,
    proof: &TitleFolderWriteProof,
    title: &Title,
    options_patch: &TitleOptionsPatch,
) -> AppResult<CreateTitleOutcome> {
    if let Some(mut existing) = find_existing_title_for_create_tx(tx, title).await? {
        refuse_direct_root_write_for_reused_title_tx(
            tx,
            &existing,
            options_patch,
            &title.root_folder_id,
        )
        .await?;
        let previous_options = existing.options.clone();
        apply_reused_title_options_patch(&mut existing, options_patch, &title.root_folder_id);
        keep_numbering_for_reused_title_with_files_tx(
            tx,
            &existing.id,
            &previous_options,
            &mut existing.options,
        )
        .await?;
        reconcile_library_numbering_change_tx(
            tx,
            &existing.id,
            &previous_options,
            &mut existing.options,
            NumberingChange::NoFiles,
        )
        .await?;
        persist_title_tx(
            tx,
            &existing,
            HydrationStateWrite::Preserve,
            MissingLabels::LeaveOut,
        )
        .await?;
        return Ok(CreateTitleOutcome {
            title: load_title_tx_or_not_found(tx, &existing.id, true).await?,
            reused_existing: true,
        });
    }
    create_title_tx(tx, proof, title).await?;
    if let Some(switched_off) = options_patch.switched_off_profiles.as_deref() {
        crate::media::libraries::profile_slot_store::insert_switched_off_profiles_tx(
            tx,
            &title.id,
            &title.library_id,
            switched_off,
        )
        .await?;
    }
    Ok(CreateTitleOutcome {
        title: load_title_tx_or_not_found(tx, &title.id, true).await?,
        reused_existing: false,
    })
}

/// A title created without a folder changes no title's folder, so only a
/// title created with one marks `proof`.
async fn create_title_tx(
    tx: &mut SqlTx<'_>,
    proof: &TitleFolderWriteProof,
    title: &Title,
) -> AppResult<()> {
    let library = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM libraries WHERE id = {} AND facet = {}",
        &[
            SqlArg::Text(title.library_id.clone()),
            SqlArg::Text(title.facet.as_str().to_string()),
        ],
    )
    .await?;
    if library.is_none() {
        return Err(AppError::validation_refused(
            crate::error_reasons::LibraryStoreReason::FacetLibraryNotFound,
            format!(
                "library {} does not exist for facet {}",
                title.library_id,
                title.facet.as_str()
            ),
        ));
    }

    // A new title's folder is recorded through the one folder write path, in
    // this transaction, so it is held to the same uniqueness as any other.
    let folder = title
        .folder_path
        .as_deref()
        .filter(|folder| title_folder_key(folder).is_some());
    if folder.is_some() {
        lock_title_folder_writes_tx(tx, &title.id).await?;
    }
    let args = title_write_args(title, scheduled_hydration_attempt(title), 0);
    SqlRuntime::execute(SqlExec::Tx(tx), TITLE_INSERT_SQL, &args).await?;
    if let Some(folder) = folder {
        assign_title_folders_tx(tx, proof, &[TitleFolderWrite::assign(&title.id, folder)]).await?;
    }
    replace_title_settings_rows_tx(tx, title, MissingLabels::Register(&title.tags)).await?;
    replace_title_search_projection_sql_tx(tx, title).await?;
    replace_title_external_ids_projection_sql_tx(tx, title).await?;
    Ok(())
}

/// Arbitrary key of the transaction-scoped Postgres lock that serializes
/// title folder writes, so two writers cannot both pass the checks below for
/// one folder. On SQLite the writer gate already serializes them.
const TITLE_FOLDER_WRITE_LOCK_KEY: i64 = 0x7469_746c_6564_6972;

/// Take the title folder write lock for the rest of the transaction. A
/// transaction that will also lock or write `titles` some other way takes
/// this first, so every folder writer queues in one order. Taking it again
/// in the same transaction is harmless.
pub(crate) async fn lock_title_folder_writes_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
) -> AppResult<()> {
    if let SqlTx::Postgres(_) = tx {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "SELECT pg_advisory_xact_lock({})",
            &[SqlArg::I64(TITLE_FOLDER_WRITE_LOCK_KEY)],
        )
        .await?;
    } else {
        // Take the database write lock before any read that a check relies on.
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "UPDATE titles SET id = id WHERE id = {}",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
    }
    Ok(())
}

/// The only statement sequence that writes `titles.folder_path`.
///
/// Takes the folder write lock before reading anything, reads the written
/// titles' current folders, every title whose folder key equals, contains or
/// lies inside a new folder, and every library root, refuses the batch if any
/// write conflicts, and then writes each folder with its key. The written
/// titles' keys are released first, so a swap never trips the unique index
/// halfway through.
pub(crate) async fn assign_title_folders_tx(
    tx: &mut SqlTx<'_>,
    proof: &TitleFolderWriteProof,
    writes: &[TitleFolderWrite],
) -> AppResult<()> {
    let Some(first) = writes.first() else {
        return Ok(());
    };
    proof.mark();
    lock_title_folder_writes_tx(tx, &first.title_id).await?;

    let planned = read_title_folder_write_plan(&mut TitleFolderPlanSource::Tx(tx), writes).await?;
    let ids = writes
        .iter()
        .map(|write| SqlArg::Text(write.title_id.clone()))
        .collect::<Vec<_>>();

    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "UPDATE titles SET folder_path_key = NULL WHERE id IN ({})",
            sql_placeholders(ids.len())
        ),
        &ids,
    )
    .await?;
    for write in planned {
        let sql = if write.folder_path.is_some() {
            // A title that holds a folder again no longer carries the reason
            // an earlier repair cleared it for.
            "UPDATE titles SET folder_path = {}, folder_path_key = {}, \
             folder_conflict_reason = NULL, folder_conflict_path = NULL WHERE id = {}"
        } else {
            "UPDATE titles SET folder_path = {}, folder_path_key = {} WHERE id = {}"
        };
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            sql,
            &[
                SqlArg::OptText(write.folder_path),
                SqlArg::OptText(write.key),
                SqlArg::Text(write.title_id),
            ],
        )
        .await?;
    }
    Ok(())
}

/// Where [`read_title_folder_write_plan`] reads from: the write's own
/// transaction, after the folder write lock, or a plain read for a pre-flight
/// check that writes nothing.
enum TitleFolderPlanSource<'a, 'db> {
    Tx(&'a mut SqlTx<'db>),
    Read(SqlExec<'a, 'db>),
}

impl<'db> TitleFolderPlanSource<'_, 'db> {
    fn exec(&mut self) -> SqlExec<'_, 'db> {
        match self {
            Self::Tx(tx) => SqlExec::Tx(tx),
            Self::Read(SqlExec::Target(target)) => SqlExec::Target(*target),
            Self::Read(SqlExec::Tx(tx)) => SqlExec::Tx(tx),
        }
    }
}

/// Read the written titles' current folders, every title whose folder key
/// equals, contains or lies inside a new folder, and every library root, and
/// plan the batch against them. Refuses the batch if any write conflicts.
async fn read_title_folder_write_plan(
    source: &mut TitleFolderPlanSource<'_, '_>,
    writes: &[TitleFolderWrite],
) -> AppResult<Vec<scryer_application::title_folder_keys::PlannedTitleFolderWrite>> {
    let ids = writes
        .iter()
        .map(|write| SqlArg::Text(write.title_id.clone()))
        .collect::<Vec<_>>();
    let mut current = BTreeMap::new();
    for row in SqlRuntime::fetch_all(
        source.exec(),
        &format!(
            "SELECT id, folder_path FROM titles WHERE id IN ({})",
            sql_placeholders(ids.len())
        ),
        &ids,
    )
    .await?
    {
        current.insert(row.text("id")?, row.opt_text("folder_path")?);
    }
    if matches!(source, TitleFolderPlanSource::Read(_)) {
        // A pre-flight check may name a title it is about to create.
        for write in writes {
            current.entry(write.title_id.clone()).or_insert(None);
        }
    }

    let mut occupants = Vec::new();
    let mut seen = BTreeSet::new();
    for key in writes
        .iter()
        .filter_map(|write| write.folder.as_deref().and_then(title_folder_key))
    {
        let mut lookups = Vec::new();
        let mut related = title_folder_key_ancestors(&key);
        related.push(key.clone());
        lookups.push((
            format!(
                "SELECT id, name, folder_path, folder_path_key FROM titles WHERE folder_path_key IN ({})",
                sql_placeholders(related.len())
            ),
            related.into_iter().map(SqlArg::Text).collect::<Vec<_>>(),
        ));
        if let Some((low, high)) = title_folder_key_descendant_bounds(&key) {
            lookups.push((
                "SELECT id, name, folder_path, folder_path_key FROM titles \
                 WHERE folder_path_key >= {} AND folder_path_key < {}"
                    .to_string(),
                vec![SqlArg::Text(low), SqlArg::Text(high)],
            ));
        }
        for (sql, args) in lookups {
            for row in SqlRuntime::fetch_all(source.exec(), &sql, &args).await? {
                let title_id = row.text("id")?;
                if !seen.insert(title_id.clone()) {
                    continue;
                }
                let (Some(folder_path), Some(key)) = (
                    row.opt_text("folder_path")?,
                    row.opt_text("folder_path_key")?,
                ) else {
                    continue;
                };
                occupants.push(TitleFolderOccupant {
                    title_id,
                    title_name: row.text("name")?,
                    folder_path,
                    key,
                });
            }
        }
    }

    let roots = SqlRuntime::fetch_all(source.exec(), "SELECT path FROM library_roots", &[])
        .await?
        .into_iter()
        .map(|row| row.text("path"))
        .collect::<AppResult<Vec<_>>>()?;

    plan_title_folder_writes(writes, &current, &occupants, &roots)
}

async fn resolve_pending_import_for_created_title_tx(
    tx: &mut SqlTx<'_>,
    pending_import_id: &str,
    title: &Title,
) -> AppResult<()> {
    if !scryer_application::facet_definition(&title.facet).has_episodes {
        // A folder ownership conflict row is bound to the title that already
        // owns another folder; matching it to a new title replaces that
        // binding, and the other title is not touched.
        let rows = SqlRuntime::execute(
            SqlExec::Tx(tx),
            "DELETE FROM library_scan_unmatched_items
              WHERE id = {}
                AND library_id = {}
                AND facet = {}
                AND (title_id IS NULL OR reason_code = {})",
            &[
                SqlArg::Text(pending_import_id.to_string()),
                SqlArg::Text(title.library_id.clone()),
                SqlArg::Text(title.facet.as_str().to_string()),
                SqlArg::Text(
                    scryer_application::location::conflicts::PENDING_REASON
                        .code()
                        .to_owned(),
                ),
            ],
        )
        .await?;
        if rows != 1 {
            return Err(AppError::validation_refused(
                crate::error_reasons::TitleStoreReason::PendingImportUnresolved,
                format!(
                    "pending import {pending_import_id} could not be resolved for title {}",
                    title.id
                ),
            ));
        }
        return Ok(());
    }

    let now = Utc::now();
    let updated_at = SqlArg::Timestamp(now);
    let rows = SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE library_scan_unmatched_items
            SET title_id = {},
                status = {},
                updated_at = {}
          WHERE id = {}
            AND library_id = {}
            AND facet = {}
            AND title_id IS NULL",
        &[
            SqlArg::Text(title.id.clone()),
            SqlArg::Text(PendingImportStatus::Pending.as_str().to_string()),
            updated_at,
            SqlArg::Text(pending_import_id.to_string()),
            SqlArg::Text(title.library_id.clone()),
            SqlArg::Text(title.facet.as_str().to_string()),
        ],
    )
    .await?;
    if rows != 1 {
        return Err(AppError::validation_refused(
            crate::error_reasons::TitleStoreReason::PendingImportUnresolved,
            format!(
                "pending import {pending_import_id} could not be resolved for title {}",
                title.id
            ),
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
enum HydrationStateWrite {
    Preserve,
    Reschedule,
    Clear,
}

/// Whether the title still owns at least one live file on disk, using the same
/// recycle-bin exclusion the media-file listing applies, so "tracked files"
/// means the same thing here as it does everywhere else.
async fn title_has_tracked_files_tx(tx: &mut SqlTx<'_>, title_id: &str) -> AppResult<bool> {
    let dialect = match &*tx {
        SqlTx::Sqlite(_) => TitleCatalogSqlDialect::Sqlite,
        SqlTx::Postgres(_) => TitleCatalogSqlDialect::Postgres,
    };
    let sql = format!(
        "SELECT mf.id
           FROM media_files mf
          WHERE mf.title_id = {{}}
            AND {}
          LIMIT 1",
        title_catalog_live_media_file_predicate(dialect, "mf")
    );
    Ok(
        SqlRuntime::fetch_optional(SqlExec::Tx(tx), &sql, &[SqlArg::Text(title_id.to_string())])
            .await?
            .is_some(),
    )
}

/// FR-077/SC-009 on the creation path's reuse branch. Creating a title may pick
/// its root, but reusing one that already exists is not creating it: rewriting
/// the root there would move the catalog entry while the files stay put, which
/// is the direct write the move workflow replaces. Only a real change on a
/// title with tracked files is refused, so re-adding a title on the root it
/// already sits on, and reuse of a fileless title, both stay on the direct path.
async fn refuse_direct_root_write_for_reused_title_tx(
    tx: &mut SqlTx<'_>,
    existing: &Title,
    patch: &TitleOptionsPatch,
    requested_root_folder_id: &str,
) -> AppResult<()> {
    if patch.root_folder_id.is_none() || requested_root_folder_id == existing.root_folder_id {
        return Ok(());
    }
    if !title_has_tracked_files_tx(tx, &existing.id).await? {
        return Ok(());
    }
    Err(AppError::direct_root_write_retired(
        &existing.name,
        &existing.id,
    ))
}

fn apply_reused_title_options_patch(
    title: &mut Title,
    patch: &TitleOptionsPatch,
    requested_root_folder_id: &str,
) {
    if let Some(value) = &patch.min_availability {
        title.min_availability = value.clone();
    }
    patch.apply_to(&mut title.options);
    if patch.root_folder_id.is_some() {
        title.root_folder_id = requested_root_folder_id.to_string();
    }
}

/// Set or clear one title's layout-applied flag inside `tx`, writing only
/// when it changes. Returns whether the title now has it.
pub(crate) async fn set_library_layout_applied_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    applied: bool,
) -> AppResult<bool> {
    let changed = tx
        .execute(
            "UPDATE titles SET library_layout_applied = {} \
              WHERE id = {} AND library_layout_applied <> {}",
            &[
                SqlArg::Bool(applied),
                SqlArg::Text(title_id.to_string()),
                SqlArg::Bool(applied),
            ],
        )
        .await?;
    if changed > 0 {
        return Ok(applied);
    }
    let present = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT library_layout_applied FROM titles WHERE id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(match present {
        Some(row) => row.bool("library_layout_applied")?,
        None => false,
    })
}

/// Keep the stored Library numbering when re-adding an existing title would
/// change it while the title has files. Only the numbering switch, which
/// renames the files with it, changes the numbering of such a title; a re-add
/// carrying another numbering leaves it as it was. Reads nothing unless the
/// numbering would change.
async fn keep_numbering_for_reused_title_with_files_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    previous: &scryer_domain::TitleOptions,
    options: &mut scryer_domain::TitleOptions,
) -> AppResult<()> {
    if previous.effective_library_numbering() == options.effective_library_numbering() {
        return Ok(());
    }
    let has_files = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT 1 AS present FROM media_files WHERE title_id = {} LIMIT 1",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?
    .is_some();
    if has_files {
        options.library_numbering = previous.library_numbering;
    }
    Ok(())
}

/// Who may change a title's Library numbering in a write.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NumberingChange {
    /// Only while the title has no files.
    NoFiles,
    /// The numbering switch, which renames the title's files with it.
    Switch,
}

/// Keep a title's library layout in step with a library numbering change, in
/// the transaction that saves it, before the title is written. A write that
/// does not change the numbering issues nothing.
///
/// Any change of numbering moves every laid-out episode's numbers, so the
/// files no longer follow the layout and the applied tag is removed. A switch
/// to Community while the title has no files at all leaves nothing to rename,
/// so the tag is set. Leaving Community puts every episode back on its
/// official numbers, so a title is never stored on another numbering with
/// layout numbers left behind. The frozen season numbers stay, so switching
/// back lays the same seasons out.
///
/// A change of numbering on a title that has files is refused unless
/// `numbering_change` is [`NumberingChange::Switch`]; the read that decides it
/// is the one that decides the tag, inside the write's transaction.
///
/// Only the store decides the applied flag. Whatever the caller wrote, the
/// flag is first put back to what the stored row had, so a settings write can
/// neither set nor clear it.
async fn reconcile_library_numbering_change_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    previous: &scryer_domain::TitleOptions,
    options: &mut scryer_domain::TitleOptions,
    numbering_change: NumberingChange,
) -> AppResult<()> {
    use scryer_domain::LibraryNumbering;
    options.library_layout_applied = previous.library_layout_applied;
    let previous = previous.effective_library_numbering();
    let next = options.effective_library_numbering();
    if previous == next {
        return Ok(());
    }
    options.library_layout_applied = false;
    let has_files = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT 1 AS present FROM media_files WHERE title_id = {} LIMIT 1",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?
    .is_some();
    // Files named for the old numbering would no longer match it; only the
    // switch, which renames them, may change the numbering of such a title.
    if has_files && numbering_change == NumberingChange::NoFiles {
        return Err(AppError::validation_refused(
            scryer_application::LibraryReason::NumberingChangeRequiresRename,
            "this title has files; change its library numbering from the rename preview",
        ));
    }
    if next == LibraryNumbering::Community {
        if !has_files {
            options.library_layout_applied = true;
        }
        return Ok(());
    }
    if previous != LibraryNumbering::Community {
        return Ok(());
    }
    tx.execute(
        "UPDATE episodes \
            SET layout_season_number = NULL, layout_episode_number = NULL, \
                layout_season_name = NULL \
          WHERE title_id = {} \
            AND (layout_season_number IS NOT NULL OR layout_episode_number IS NOT NULL \
                 OR layout_season_name IS NOT NULL)",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(())
}

/// Write a whole title. `missing_labels` is [`MissingLabels::Register`] only
/// for the labels the operator supplied in this write; a title read from
/// storage and saved again must not bring a deleted tag back.
async fn persist_title_tx(
    tx: &mut SqlTx<'_>,
    title: &Title,
    hydration_state: HydrationStateWrite,
    missing_labels: MissingLabels<'_>,
) -> AppResult<()> {
    // Another title in this library may already own one of these ids (an
    // upstream mapping error, or an anime mapping that points at a sibling
    // release). Drop just that id instead of letting the projection's unique
    // index abort the transaction and discard every other metadata field.
    let conflicts = conflicting_title_external_ids_tx(tx, title).await?;
    // Keep the stored JSON identical to what the projection will hold: the
    // retained entries are exactly the normalized ones minus the conflicts, so
    // the two views can never disagree.
    let retained = normalized_external_id_entries(&title.external_ids)
        .into_iter()
        .filter(|(_, triple)| {
            !conflicts.iter().any(|conflict| {
                (&conflict.source, &conflict.kind, &conflict.value)
                    == (&triple.0, &triple.1, &triple.2)
            })
        })
        .map(|(index, _)| index)
        .collect::<std::collections::HashSet<_>>();

    let filtered_title;
    let title = if retained.len() == title.external_ids.len() {
        title
    } else {
        for conflict in &conflicts {
            tracing::warn!(
                title_id = %title.id,
                title_name = %title.name,
                library_id = %title.library_id,
                external_id_key = %conflict.key(),
                source = %conflict.source,
                external_kind = %conflict.kind,
                external_id = %conflict.value,
                owner_title_id = %conflict.owner_title_id,
                owner_title_name = conflict.owner_title_name.as_deref().unwrap_or("unknown"),
                "skipping external id already owned by another title in this library"
            );
        }
        let mut owned = title.clone();
        let mut index = 0usize;
        owned.external_ids.retain(|_| {
            let keep = retained.contains(&index);
            index += 1;
            keep
        });
        filtered_title = owned;
        &filtered_title
    };

    let preserve_hydration_state = matches!(hydration_state, HydrationStateWrite::Preserve);
    let (metadata_hydration_next_attempt_at, metadata_hydration_attempt_count) =
        match hydration_state {
            HydrationStateWrite::Preserve | HydrationStateWrite::Clear => (None, 0),
            HydrationStateWrite::Reschedule => (scheduled_hydration_attempt(title), 0),
        };
    let mut args = title_write_args(
        title,
        metadata_hydration_next_attempt_at,
        metadata_hydration_attempt_count,
    );
    args.push(SqlArg::Bool(preserve_hydration_state));
    args.push(SqlArg::Bool(preserve_hydration_state));
    SqlRuntime::execute(SqlExec::Tx(tx), TITLE_UPSERT_SQL, &args).await?;
    replace_title_settings_rows_tx(tx, title, missing_labels).await?;
    replace_title_search_projection_sql_tx(tx, title).await?;
    replace_title_external_ids_projection_sql_tx(tx, title).await?;
    Ok(())
}

/// Drop the labels, settings and anime facts whose bag entries start with
/// one of `prefixes`, the form a facet conversion plan names them in. The
/// title is read back through its bag so a plan recorded by an older release
/// drops exactly what it named.
fn drop_title_values_by_legacy_prefix(title: &mut Title, prefixes: &[String]) {
    let library_layout_applied = title.options.library_layout_applied;
    let mut bag = title.legacy_tag_bag();
    bag.retain(|tag| {
        !prefixes
            .iter()
            .any(|prefix| tag.starts_with(prefix.as_str()))
    });
    let parsed = scryer_domain::parse_title_tag_bag(&bag, scryer_domain::TitleTagBagSource::Stored);
    title.tags = parsed.labels;
    title.options = parsed.options;
    // The store alone decides the layout flag.
    title.options.library_layout_applied = library_layout_applied;
    title.anime_facts = parsed.anime_facts;
}

fn scheduled_hydration_attempt(title: &Title) -> Option<chrono::DateTime<Utc>> {
    if title.metadata_fetched_at.is_none() && title_has_supported_hydration_identity(title) {
        Some(Utc::now())
    } else {
        None
    }
}

fn title_write_args(
    title: &Title,
    metadata_hydration_next_attempt_at: Option<chrono::DateTime<Utc>>,
    metadata_hydration_attempt_count: i64,
) -> Vec<SqlArg> {
    let options = &title.options;
    vec![
        SqlArg::Text(title.id.clone()),
        SqlArg::Text(title.library_id.clone()),
        SqlArg::Text(title.name.clone()),
        SqlArg::Text(title.facet.as_str().to_string()),
        SqlArg::Bool(title.monitored),
        scryer_infrastructure_sql::json::json_list_arg(&title.external_ids),
        SqlArg::Text(title.root_folder_id.clone()),
        SqlArg::OptText(title.created_by.clone()),
        SqlArg::Timestamp(title.created_at),
        SqlArg::OptI64(title.year.map(i64::from)),
        SqlArg::OptText(title.overview.clone()),
        SqlArg::OptText(title.poster_url.clone()),
        SqlArg::OptText(title.background_url.clone()),
        SqlArg::OptText(title.sort_title.clone()),
        SqlArg::Text(title_catalog_sort_key(
            &title.name,
            title.metadata_language.as_deref(),
        )),
        SqlArg::Text(title_catalog_name_tie_key(&title.name)),
        SqlArg::OptText(title.slug.clone()),
        SqlArg::OptText(title.imdb_id.clone()),
        SqlArg::OptI64(title.runtime_minutes.map(i64::from)),
        SqlArg::OptF64(title.popularity),
        SqlArg::OptText(title.content_status.clone()),
        SqlArg::OptText(title.language.clone()),
        SqlArg::OptText(title.first_aired.clone()),
        SqlArg::OptText(title.network.clone()),
        SqlArg::OptText(title.studio.clone()),
        SqlArg::OptText(title.country.clone()),
        scryer_infrastructure_sql::json::json_list_arg(&title.aliases),
        SqlArg::OptText(title.metadata_language.clone()),
        SqlArg::OptTimestamp(title.metadata_fetched_at),
        SqlArg::OptText(title.min_availability.clone()),
        SqlArg::OptText(title.digital_release_date.clone()),
        SqlArg::OptText(
            title
                .movie_release_dates
                .as_ref()
                .and_then(|dates| scryer_codec::json::to_string(dates).ok()),
        ),
        scryer_infrastructure_sql::json::json_list_arg(&title.tagged_aliases),
        SqlArg::OptText(options.quality_profile_id.clone()),
        SqlArg::OptText(
            options
                .release_numbering
                .map(|value| value.as_str().to_owned()),
        ),
        SqlArg::OptText(options.monitor_type.map(|value| value.code().to_owned())),
        SqlArg::OptBool(options.monitor_specials),
        SqlArg::OptBool(options.inter_season_movies),
        SqlArg::OptText(options.filler_policy.map(|value| value.code().to_owned())),
        SqlArg::OptText(options.recap_policy.map(|value| value.code().to_owned())),
        SqlArg::Bool(options.search_languages.is_some()),
        SqlArg::OptBool(options.use_season_folders),
        SqlArg::OptText(
            options
                .library_numbering
                .map(|value| value.as_str().to_owned()),
        ),
        SqlArg::Bool(options.library_layout_applied),
        SqlArg::Bool(options.community_layout_available),
        SqlArg::OptF64(title.anime_facts.mal_score),
        SqlArg::OptText(
            title
                .anime_facts
                .media_type
                .map(|value| value.code().to_owned()),
        ),
        SqlArg::OptText(
            title
                .anime_facts
                .status
                .map(|value| value.code().to_owned()),
        ),
        SqlArg::OptTimestamp(metadata_hydration_next_attempt_at),
        SqlArg::I64(metadata_hydration_attempt_count),
    ]
}

async fn load_title_ratings(
    datastore: &StoreDatastore,
    title_id: &str,
) -> AppResult<TitleRatingSummary> {
    let mut ratings =
        load_title_metadata_ratings(datastore.read_exec(), &[title_id.to_string()]).await?;
    Ok(ratings.remove(title_id).unwrap_or_default())
}

/// The read behind [`TitleRepository::list_title_match_episodes`]: the four
/// columns the RSS title decision uses, one statement per bounded chunk of
/// title ids, served by `idx_episodes_title`.
async fn load_title_match_episodes(
    datastore: &StoreDatastore,
    title_ids: &[String],
) -> AppResult<Vec<(String, scryer_application::TitleMatchEpisode)>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let (ids, per_statement) = id_list_statements(
        title_ids,
        1,
        0,
        max_binds(&datastore.read_exec()),
        TITLE_ID_LIST_BIND_CHUNK,
    );
    let mut episodes = Vec::new();
    for chunk in ids.chunks(per_statement) {
        let placeholders = std::iter::repeat_n("{}", chunk.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT title_id, season_number, episode_number, air_date, title
               FROM episodes
              WHERE title_id IN ({placeholders})"
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        for row in &SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await? {
            episodes.push((
                row.text("title_id")?,
                scryer_application::TitleMatchEpisode {
                    season_number: row.opt_text("season_number")?,
                    episode_number: row.opt_text("episode_number")?,
                    air_date: row.opt_text("air_date")?,
                    title: row.opt_text("title")?,
                },
            ));
        }
    }
    Ok(episodes)
}

/// The grouped read behind [`TitleRepository::list_title_aired_episode_counts`]:
/// the aired count of [`load_title_episode_shapes`] over the same episodes,
/// served by the same two keys, without its file probes.
async fn load_title_aired_episode_counts(
    datastore: &StoreDatastore,
    title_ids: &[String],
    today: chrono::NaiveDate,
) -> AppResult<Vec<(String, i64)>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let today = today.format("%Y-%m-%d").to_string();
    let (ids, per_statement) = id_list_statements(
        title_ids,
        1,
        1,
        max_binds(&datastore.read_exec()),
        TITLE_ID_LIST_BIND_CHUNK,
    );
    let aired = episode_aired_by_sql("e", "{}");
    let mut counts = Vec::new();
    for chunk in ids.chunks(per_statement) {
        let placeholders = vec!["{}"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT e.title_id,
                    COUNT(CASE WHEN {aired} THEN 1 END) AS aired_episode_count
               FROM episodes e
              INNER JOIN collections c ON c.id = e.collection_id
              WHERE e.title_id IN ({placeholders})
                AND c.collection_type <> 'specials'
                AND c.collection_index <> '0'
              GROUP BY e.title_id"
        );
        let mut args = vec![SqlArg::Text(today.clone())];
        args.extend(chunk.iter().cloned().map(SqlArg::Text));
        for row in &SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await? {
            counts.push((row.text("title_id")?, row.i64("aired_episode_count")?));
        }
    }
    Ok(counts)
}

/// The grouped read behind [`TitleRepository::list_title_episode_shapes`].
///
/// One statement per bounded chunk of title ids, grouped by title. The id
/// filter is served by `idx_episodes_title (title_id, season_number)`, the
/// season join by the `collections` key, and the file probe by
/// `idx_file_episode_map_episode` and the `media_files` key. Episodes count the
/// way the catalog's episode progress counts them: regular seasons only, and a
/// file only when it is a live primary file not awaiting review.
async fn load_title_episode_shapes(
    datastore: &StoreDatastore,
    title_ids: &[String],
    today: chrono::NaiveDate,
) -> AppResult<Vec<(String, scryer_application::TitleEpisodeShape)>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let dialect = title_catalog_dialect_for_datastore(datastore);
    let today = today.format("%Y-%m-%d").to_string();
    // Today is bound twice per statement, ahead of the ids.
    let (ids, per_statement) = id_list_statements(
        title_ids,
        1,
        2,
        max_binds(&datastore.read_exec()),
        TITLE_ID_LIST_BIND_CHUNK,
    );
    let season_number = match dialect {
        TitleCatalogSqlDialect::Sqlite => {
            "CASE WHEN trim(e.season_number) <> ''
                  AND trim(e.season_number) NOT GLOB '*[^0-9]*'
                 THEN CAST(trim(e.season_number) AS INTEGER) END"
        }
        TitleCatalogSqlDialect::Postgres => {
            "CASE WHEN trim(e.season_number) ~ '^[0-9]+$'
                 THEN CAST(trim(e.season_number) AS BIGINT) END"
        }
    };
    let monitored = title_catalog_bool_column_is_true(dialect, "e.monitored");
    let live_file = title_catalog_live_media_file_predicate(dialect, "mf");
    let aired = episode_aired_by_sql("e", "{}");
    let mut shapes = Vec::new();
    for chunk in ids.chunks(per_statement) {
        let placeholders = std::iter::repeat_n("{}", chunk.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT episode.title_id,
                    COUNT(DISTINCT episode.collection_id) AS season_count,
                    COALESCE(SUM(episode.aired), 0) AS aired_episode_count,
                    COALESCE(SUM(1 - episode.aired), 0) AS unaired_episode_count,
                    COALESCE(SUM(episode.aired * episode.has_file), 0) AS aired_episode_file_count,
                    COALESCE(SUM(episode.aired * episode.monitored * (1 - episode.has_file)), 0)
                        AS missing_episode_count,
                    MAX(episode.season_number) AS latest_season_number,
                    MAX(CASE WHEN episode.aired = 1 THEN episode.air_day END)
                        AS latest_aired_episode_date,
                    MIN(CASE WHEN episode.upcoming = 1 THEN episode.air_day END)
                        AS next_episode_air_date
               FROM (
                    SELECT e.title_id,
                           e.collection_id,
                           {season_number} AS season_number,
                           CASE WHEN {monitored} THEN 1 ELSE 0 END AS monitored,
                           substr(trim(e.air_date), 1, 10) AS air_day,
                           CASE WHEN {aired} THEN 1 ELSE 0 END AS aired,
                           CASE WHEN trim(COALESCE(e.air_date, '')) <> ''
                                 AND substr(trim(e.air_date), 1, 10) > {{}}
                                THEN 1 ELSE 0 END AS upcoming,
                           CASE WHEN EXISTS (
                                SELECT 1
                                  FROM file_episode_map fem
                                  JOIN media_files mf ON mf.id = fem.file_id
                                 WHERE fem.episode_id = e.id
                                   AND fem.role = 'primary'
                                   AND mf.scan_status <> 'review_required'
                                   AND {live_file}
                           ) THEN 1 ELSE 0 END AS has_file
                      FROM episodes e
                     INNER JOIN collections c ON c.id = e.collection_id
                     WHERE e.title_id IN ({placeholders})
                       AND c.collection_type <> 'specials'
                       AND c.collection_index <> '0'
               ) episode
              GROUP BY episode.title_id"
        );
        let mut args = vec![SqlArg::Text(today.clone()), SqlArg::Text(today.clone())];
        args.extend(chunk.iter().cloned().map(SqlArg::Text));
        let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?;
        for row in &rows {
            shapes.push((
                row.text("title_id")?,
                scryer_application::TitleEpisodeShape {
                    season_count: row.i64("season_count")?,
                    aired_episode_count: row.i64("aired_episode_count")?,
                    unaired_episode_count: row.i64("unaired_episode_count")?,
                    aired_episode_file_count: row.i64("aired_episode_file_count")?,
                    missing_episode_count: row.i64("missing_episode_count")?,
                    latest_season_number: row.opt_i64("latest_season_number")?,
                    latest_aired_episode_date: row.opt_text("latest_aired_episode_date")?,
                    next_episode_air_date: row.opt_text("next_episode_air_date")?,
                },
            ));
        }
    }
    Ok(shapes)
}

async fn load_title_ratings_batch(
    datastore: &StoreDatastore,
    title_ids: &[String],
) -> AppResult<Vec<(String, TitleRatingSummary)>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut by_title_id = load_title_metadata_ratings(datastore.read_exec(), title_ids)
        .await?
        .into_iter()
        .collect::<std::collections::HashMap<_, _>>();

    Ok(title_ids
        .iter()
        .map(|title_id| {
            let summary = by_title_id.remove(title_id).unwrap_or_default();
            (title_id.clone(), summary)
        })
        .collect())
}

fn is_title_external_id_conflict_error(error: &AppError) -> bool {
    matches!(
        error.repository_kind(),
        Some(
            scryer_application::RepositoryErrorKind::UniqueViolation
                | scryer_application::RepositoryErrorKind::TitleExternalIdConflict
        )
    )
}

/// An external id on the title being written that another title in the same
/// library already owns.
struct TitleExternalIdConflict {
    source: String,
    kind: String,
    value: String,
    owner_title_id: String,
    owner_title_name: Option<String>,
}

impl TitleExternalIdConflict {
    fn key(&self) -> String {
        external_id_key(&self.source, &self.kind, &self.value)
    }
}

/// Find the title's external ids that are already projected for a *different*
/// title in the same library.
///
/// This is a pre-check rather than a caught constraint violation on purpose:
/// on Postgres the transaction is aborted once the error fires, so there is no
/// way to keep the rest of the write.
async fn conflicting_title_external_ids_tx(
    tx: &mut SqlTx<'_>,
    title: &Title,
) -> AppResult<Vec<TitleExternalIdConflict>> {
    let external_ids = normalized_external_ids(&title.external_ids);
    if external_ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut args = vec![
        SqlArg::Text(title.library_id.clone()),
        SqlArg::Text(title.id.clone()),
    ];
    let mut predicates = Vec::with_capacity(external_ids.len());
    for (source, kind, value) in &external_ids {
        predicates.push(
            "(external_ids.source = {}
              AND external_ids.external_kind = {}
              AND external_ids.external_id = {})",
        );
        args.push(SqlArg::Text(source.clone()));
        args.push(SqlArg::Text(kind.clone()));
        args.push(SqlArg::Text(value.clone()));
    }

    let sql = format!(
        "SELECT external_ids.source AS source,
                external_ids.external_kind AS external_kind,
                external_ids.external_id AS external_id,
                external_ids.title_id AS owner_title_id,
                titles.name AS owner_title_name
         FROM title_external_ids AS external_ids
         LEFT JOIN titles ON titles.id = external_ids.title_id
         WHERE external_ids.library_id = {{}}
           AND external_ids.title_id <> {{}}
           AND ({})",
        predicates.join(" OR ")
    );

    let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await?;
    rows.into_iter()
        .map(|row| {
            Ok(TitleExternalIdConflict {
                source: row.text("source")?,
                kind: row.text("external_kind")?,
                value: row.text("external_id")?,
                owner_title_id: row.text("owner_title_id")?,
                owner_title_name: row.opt_text("owner_title_name")?,
            })
        })
        .collect()
}

async fn replace_title_external_ids_projection_sql_tx(
    tx: &mut SqlTx<'_>,
    title: &Title,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM title_external_ids WHERE title_id = {}",
        &[SqlArg::Text(title.id.clone())],
    )
    .await?;

    let now = Utc::now();
    for (source, kind, value) in normalized_external_ids(&title.external_ids) {
        let key = external_id_key(&source, &kind, &value);
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO title_external_ids
             (id, title_id, library_id, facet, source, external_kind, external_id, external_key,
              created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text(scryer_domain::Id::new().0),
                SqlArg::Text(title.id.clone()),
                SqlArg::Text(title.library_id.clone()),
                SqlArg::Text(title.facet.as_str().to_string()),
                SqlArg::Text(source),
                SqlArg::Text(kind),
                SqlArg::Text(value),
                SqlArg::Text(key),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }

    Ok(())
}

/// Rewrite one title's projection rows from its current catalog row.
///
/// The projection also carries the cour names the title's numbering bridge
/// holds, so a bridge write has to restate the projection: the resolver reads
/// nothing else. Absent titles are a no-op — a bridge can outlive its title
/// inside one transaction. The external ids are read too: the scene names a
/// series' TVDB id brings are part of the projection.
pub(crate) async fn refresh_title_search_projection_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
) -> AppResult<()> {
    let Some(title) = load_title_tx(tx, title_id, true).await? else {
        return Ok(());
    };
    replace_title_search_projection_sql_tx(tx, &title).await
}

/// Restate the projection of many titles whose own names have not changed,
/// a page at a time. Absent titles are a no-op.
pub(crate) async fn refresh_title_search_projections_tx(
    tx: &mut SqlTx<'_>,
    title_ids: &[String],
) -> AppResult<()> {
    if let Some(sqlite_tx) = tx.sqlite() {
        replace_title_search_projections_tx(sqlite_tx, title_ids).await
    } else if let Some(pg_tx) = tx.postgres() {
        replace_title_search_projections_pg_tx(pg_tx, title_ids).await
    } else {
        Err(AppError::Repository(
            "unsupported transaction backend for title search projection".to_string(),
        ))
    }
}

async fn replace_title_search_projection_sql_tx(
    tx: &mut SqlTx<'_>,
    title: &Title,
) -> AppResult<()> {
    if let Some(sqlite_tx) = tx.sqlite() {
        replace_title_search_projection_tx(sqlite_tx, title).await
    } else if let Some(pg_tx) = tx.postgres() {
        replace_title_search_projection_pg_tx(pg_tx, title).await
    } else {
        Err(AppError::Repository(
            "unsupported transaction backend for title search projection".to_string(),
        ))
    }
}

async fn delete_title_search_projection_sql_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
) -> AppResult<()> {
    if let Some(sqlite_tx) = tx.sqlite() {
        delete_title_search_projection_tx(sqlite_tx, title_id).await
    } else {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "DELETE FROM title_search_terms WHERE title_id = {}",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        Ok(())
    }
}

/// Record `title_ids` with their libraries as titles whose recycle-bin
/// entries housekeeping removes for good. Read from the title rows, so it runs
/// in the deleting transaction before they go: one statement for the ids.
async fn record_title_recycle_purges_tx(
    tx: &mut SqlTx<'_>,
    title_ids: &[String],
    recorded_at: DateTime<Utc>,
) -> AppResult<()> {
    if title_ids.is_empty() {
        return Ok(());
    }
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "INSERT INTO title_recycle_purges (title_id, library_id, recorded_at)
             SELECT id, library_id, {{}} FROM titles WHERE id IN ({})
             ON CONFLICT (title_id) DO NOTHING",
            sql_placeholders(title_ids.len())
        ),
        &std::iter::once(SqlArg::Timestamp(recorded_at))
            .chain(title_ids.iter().cloned().map(SqlArg::Text))
            .collect::<Vec<_>>(),
    )
    .await?;
    Ok(())
}

/// End, as cancelled with `OPTICAL_TITLE_DELETED`, every disc title still to
/// copy or copying for an import of the titles `ids`: those an optical
/// import read for them, and those a copy job of theirs runs. One statement
/// per bind-limit chunk.
async fn end_disc_titles_of_titles_tx(
    tx: &mut SqlTx<'_>,
    ids: &[String],
    at: DateTime<Utc>,
) -> AppResult<()> {
    // Each id binds twice, beside two other binds: a list the caller's
    // statements fit in one may need two here.
    let per_statement = (max_binds(&SqlExec::Tx(tx)).saturating_sub(2) / 2).max(1);
    for chunk in ids.chunks(per_statement) {
        end_disc_titles_of_title_chunk_tx(tx, chunk, at).await?;
    }
    Ok(())
}

async fn end_disc_titles_of_title_chunk_tx(
    tx: &mut SqlTx<'_>,
    ids: &[String],
    at: DateTime<Utc>,
) -> AppResult<()> {
    let placeholders = sql_placeholders(ids.len());
    let mut args = vec![
        SqlArg::Text(
            scryer_application::optical::refusal::OpticalReason::TitleDeleted
                .code()
                .to_string(),
        ),
        SqlArg::Timestamp(at),
    ];
    args.extend(ids.iter().cloned().map(SqlArg::Text));
    args.extend(ids.iter().cloned().map(SqlArg::Text));
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "UPDATE disc_import_titles SET state = 'cancelled', reason_code = {{}}, updated_at = {{}}
             WHERE state IN ('pending', 'running')
               AND import_id IN (
                 SELECT import_id FROM optical_imports
                  WHERE title_id IN ({placeholders}) AND import_id IS NOT NULL
                 UNION
                 SELECT import_id FROM transcode_jobs
                  WHERE title_id IN ({placeholders}) AND import_id IS NOT NULL
               )"
        ),
        &args,
    )
    .await?;
    Ok(())
}

async fn delete_indexer_search_learning_for_title_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM indexer_search_learning WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod catalog_condition_tests;
pub mod catalog_conditions;
#[cfg(test)]
mod catalog_presence_tests;
#[cfg(test)]
mod disc_title_delete_tests;
#[cfg(test)]
mod external_id_presence_tests;
pub(crate) mod settings_rows;

#[cfg(test)]
mod catalog_order_tests;
#[cfg(test)]
mod catalog_sort_scope_tests;
#[cfg(test)]
mod production_company_tests;
#[cfg(test)]
mod release_day_tests;
#[cfg(test)]
mod search_lane_tests;
#[cfg(test)]
mod unreadable_facet_tests;
#[cfg(test)]
mod wanted_list_tests;

/// One title's SMG artworks and SMG's own pick of each kind.
struct TitleArtworkSet<'a> {
    title_id: &'a str,
    listings: &'a [scryer_application::TitleArtworkListing],
    poster_url: Option<&'a str>,
    background_url: Option<&'a str>,
}

/// Store each title's artworks and decide both of its addresses from them,
/// SMG's pick standing in for a title the gateway lists none of a kind for.
/// Returns how many titles had an address changed.
async fn replace_and_resolve_title_artworks_tx(
    tx: &mut SqlTx<'_>,
    sets: &[TitleArtworkSet<'_>],
) -> AppResult<u64> {
    use crate::media::images::title_artwork_store::{
        TitleArtworkReplacement, TitleArtworkResolveRequest, replace_title_artworks_tx,
        resolve_title_artwork_tx,
    };
    let replacements = sets
        .iter()
        .map(|set| TitleArtworkReplacement {
            title_id: set.title_id,
            listings: set.listings,
        })
        .collect::<Vec<_>>();
    replace_title_artworks_tx(tx, &replacements).await?;
    let requests = sets
        .iter()
        .flat_map(|set| {
            [
                TitleArtworkResolveRequest {
                    title_id: set.title_id,
                    kind: scryer_application::TitleImageKind::Poster,
                    fallback: set.poster_url,
                },
                TitleArtworkResolveRequest {
                    title_id: set.title_id,
                    kind: scryer_application::TitleImageKind::Fanart,
                    fallback: set.background_url,
                },
            ]
        })
        .collect::<Vec<_>>();
    let changed = resolve_title_artwork_tx(tx, &requests)
        .await?
        .into_iter()
        .filter(|(_, resolution)| resolution.changed)
        .map(|(title_id, _)| title_id)
        .collect::<std::collections::HashSet<_>>();
    Ok(changed.len() as u64)
}

#[cfg(test)]
mod affinity_revision_tests;
#[cfg(test)]
mod folder_write_tests;
#[cfg(test)]
mod owned_probe_tests;
#[cfg(test)]
mod profile_choice_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    use scryer_domain::CanonicalMediaTag;
    use sqlx::sqlite::SqlitePoolOptions;

    /// The compiler cannot see a value list that fell out of step with its
    /// columns, and every title insert fails when it does.
    #[test]
    fn a_title_write_binds_one_value_per_column() {
        let title = catalog_order_tests::fixture_title("title-heron", "Heron Lane", None);
        let binds = title_write_args(&title, None, 0).len();
        for sql in [TITLE_INSERT_SQL, TITLE_UPSERT_SQL] {
            let (columns, rest) = sql
                .split_once('(')
                .and_then(|(_, list)| list.split_once(") VALUES ("))
                .expect("an insert names its columns");
            let values = rest.split_once(')').expect("the values end").0;
            assert_eq!(columns.split(',').count(), binds);
            assert_eq!(values.matches("{}").count(), binds);
        }
    }

    #[test]
    fn catalog_projection_omits_columns_without_changing_filters_or_sorting() {
        let full = TitleListProjection::default();
        let narrow = TitleListProjection {
            include_external_ids: false,
            row: scryer_application::TitleRowProjection {
                overview: false,
                aliases: false,
                tagged_aliases: false,
                poster: false,
                background: false,
                movie_release_dates: false,
                ..Default::default()
            },
            ..full
        };
        for dialect in [
            TitleCatalogSqlDialect::Sqlite,
            TitleCatalogSqlDialect::Postgres,
        ] {
            let build = |projection| {
                build_title_catalog_page_sql(
                    Some(MediaFacet::Movie),
                    &["visible-library".to_owned()],
                    None,
                    &TitleCatalogFilter::default(),
                    TitleCatalogSort::default(),
                    301,
                    600,
                    dialect,
                    projection,
                )
            };
            let (full_sql, full_args) = build(full);
            let (narrow_sql, narrow_args) = build(narrow);
            // A page never reads the child-row lists as sorted columns.
            assert!(!full_sql.contains("_lists"), "{full_sql}");
            let (selected, narrow_tail) = narrow_sql.split_once(" FROM titles").unwrap();
            assert_eq!(narrow_tail, full_sql.split_once(" FROM titles").unwrap().1);
            assert_eq!(full_args.len(), narrow_args.len());
            for column in [
                "overview",
                "aliases",
                "tagged_aliases_json",
                "poster_url",
                "poster_local_path",
                "background_url",
                "background_local_path",
                "external_ids",
                "movie_release_dates_json",
            ] {
                assert!(
                    !selected
                        .split([',', ' '])
                        .any(|selected| selected == column),
                    "{column}"
                );
            }
            for column in TITLE_COLUMNS.split(',').map(str::trim) {
                assert!(
                    title_column_selected(column, full),
                    "full reads preserve {column}"
                );
            }
        }
    }

    /// A conversion plan names the entries it drops by their legacy prefix.
    /// Labels, one an operator named `root-folder:...` included, all stay.
    #[test]
    fn a_facet_conversion_drops_the_named_entries_and_keeps_every_label() {
        let mut title = catalog_order_tests::fixture_title("title-ember", "Emberfall", None);
        title.tags = vec![
            "cinder".to_owned(),
            "root-folder:north".to_owned(),
            "ember".to_owned(),
        ];
        title.options.monitor_type = Some(scryer_domain::MonitorType::Pilot);
        title.anime_facts.mal_score = Some(8.25);

        drop_title_values_by_legacy_prefix(
            &mut title,
            &[
                "scryer:mal-score:".to_owned(),
                "scryer:monitor-type:".to_owned(),
            ],
        );

        assert_eq!(title.tags, vec!["cinder", "root-folder:north", "ember"]);
        assert_eq!(title.options, scryer_domain::TitleOptions::default());
        assert_eq!(title.anime_facts, scryer_domain::AnimeFacts::default());
    }

    #[test]
    fn external_id_merge_preserves_all_incoming_provider_identities() {
        let tvdb = ExternalId::with_kind("tvdb", "series", "4242");
        let series = ExternalId::with_kind("tmdb", "series", "136315");
        let movie = ExternalId::with_kind("tmdb", "movie", "9001");
        let another_movie = ExternalId::with_kind("tmdb", "movie", "9002");
        let mut stored = vec![tvdb.clone(), ExternalId::new("tmdb", "obsolete")];
        let incoming = vec![
            series.clone(),
            movie.clone(),
            another_movie.clone(),
            series.clone(),
        ];

        merge_title_external_ids(&mut stored, incoming.clone());
        assert_eq!(stored, vec![tvdb, series, movie, another_movie]);
        let first = stored.clone();
        merge_title_external_ids(&mut stored, incoming);
        assert_eq!(stored, first, "repeated hydration must be idempotent");
        merge_title_external_ids(&mut stored, vec![]);
        assert_eq!(stored, first, "absent metadata must preserve stored ids");
    }

    #[tokio::test]
    async fn external_id_lookup_in_facet_respects_the_id_kind() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
            &pool, None, true,
        )
        .await
        .expect("fresh migrations should apply");
        let datastore = StoreDatastore::sqlite(pool, Arc::new(tokio::sync::Mutex::new(())));
        let run = |sql: &'static str, args: Vec<SqlArg>| {
            let datastore = datastore.clone();
            async move {
                SqlRuntime::execute_write(&datastore, "kind_lookup_fixture", sql, args)
                    .await
                    .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
            }
        };
        run(
            "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
             VALUES ('library-kind', 'anime', 'Kind', 'kind', 0, '2026-01-01T00:00:00Z',
                     '2026-01-01T00:00:00Z')",
            vec![],
        )
        .await;
        for (title_id, kind) in [
            ("a-fixture-feature", "movie"),
            ("b-fixture-show", "tv"),
            ("c-fixture-legacy", ""),
        ] {
            run(
                "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                     external_ids, created_at, library_id, root_folder_id)
                 VALUES ({}, {}, {}, 'anime', 1, 'active', '[]', '[]', '2026-01-01T00:00:00Z',
                         'library-kind', 'root-kind')",
                vec![
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(title_id.to_string()),
                ],
            )
            .await;
            let value = if kind.is_empty() { "9090" } else { "7070" };
            run(
                "INSERT INTO title_external_ids
                    (id, title_id, source, external_id, created_at, facet, library_id,
                     external_kind)
                 VALUES ({}, {}, 'tmdb', {}, '2026-01-01T00:00:00Z', 'anime', 'library-kind', {})",
                vec![
                    SqlArg::Text(format!("ext-{title_id}")),
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(value.to_string()),
                    SqlArg::Text(kind.to_string()),
                ],
            )
            .await;
        }
        let store = TitleStore::new(datastore);
        let found = |id: ExternalId| {
            let store = &store;
            async move {
                store
                    .find_by_external_id_in_facet(MediaFacet::Anime, &id)
                    .await
                    .unwrap()
                    .map(|title| title.id)
            }
        };

        assert_eq!(
            found(ExternalId::with_kind("tmdb", "tv", "7070"))
                .await
                .as_deref(),
            Some("b-fixture-show")
        );
        assert_eq!(
            found(ExternalId::with_kind("tmdb", "movie", "7070"))
                .await
                .as_deref(),
            Some("a-fixture-feature")
        );
        assert_eq!(
            found(ExternalId::with_kind("tmdb", "collection", "7070")).await,
            None
        );
        // An id without a kind matches whatever kind is stored.
        assert_eq!(
            found(ExternalId::new("tmdb", "7070")).await.as_deref(),
            Some("a-fixture-feature")
        );
        // A stored id without a kind matches a kinded lookup.
        assert_eq!(
            found(ExternalId::with_kind("tmdb", "tv", "9090"))
                .await
                .as_deref(),
            Some("c-fixture-legacy")
        );
    }

    #[tokio::test]
    async fn external_id_lookup_ignores_id_case_across_libraries_through_its_index() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
            &pool, None, true,
        )
        .await
        .expect("fresh migrations should apply");
        let datastore = StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(())));
        let run = |sql: &'static str, args: Vec<SqlArg>| {
            let datastore = datastore.clone();
            async move {
                SqlRuntime::execute_write(&datastore, "external_id_lookup_fixture", sql, args)
                    .await
                    .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
            }
        };
        for library_id in ["library-first", "library-second"] {
            run(
                "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
                 VALUES ({}, 'movie', {}, {}, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                vec![
                    SqlArg::Text(library_id.to_string()),
                    SqlArg::Text(library_id.to_string()),
                    SqlArg::Text(library_id.to_string()),
                ],
            )
            .await;
        }
        // The same IMDb id stored in two cases in two libraries, and a TVDB
        // id that shares its digits.
        for (title_id, library_id, source, value) in [
            ("fixture-upper", "library-first", "imdb", "TT0004242"),
            ("fixture-lower", "library-second", "imdb", "tt0004242"),
            ("fixture-other", "library-first", "tvdb", "0004242"),
        ] {
            run(
                "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                     external_ids, created_at, library_id, root_folder_id)
                 VALUES ({}, {}, {}, 'movie', 1, 'active', '[]', '[]', '2026-01-01T00:00:00Z',
                         {}, 'root-fixture')",
                vec![
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(library_id.to_string()),
                ],
            )
            .await;
            run(
                "INSERT INTO title_external_ids
                    (id, title_id, source, external_id, created_at, facet, library_id,
                     external_kind)
                 VALUES ({}, {}, {}, {}, '2026-01-01T00:00:00Z', 'movie', {}, 'movie')",
                vec![
                    SqlArg::Text(format!("ext-{title_id}")),
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(source.to_string()),
                    SqlArg::Text(value.to_string()),
                    SqlArg::Text(library_id.to_string()),
                ],
            )
            .await;
        }
        let store = TitleStore::new(datastore);
        let found = |source: &'static str, value: &'static str| {
            let store = &store;
            async move {
                let mut ids = store
                    .find_titles_by_external_id(source, value)
                    .await
                    .unwrap()
                    .into_iter()
                    .map(|title| title.id)
                    .collect::<Vec<_>>();
                ids.sort();
                ids
            }
        };

        let both = vec!["fixture-lower".to_string(), "fixture-upper".to_string()];
        assert_eq!(found("imdb", "tt0004242").await, both);
        assert_eq!(found("IMDb", " Tt0004242 ").await, both);
        assert_eq!(found("tvdb", "0004242").await, vec!["fixture-other"]);
        assert!(found("imdb", "0004242").await.is_empty());
        assert!(found("imdb", "  ").await.is_empty());

        // The store's own statement, with SQLite's placeholders bound in.
        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {}",
            FIND_TITLES_BY_EXTERNAL_ID_SQL.replace("{}", "?")
        )))
        .bind("imdb")
        .bind("tt0004242")
        .fetch_all(&pool)
        .await
        .expect("query plan should load");
        let plan = plan.into_iter().map(|row| row.3).collect::<Vec<_>>();
        assert!(
            plan.iter().any(|detail| detail.contains(
                "SEARCH title_external_ids USING INDEX idx_title_external_ids_source_value_nocase"
            )),
            "the external id lookup should search its index: {plan:?}"
        );
        assert!(
            !plan
                .iter()
                .any(|detail| detail.contains("SCAN title_external_ids")),
            "the external id lookup must not scan the table: {plan:?}"
        );
    }

    #[tokio::test]
    async fn discovery_context_projection_reads_only_identity_and_genres() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        // Omit presentation columns and provenance tables: touching either must fail.
        sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT, name TEXT, facet TEXT, external_ids TEXT, created_at TEXT)").execute(&pool).await.unwrap();
        sqlx::query("CREATE TABLE title_metadata_tags (title_id TEXT, category TEXT, name TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(r#"INSERT INTO titles VALUES ('a', NULL, 'A', 'movie', '[{"source":"tmdb","value":"10"}]', '2026-01-02T03:04:05Z'), ('b', 'alternate', 'B', 'anime', '[]', '2026-02-03T04:05:06Z')"#).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO title_metadata_tags VALUES ('a', 'GENRE', 'Animation'), ('a', 'genre', 'Drama'), ('a', 'theme', 'Mystery')").execute(&pool).await.unwrap();
        let store = TitleStore::new(StoreDatastore::sqlite(
            pool,
            Arc::new(tokio::sync::Mutex::new(())),
        ));
        let mut rows = store.list_discovery_context_titles().await.unwrap();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].library_id,
            scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
        );
        assert_eq!(rows[0].external_ids[0].value, "10");
        rows[0].genres.sort();
        assert_eq!(rows[0].genres, ["Animation", "Drama"]);
        assert_eq!(rows[1].library_id, "alternate");
        assert!(rows[1].genres.is_empty());
        assert!(rows[1].external_ids.is_empty());
        assert_eq!(rows[0].created_at.to_rfc3339(), "2026-01-02T03:04:05+00:00");
        assert_eq!(rows[1].created_at.to_rfc3339(), "2026-02-03T04:05:06+00:00");
    }

    #[tokio::test]
    async fn discovery_affinity_projection_preserves_scope_and_empty_submission_fallback() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        // Presentation columns are intentionally absent: full-title hydration must fail.
        sqlx::raw_sql("
            CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT, facet TEXT, language TEXT, country TEXT);
            CREATE TABLE discovery_submitted_subjects (run_id TEXT, title_id TEXT, library_id TEXT);
            CREATE TABLE title_metadata_tags (title_id TEXT, tag_key TEXT, category TEXT, name TEXT,
                confidence REAL, affinity_signals_json TEXT, is_adult INTEGER, is_spoiler INTEGER, sort_index INTEGER);
            CREATE TABLE title_metadata_tag_sources (title_id TEXT, tag_key TEXT, source TEXT, sort_index INTEGER);
            CREATE TABLE title_metadata_tag_source_keys (title_id TEXT, tag_key TEXT, source_tag_key TEXT, sort_index INTEGER);
            INSERT INTO titles (id, library_id, facet) VALUES ('a','visible','movie'), ('b','visible','anime'), ('c','private','movie');
            INSERT INTO discovery_submitted_subjects VALUES ('run','b','visible'), ('run','b','visible'), ('run','c','private');
            INSERT INTO title_metadata_tags VALUES ('b','canonical:genre:animation','genre','Animation',0.9,'[]',0,0,0);
            INSERT INTO title_metadata_tag_sources VALUES ('b','canonical:genre:animation','provider',0);
        ").execute(&pool).await.unwrap();
        let store = TitleStore::new(StoreDatastore::sqlite(
            pool.clone(),
            Arc::new(tokio::sync::Mutex::new(())),
        ));
        let libraries = vec!["visible".to_string()];
        let rows = store
            .list_discovery_affinity_titles(&libraries, Some("run"), &[])
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "b");
        assert_eq!(rows[0].facet, MediaFacet::Anime);
        assert_eq!(rows[0].canonical_tags[0].sources, ["provider"]);
        let fallback = store
            .list_discovery_affinity_titles(&libraries, Some("missing"), &[])
            .await
            .unwrap();
        assert_eq!(
            fallback
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b"]
        );
        sqlx::query(
            "UPDATE discovery_submitted_subjects SET library_id = 'private' WHERE title_id = 'b'",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(
            store
                .list_discovery_affinity_titles(&libraries, Some("run"), &[])
                .await
                .unwrap()
                .len(),
            2
        );
        assert!(
            store
                .list_discovery_affinity_titles(&[], Some("run"), &[])
                .await
                .unwrap()
                .is_empty()
        );
    }

    /// The single joined statement the affinity read used before its tags were
    /// split out, decoded the way it was decoded then.
    async fn joined_reference_affinity_titles(
        datastore: &StoreDatastore,
        library_ids: &[String],
        run_id: Option<&str>,
    ) -> Vec<(String, MediaFacet, Vec<CanonicalMediaTag>)> {
        let libraries = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let mut args = library_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        args.push(SqlArg::OptText(run_id.map(str::to_owned)));
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        let sql = format!(
            "WITH scoped AS (SELECT id, facet FROM titles WHERE library_id IN ({libraries})),
             submitted AS (SELECT DISTINCT t.id, t.facet FROM scoped t
                 JOIN discovery_submitted_subjects s ON s.title_id = t.id
                 WHERE s.run_id = {{}} AND s.library_id IN ({libraries})),
             selected AS (SELECT * FROM submitted UNION ALL
                 SELECT * FROM scoped WHERE NOT EXISTS (SELECT 1 FROM submitted))
             SELECT s.id, s.facet, t.title_id AS owner_id, t.tag_key, t.category, t.name,
                 t.confidence, t.affinity_signals_json, t.is_adult, t.is_spoiler,
                 ts.source, tk.source_tag_key
             FROM selected s LEFT JOIN title_metadata_tags t ON t.title_id = s.id
                 AND LOWER(t.category) IN ('genre', 'theme')
             LEFT JOIN title_metadata_tag_sources ts ON ts.title_id = t.title_id AND ts.tag_key = t.tag_key
             LEFT JOIN title_metadata_tag_source_keys tk ON tk.title_id = t.title_id AND tk.tag_key = t.tag_key
             ORDER BY s.id, t.sort_index, t.category, t.name,
                 ts.sort_index, ts.source, tk.sort_index, tk.source_tag_key"
        );
        let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args)
            .await
            .unwrap();
        let mut identities = BTreeMap::new();
        let mut tag_rows = Vec::new();
        for row in &rows {
            identities
                .entry(row.text("id").unwrap())
                .or_insert(row.text("facet").unwrap());
            if row.opt_text("tag_key").unwrap().is_some() {
                tag_rows.push(row);
            }
        }
        let mut tags = crate::media::canonical_tags::rows_to_tags_by_owner(tag_rows).unwrap();
        identities
            .into_iter()
            .map(|(id, facet)| {
                let canonical_tags = tags.remove(&id).unwrap_or_default();
                (id, MediaFacet::from_stored(&facet).unwrap(), canonical_tags)
            })
            .collect()
    }

    /// The batched genre read returns each title's genre names in tag order,
    /// an empty list for a title with none, and reads past one id chunk.
    #[tokio::test]
    async fn title_genres_are_read_in_one_batch_per_chunk() {
        let (datastore, pool) = metadata_tag_store(&[("title", "title_id")]).await;
        let tags = "title_metadata_tags";
        insert_tag_row(&pool, tags, &["emberfall", "drama", "Genre", "Drama"], 1).await;
        insert_tag_row(&pool, tags, &["emberfall", "action", "genre", "Action"], 0).await;
        insert_tag_row(&pool, tags, &["emberfall", "heist", "theme", "Heist"], 0).await;
        insert_tag_row(&pool, tags, &["ashgrove", "studio", "studio", "Studio"], 0).await;
        let mut ids = vec!["emberfall".to_string(), "ashgrove".to_string()];
        ids.extend((0..2_100).map(|index| format!("fixture-title-{index}")));
        insert_tag_row(
            &pool,
            tags,
            &["fixture-title-2099", "mystery", "genre", "Mystery"],
            0,
        )
        .await;

        let store = TitleStore::new(datastore);
        let genres: std::collections::HashMap<_, _> = store
            .list_title_genres(&ids)
            .await
            .expect("genres load")
            .into_iter()
            .collect();

        assert_eq!(genres.len(), ids.len());
        assert_eq!(
            genres["emberfall"],
            vec!["Action".to_string(), "Drama".to_string()]
        );
        assert!(genres["ashgrove"].is_empty());
        assert_eq!(genres["fixture-title-2099"], vec!["Mystery".to_string()]);
    }

    /// The content-signal read returns each found title's facet, tags,
    /// external ids and genre tags only, leaves out ids it does not find,
    /// and reads past one id chunk. A genre tag is one whose key is a
    /// canonical genre key, in any ASCII case and whatever its category.
    #[tokio::test]
    async fn title_content_signals_carry_only_what_classifies_a_title() {
        let (datastore, pool) = metadata_tag_store(&[("title", "title_id")]).await;
        sqlx::raw_sql(
            "CREATE TABLE titles (id TEXT PRIMARY KEY, facet TEXT, external_ids TEXT);
             CREATE TABLE title_tag_definitions (id TEXT PRIMARY KEY, label TEXT NOT NULL UNIQUE);
             CREATE TABLE title_tags (title_id TEXT, tag_id TEXT, position INTEGER,
                                      PRIMARY KEY (title_id, tag_id));
             CREATE VIEW title_label_lists AS
                 SELECT owner.id AS title_id,
                        (SELECT json_group_array(title_tag_definitions.label ORDER BY title_tags.position)
                           FROM title_tags
                           JOIN title_tag_definitions ON title_tag_definitions.id = title_tags.tag_id
                          WHERE title_tags.title_id = owner.id) AS labels
                   FROM titles AS owner;
             INSERT INTO titles VALUES
                 ('emberfall', 'series', '[{\"source\":\"anidb\",\"value\":\"4242\"}]'),
                 ('ashgrove', 'movie', NULL);
             INSERT INTO title_tag_definitions VALUES ('tag-anime-hd', 'anime-hd');
             INSERT INTO title_tags VALUES ('emberfall', 'tag-anime-hd', 0);",
        )
        .execute(&pool)
        .await
        .unwrap();
        let tags = "title_metadata_tags";
        insert_tag_row(
            &pool,
            tags,
            &[
                "emberfall",
                "canonical:genre:animation",
                "genre",
                "Animation",
            ],
            0,
        )
        .await;
        insert_tag_row(
            &pool,
            tags,
            &["emberfall", "canonical:theme:heist", "theme", "Heist"],
            0,
        )
        .await;
        // A genre key filed under another category is kept; a genre category
        // on a key that is not a genre key is not.
        insert_tag_row(
            &pool,
            tags,
            &["emberfall", "CANONICAL:GENRE:ANIME", "keyword", "Anime"],
            1,
        )
        .await;
        insert_tag_row(
            &pool,
            tags,
            &["emberfall", "canonical:keyword:mecha", "genre", "Mecha"],
            2,
        )
        .await;
        let mut ids = vec!["emberfall".to_string(), "ashgrove".to_string()];
        ids.extend((0..2_100).map(|index| format!("fixture-missing-{index}")));

        let store = TitleStore::new(datastore);
        let mut signals = store
            .list_title_content_signals(&ids)
            .await
            .expect("content signals load");
        signals.sort_by(|a, b| a.title_id.cmp(&b.title_id));

        assert_eq!(signals.len(), 2);
        let ashgrove = &signals[0];
        assert_eq!(ashgrove.title_id, "ashgrove");
        assert_eq!(ashgrove.facet, MediaFacet::Movie);
        assert!(ashgrove.tags.is_empty());
        assert!(ashgrove.external_ids.is_empty());
        assert!(ashgrove.genre_tags.is_empty());
        let emberfall = &signals[1];
        assert_eq!(emberfall.title_id, "emberfall");
        assert_eq!(emberfall.facet, MediaFacet::Series);
        assert_eq!(emberfall.tags, vec!["anime-hd".to_string()]);
        assert_eq!(emberfall.external_ids.len(), 1);
        assert_eq!(emberfall.external_ids[0].source, "anidb");
        assert_eq!(emberfall.external_ids[0].value, "4242");
        assert_eq!(
            emberfall
                .genre_tags
                .iter()
                .map(|tag| (tag.key.as_str(), tag.category.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("canonical:genre:animation", "genre"),
                ("CANONICAL:GENRE:ANIME", "keyword"),
            ]
        );

        // The genre read finds each title's tags through the table's
        // (title_id, tag_key) key and filters those few rows by key; it never
        // scans the table.
        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {}",
            crate::media::canonical_tags::title_tags_with_key_prefix_sql(2).replace("{}", "?")
        )))
        .bind("emberfall")
        .bind("ashgrove")
        .bind("canonical:genre:%")
        .fetch_all(&pool)
        .await
        .expect("query plan should load");
        let plan = plan.into_iter().map(|row| row.3).collect::<Vec<_>>();
        assert!(
            plan.iter()
                .any(|detail| detail.starts_with("SEARCH t USING INDEX")
                    && detail.contains("title_id=?")),
            "the genre read should search the tag key by title: {plan:?}"
        );
        assert!(
            !plan.iter().any(|detail| detail.starts_with("SCAN t")),
            "the genre read must not scan the tag table: {plan:?}"
        );
    }

    #[tokio::test]
    async fn discovery_affinity_split_tag_read_matches_the_joined_read() {
        let (datastore, pool) = metadata_tag_store(&[("title", "title_id")]).await;
        sqlx::raw_sql(
            "CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT, facet TEXT, language TEXT, country TEXT);
             CREATE TABLE discovery_submitted_subjects (run_id TEXT, title_id TEXT, library_id TEXT);
             INSERT INTO titles (id, library_id, facet) VALUES ('emberfall','visible','movie'), ('cinderwake','visible','anime'),
                 ('ashgrove','visible','series'), ('ashgrove-private','private','movie');
             INSERT INTO discovery_submitted_subjects VALUES ('run','emberfall','visible'),
                 ('run','cinderwake','visible'), ('run','cinderwake','visible'),
                 ('run','ashgrove-private','private');",
        )
        .execute(&pool)
        .await
        .unwrap();
        let tags = "title_metadata_tags";
        let sources = "title_metadata_tag_sources";
        let keys = "title_metadata_tag_source_keys";
        // Mixed-case categories pass, a padded one and other categories do not;
        // sources and keys multiply in the joined read and carry ties, padding
        // and blanks.
        insert_tag_row(&pool, tags, &["emberfall", "drama", "Genre", "Drama"], 2).await;
        insert_tag_row(&pool, tags, &["emberfall", "heist", "THEME", "Heist"], 0).await;
        insert_tag_row(&pool, tags, &["emberfall", "padded", " genre", "Padded"], 1).await;
        insert_tag_row(&pool, tags, &["emberfall", "studio", "studio", "Studio"], 1).await;
        insert_tag_row(&pool, tags, &["emberfall", "action", "genre", "Action"], 2).await;
        insert_tag_row(&pool, sources, &["emberfall", "drama", "tmdb"], 1).await;
        insert_tag_row(&pool, sources, &["emberfall", "drama", "anilist"], 0).await;
        insert_tag_row(&pool, sources, &["emberfall", "drama", " tmdb "], 2).await;
        insert_tag_row(&pool, sources, &["emberfall", "drama", " "], 3).await;
        insert_tag_row(&pool, sources, &["emberfall", "padded", "tmdb"], 0).await;
        insert_tag_row(&pool, sources, &["emberfall", "studio", "tmdb"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "drama", "kb"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "drama", "ka"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "heist", "kh"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "studio", "ks"], 0).await;
        insert_tag_row(
            &pool,
            tags,
            &["cinderwake", "mystery", "theme", "Mystery"],
            0,
        )
        .await;
        // Ashgrove has only a tag outside the categories.
        insert_tag_row(&pool, tags, &["ashgrove", "studio", "studio", "Studio"], 0).await;
        insert_tag_row(
            &pool,
            tags,
            &["ashgrove-private", "drama", "genre", "Drama"],
            0,
        )
        .await;

        let visible = vec!["visible".to_string()];
        let both = vec!["visible".to_string(), "private".to_string()];
        let store = TitleStore::new(datastore.clone());
        for (libraries, run_id) in [
            (&visible, Some("run")),
            (&visible, Some("missing")),
            (&visible, None),
            (&both, Some("run")),
            (&both, Some("missing")),
        ] {
            let loaded = store
                .list_discovery_affinity_titles(libraries, run_id, &[])
                .await
                .unwrap()
                .into_iter()
                .map(|title| (title.id, title.facet, title.canonical_tags))
                .collect::<Vec<_>>();
            let reference = joined_reference_affinity_titles(&datastore, libraries, run_id).await;
            assert!(!loaded.is_empty());
            assert_eq!(loaded, reference, "{libraries:?} {run_id:?}");
        }
        let emberfall = store
            .list_discovery_affinity_titles(&visible, Some("run"), &[])
            .await
            .unwrap()
            .into_iter()
            .find(|title| title.id == "emberfall")
            .unwrap();
        assert_eq!(
            emberfall.canonical_tags,
            vec![
                expected_tag("heist", "THEME", "Heist", &[], &["kh"]),
                expected_tag(
                    "drama",
                    "Genre",
                    "Drama",
                    &["anilist", "tmdb"],
                    &["ka", "kb"]
                ),
                expected_tag("action", "genre", "Action", &[], &[]),
            ]
        );
    }

    /// The affinity read as it was when its tag reads bound the selected ids,
    /// in chunks of owner ids.
    async fn id_list_reference_affinity_titles(
        datastore: &StoreDatastore,
        library_ids: &[String],
        run_id: Option<&str>,
    ) -> Vec<(String, MediaFacet, Vec<CanonicalMediaTag>)> {
        let libraries = std::iter::repeat_n("{}", library_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let mut args = library_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        args.push(SqlArg::OptText(run_id.map(str::to_owned)));
        args.extend(library_ids.iter().cloned().map(SqlArg::Text));
        let sql = format!(
            "WITH scoped AS (SELECT id, facet FROM titles WHERE library_id IN ({libraries})),
             submitted AS (SELECT DISTINCT t.id, t.facet FROM scoped t
                 JOIN discovery_submitted_subjects s ON s.title_id = t.id
                 WHERE s.run_id = {{}} AND s.library_id IN ({libraries})),
             selected AS (SELECT * FROM submitted UNION ALL
                 SELECT * FROM scoped WHERE NOT EXISTS (SELECT 1 FROM submitted))
             SELECT s.id, s.facet FROM selected s"
        );
        let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args)
            .await
            .unwrap();
        let mut identities = BTreeMap::new();
        for row in &rows {
            identities
                .entry(row.text("id").unwrap())
                .or_insert(row.text("facet").unwrap());
        }
        let ids = identities.keys().cloned().collect::<Vec<_>>();
        let mut tags =
            crate::media::canonical_tags::load_title_metadata_tags_in_lowered_categories(
                datastore.read_exec(),
                &ids,
                &["genre", "theme"],
            )
            .await
            .unwrap();
        identities
            .into_iter()
            .map(|(id, facet)| {
                let canonical_tags = tags.remove(&id).unwrap_or_default();
                (id, MediaFacet::from_stored(&facet).unwrap(), canonical_tags)
            })
            .collect()
    }

    #[tokio::test]
    async fn discovery_affinity_selection_tag_read_matches_the_id_list_read() {
        let (datastore, pool) = metadata_tag_store(&[("title", "title_id")]).await;
        // 1,950 titles: every fifth in the private library, every seventh
        // without tags. The run submits about 1,200 visible titles (some twice)
        // and a few private ones, so every selection spans several id chunks.
        sqlx::raw_sql(
            "CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT, facet TEXT, language TEXT, country TEXT);
             CREATE TABLE discovery_submitted_subjects (run_id TEXT, title_id TEXT, library_id TEXT);
             INSERT INTO titles (id, library_id, facet)
                 WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1950)
                 SELECT printf('emberfall-%04d', i),
                        CASE WHEN i % 5 = 0 THEN 'private' ELSE 'visible' END,
                        CASE i % 3 WHEN 0 THEN 'movie' WHEN 1 THEN 'series' ELSE 'anime' END
                 FROM n;
             INSERT INTO discovery_submitted_subjects (run_id, title_id, library_id)
                 SELECT 'run', id, library_id FROM titles
                 WHERE CAST(substr(id, 11) AS INTEGER) <= 1500
                   AND (library_id = 'visible' OR CAST(substr(id, 11) AS INTEGER) % 50 = 0);
             INSERT INTO discovery_submitted_subjects (run_id, title_id, library_id)
                 SELECT 'run', id, library_id FROM titles
                 WHERE CAST(substr(id, 11) AS INTEGER) % 11 = 0 AND library_id = 'visible';
             CREATE TABLE tagged AS
                 SELECT id, CAST(substr(id, 11) AS INTEGER) AS i FROM titles
                 WHERE CAST(substr(id, 11) AS INTEGER) % 7 <> 0;
             INSERT INTO title_metadata_tags (title_id, tag_key, category, name, sort_index)
                 SELECT id, 'drama',
                        CASE i % 4 WHEN 0 THEN 'Genre' WHEN 1 THEN 'genre' WHEN 2 THEN 'THEME' ELSE 'studio' END,
                        'Drama', i % 3 FROM tagged;
             INSERT INTO title_metadata_tags (title_id, tag_key, category, name, sort_index)
                 SELECT id, 'action', 'genre', 'Action', i % 2 FROM tagged;
             INSERT INTO title_metadata_tags (title_id, tag_key, category, name, sort_index)
                 SELECT id, 'heist', 'theme', 'Heist', 0 FROM tagged WHERE i % 2 = 0;
             INSERT INTO title_metadata_tags (title_id, tag_key, category, name, sort_index)
                 SELECT id, 'padded', ' genre', 'Padded', 0 FROM tagged;
             INSERT INTO title_metadata_tags (title_id, tag_key, category, name, sort_index)
                 SELECT id, 'cinderwake', 'studio', 'Cinderwake', 0 FROM tagged WHERE i % 3 = 0;
             INSERT INTO title_metadata_tag_sources (title_id, tag_key, source, sort_index)
                 SELECT id, 'drama', 'tmdb', 1 FROM tagged
                 UNION ALL SELECT id, 'drama', 'anilist', i % 2 FROM tagged
                 UNION ALL SELECT id, 'drama', ' tmdb ', 2 FROM tagged
                 UNION ALL SELECT id, 'drama', ' ', 3 FROM tagged
                 UNION ALL SELECT id, 'heist', 'tvdb', 0 FROM tagged WHERE i % 2 = 0
                 UNION ALL SELECT id, 'padded', 'tmdb', 0 FROM tagged
                 UNION ALL SELECT id, 'cinderwake', 'tmdb', 0 FROM tagged WHERE i % 3 = 0
                 UNION ALL SELECT id, 'ashgrove', 'tmdb', 0 FROM tagged WHERE i % 4 = 0;
             INSERT INTO title_metadata_tag_source_keys (title_id, tag_key, source_tag_key, sort_index)
                 SELECT id, 'drama', 'kb', 0 FROM tagged
                 UNION ALL SELECT id, 'drama', 'ka', 0 FROM tagged
                 UNION ALL SELECT id, 'drama', ' ka', 1 FROM tagged
                 UNION ALL SELECT id, 'action', 'tmdb', i % 2 FROM tagged
                 UNION ALL SELECT id, 'action', '', 0 FROM tagged WHERE i % 5 = 1
                 UNION ALL SELECT id, 'cinderwake', 'kc', 0 FROM tagged WHERE i % 3 = 0;
             DROP TABLE tagged;",
        )
        .execute(&pool)
        .await
        .unwrap();

        let visible = vec!["visible".to_string()];
        let both = vec!["visible".to_string(), "private".to_string()];
        let nowhere = vec!["ashgrove".to_string()];
        let store = TitleStore::new(datastore.clone());
        for (libraries, run_id, min_titles) in [
            (&visible, Some("run"), 1_000),
            (&visible, Some("missing"), 1_500),
            (&visible, None, 1_500),
            (&both, Some("run"), 1_000),
            (&both, Some("missing"), 1_900),
            (&nowhere, Some("run"), 0),
        ] {
            let loaded = store
                .list_discovery_affinity_titles(libraries, run_id, &[])
                .await
                .unwrap()
                .into_iter()
                .map(|title| (title.id, title.facet, title.canonical_tags))
                .collect::<Vec<_>>();
            let reference = id_list_reference_affinity_titles(&datastore, libraries, run_id).await;
            assert!(
                loaded.len() >= min_titles,
                "{libraries:?} {run_id:?} selected {}",
                loaded.len()
            );
            assert!(
                min_titles == 0
                    || loaded.iter().any(|(_, _, tags)| tags.is_empty())
                        && loaded.iter().any(|(_, _, tags)| tags.len() == 3),
                "{libraries:?} {run_id:?} covers titles with and without tags"
            );
            assert_eq!(loaded, reference, "{libraries:?} {run_id:?}");
        }
    }

    /// Tag tables for each `(prefix, owner column)` pair, without foreign keys
    /// so a test can write any combination of rows.
    async fn metadata_tag_store(prefixes: &[(&str, &str)]) -> (StoreDatastore, sqlx::SqlitePool) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        for (prefix, owner) in prefixes {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "CREATE TABLE {prefix}_metadata_tags ({owner} TEXT NOT NULL, tag_key TEXT NOT NULL,
                    category TEXT NOT NULL, name TEXT NOT NULL, confidence REAL,
                    is_adult INTEGER NOT NULL DEFAULT 0, is_spoiler INTEGER NOT NULL DEFAULT 0,
                    sort_index INTEGER NOT NULL DEFAULT 0, affinity_signals_json TEXT NOT NULL DEFAULT '[]',
                    PRIMARY KEY ({owner}, tag_key));
                 CREATE TABLE {prefix}_metadata_tag_sources ({owner} TEXT NOT NULL, tag_key TEXT NOT NULL,
                    source TEXT NOT NULL, sort_index INTEGER NOT NULL DEFAULT 0,
                    UNIQUE ({owner}, tag_key, source));
                 CREATE TABLE {prefix}_metadata_tag_source_keys ({owner} TEXT NOT NULL, tag_key TEXT NOT NULL,
                    source_tag_key TEXT NOT NULL, sort_index INTEGER NOT NULL DEFAULT 0,
                    UNIQUE ({owner}, tag_key, source_tag_key));"
            )))
            .execute(&pool)
            .await
            .unwrap();
        }
        let datastore = StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(())));
        (datastore, pool)
    }

    /// The single joined statement tag reads used before they were split,
    /// decoded by the same row mapper: the reference the split read must match.
    async fn joined_reference_tags(
        datastore: &StoreDatastore,
        prefix: &str,
        owner: &str,
        ids: &[String],
        category: Option<&str>,
    ) -> BTreeMap<String, Vec<CanonicalMediaTag>> {
        let placeholders = std::iter::repeat_n("{}", ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let category_clause = if category.is_some() {
            " AND LOWER(TRIM(t.category)) = {}"
        } else {
            ""
        };
        let sql = format!(
            "SELECT t.{owner} AS owner_id, t.tag_key, t.category, t.name, t.confidence,
                    t.affinity_signals_json, t.is_adult, t.is_spoiler,
                    ts.source AS source, tsk.source_tag_key AS source_tag_key
             FROM {prefix}_metadata_tags t
             LEFT JOIN {prefix}_metadata_tag_sources ts
                ON ts.{owner} = t.{owner} AND ts.tag_key = t.tag_key
             LEFT JOIN {prefix}_metadata_tag_source_keys tsk
                ON tsk.{owner} = t.{owner} AND tsk.tag_key = t.tag_key
             WHERE t.{owner} IN ({placeholders}){category_clause}
             ORDER BY t.{owner}, t.sort_index, t.category, t.name,
                      ts.sort_index, ts.source, tsk.sort_index, tsk.source_tag_key"
        );
        let mut args = ids.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        if let Some(category) = category {
            args.push(SqlArg::Text(category.trim().to_ascii_lowercase()));
        }
        let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args)
            .await
            .unwrap();
        crate::media::canonical_tags::rows_to_tags_by_owner(&rows).unwrap()
    }

    async fn insert_tag_row(
        pool: &sqlx::SqlitePool,
        table: &str,
        values: &[&str],
        sort_index: i64,
    ) {
        let placeholders = std::iter::repeat_n("?", values.len() + 1)
            .collect::<Vec<_>>()
            .join(", ");
        let columns = match (table.ends_with("_tags"), table.ends_with("_sources")) {
            (true, _) => "category, name, sort_index",
            (_, true) => "source, sort_index",
            _ => "source_tag_key, sort_index",
        };
        let owner = if table.starts_with("discovery_") {
            "discovery_title_id"
        } else {
            "title_id"
        };
        let sql =
            format!("INSERT INTO {table} ({owner}, tag_key, {columns}) VALUES ({placeholders})");
        let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
        for value in values {
            query = query.bind(*value);
        }
        query.bind(sort_index).execute(pool).await.unwrap();
    }

    fn expected_tag(
        key: &str,
        category: &str,
        name: &str,
        sources: &[&str],
        source_tag_keys: &[&str],
    ) -> CanonicalMediaTag {
        CanonicalMediaTag {
            affinity_signals: Vec::new(),
            key: key.to_string(),
            category: category.to_string(),
            name: name.to_string(),
            confidence: None,
            sources: sources.iter().map(|value| value.to_string()).collect(),
            source_tag_keys: source_tag_keys
                .iter()
                .map(|value| value.to_string())
                .collect(),
            is_adult: false,
            is_spoiler: false,
        }
    }

    #[tokio::test]
    async fn split_tag_read_keeps_the_joined_order_and_dedup() {
        let (datastore, pool) = metadata_tag_store(&[("title", "title_id")]).await;
        let tags = "title_metadata_tags";
        let sources = "title_metadata_tag_sources";
        let keys = "title_metadata_tag_source_keys";
        // Emberfall: three tags out of key order, two tied on sort index and
        // category; sources and keys with sort index ties, a value that only
        // differs by padding, a blank value, and a value present in both.
        insert_tag_row(&pool, tags, &["emberfall", "drama", "genre", "Drama"], 1).await;
        insert_tag_row(&pool, tags, &["emberfall", "action", "genre", "Action"], 0).await;
        insert_tag_row(&pool, tags, &["emberfall", "comedy", "genre", "Comedy"], 1).await;
        insert_tag_row(&pool, sources, &["emberfall", "action", "tmdb"], 1).await;
        insert_tag_row(&pool, sources, &["emberfall", "action", "anilist"], 0).await;
        insert_tag_row(&pool, sources, &["emberfall", "action", " tmdb "], 2).await;
        insert_tag_row(&pool, sources, &["emberfall", "action", "  "], 3).await;
        insert_tag_row(&pool, sources, &["emberfall", "comedy", "tvdb"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "action", "kb"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "action", "ka"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "action", "tmdb"], 1).await;
        insert_tag_row(&pool, keys, &["emberfall", "drama", "kd"], 0).await;
        // A source row for a tag the owner does not have is never attached.
        insert_tag_row(&pool, sources, &["emberfall", "missing", "tmdb"], 0).await;
        // Cinderwake: a tag with no sources and no keys.
        insert_tag_row(
            &pool,
            tags,
            &["cinderwake", "mystery", "theme", "Mystery"],
            0,
        )
        .await;
        // Ashgrove has no tags at all.

        let ids = ["ashgrove", "cinderwake", "emberfall"].map(String::from);
        let loaded = load_title_metadata_tags(datastore.read_exec(), &ids)
            .await
            .unwrap();
        let expected = BTreeMap::from([
            (
                "cinderwake".to_string(),
                vec![expected_tag("mystery", "theme", "Mystery", &[], &[])],
            ),
            (
                "emberfall".to_string(),
                vec![
                    expected_tag(
                        "action",
                        "genre",
                        "Action",
                        &["anilist", "tmdb"],
                        &["ka", "kb", "tmdb"],
                    ),
                    expected_tag("comedy", "genre", "Comedy", &["tvdb"], &[]),
                    expected_tag("drama", "genre", "Drama", &[], &["kd"]),
                ],
            ),
        ]);
        assert_eq!(loaded, expected);
        assert_eq!(
            loaded,
            joined_reference_tags(&datastore, "title", "title_id", &ids, None).await
        );
        assert!(
            load_title_metadata_tags(datastore.read_exec(), &[])
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn split_tag_read_merges_across_id_chunks_and_bind_limits() {
        let (datastore, pool) = metadata_tag_store(&[("title", "title_id")]).await;
        let owners = Vec::from_fn(950, |index| format!("emberfall-{index:04}"));
        let mut tx = pool.begin().await.unwrap();
        for (index, owner) in owners.iter().enumerate() {
            let alternate = (index % 2) as i64;
            for (key, name, sort_index) in [
                ("ashgrove", "Ashgrove", 1 - alternate),
                ("cinderwake", "Cinderwake", alternate),
            ] {
                sqlx::query(
                    "INSERT INTO title_metadata_tags (title_id, tag_key, category, name, sort_index)
                     VALUES (?, ?, 'genre', ?, ?)",
                )
                .bind(owner)
                .bind(key)
                .bind(name)
                .bind(sort_index)
                .execute(&mut *tx)
                .await
                .unwrap();
            }
            for (source, sort_index) in [("tmdb", alternate), ("tvdb", 1 - alternate)] {
                sqlx::query(
                    "INSERT INTO title_metadata_tag_sources (title_id, tag_key, source, sort_index)
                     VALUES (?, 'ashgrove', ?, ?)",
                )
                .bind(owner)
                .bind(source)
                .bind(sort_index)
                .execute(&mut *tx)
                .await
                .unwrap();
            }
            sqlx::query(
                "INSERT INTO title_metadata_tag_source_keys (title_id, tag_key, source_tag_key)
                 VALUES (?, 'cinderwake', ?)",
            )
            .bind(owner)
            .bind(format!("key-{index}"))
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        tx.commit().await.unwrap();

        // More ids than one statement may bind on either engine; every owner
        // past the first chunk still has to come back whole.
        let mut ids = owners.clone();
        ids.extend((0..33_000).map(|index| format!("ashgrove-absent-{index}")));
        let loaded = load_title_metadata_tags(datastore.read_exec(), &ids)
            .await
            .unwrap();
        assert_eq!(loaded.len(), owners.len());
        for (index, owner) in owners.iter().enumerate() {
            let ashgrove = if index.is_multiple_of(2) {
                expected_tag("ashgrove", "genre", "Ashgrove", &["tmdb", "tvdb"], &[])
            } else {
                expected_tag("ashgrove", "genre", "Ashgrove", &["tvdb", "tmdb"], &[])
            };
            let key = format!("key-{index}");
            let cinderwake =
                expected_tag("cinderwake", "genre", "Cinderwake", &[], &[key.as_str()]);
            let expected = if index.is_multiple_of(2) {
                vec![cinderwake, ashgrove]
            } else {
                vec![ashgrove, cinderwake]
            };
            assert_eq!(loaded[owner], expected, "{owner}");
        }
        assert_eq!(
            loaded,
            joined_reference_tags(&datastore, "title", "title_id", &owners, None).await
        );
    }

    #[tokio::test]
    async fn split_tag_read_in_category_keeps_only_that_category() {
        let (datastore, pool) =
            metadata_tag_store(&[("discovery_title", "discovery_title_id")]).await;
        let tags = "discovery_title_metadata_tags";
        let sources = "discovery_title_metadata_tag_sources";
        let keys = "discovery_title_metadata_tag_source_keys";
        insert_tag_row(&pool, tags, &["emberfall", "drama", " GENRE ", "Drama"], 0).await;
        insert_tag_row(&pool, tags, &["emberfall", "heist", "theme", "Heist"], 1).await;
        insert_tag_row(&pool, sources, &["emberfall", "drama", "tmdb"], 0).await;
        insert_tag_row(&pool, sources, &["emberfall", "heist", "anilist"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "drama", "tmdb"], 0).await;
        insert_tag_row(&pool, keys, &["emberfall", "heist", "kh"], 0).await;
        insert_tag_row(&pool, tags, &["cinderwake", "heist", "theme", "Heist"], 0).await;

        let ids = ["ashgrove", "cinderwake", "emberfall"].map(String::from);
        let loaded = crate::media::canonical_tags::load_discovery_title_metadata_tags_in_category(
            datastore.read_exec(),
            &ids,
            " Genre ",
        )
        .await
        .unwrap();
        assert_eq!(
            loaded,
            BTreeMap::from([(
                "emberfall".to_string(),
                vec![expected_tag(
                    "drama",
                    " GENRE ",
                    "Drama",
                    &["tmdb"],
                    &["tmdb"]
                )],
            )])
        );
        assert_eq!(
            loaded,
            joined_reference_tags(
                &datastore,
                "discovery_title",
                "discovery_title_id",
                &ids,
                Some(" Genre "),
            )
            .await
        );
    }

    /// A title stored as `C:\Media\Show` has to be found when a scan or a move
    /// supplies `c:/media/show`: on Windows `folder_paths_match` accepts the
    /// pair, and a narrowing that drops it reports no owner and lets a second
    /// title claim an owned folder.
    ///
    /// The Windows rule is driven through the predicate's platform argument, so
    /// this runs on every host, and the folded arm is executed by sqlite here so
    /// the SQL it emits is checked as SQL and not just as a string.
    #[tokio::test]
    async fn folder_owner_lookup_finds_a_windows_folder_spelled_the_other_way() {
        let candidates =
            scryer_application::stored_paths::folder_path_match_candidates("c:/media/show");
        let (predicate, args) = folder_path_owner_predicate(&candidates, true);
        assert!(
            predicate.contains("lower(replace(folder_path, '/', '\\'))"),
            "windows predicate does not fold the stored spelling: {predicate}"
        );

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY, folder_path TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO titles VALUES ('owner', 'C:\\Media\\Show'), ('other', 'C:\\Media\\Show 2')")
            .execute(&pool)
            .await
            .unwrap();

        let datastore =
            StoreDatastore::sqlite(pool, std::sync::Arc::new(tokio::sync::Mutex::new(())));
        let rows = SqlRuntime::fetch_all(
            datastore.read_exec(),
            &format!("SELECT id FROM titles WHERE {predicate} ORDER BY id"),
            &args,
        )
        .await
        .unwrap();
        let found = rows
            .iter()
            .map(|row| row.text("id").unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            found,
            vec!["owner".to_string()],
            "the folded lookup must find the owner and only the owner"
        );
    }

    /// sqlite's `lower()` folds ASCII only, so `C:\MÉDIA\Show` folds to
    /// `c:\mÉdia\show` in SQL while the Windows matcher (full Unicode case
    /// folding, NFC) treats it as `c:/média/show`. The narrowing must still
    /// return every stored spelling the matcher accepts, including the other
    /// Unicode normal form, and keep excluding unrelated folders.
    #[tokio::test]
    async fn folder_owner_lookup_finds_a_windows_folder_differing_in_non_ascii_case() {
        let candidates =
            scryer_application::stored_paths::folder_path_match_candidates("c:/m\u{e9}dia/show");
        let (predicate, args) = folder_path_owner_predicate(&candidates, true);

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY, folder_path TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        for (id, folder_path) in [
            ("upper-accent", "C:\\M\u{c9}DIA\\Show"),
            ("decomposed", "C:\\Me\u{301}dia\\Show"),
            ("other-folder", "C:\\M\u{e9}dia\\Show 2"),
            ("other-root", "C:\\Other\\Show"),
        ] {
            sqlx::query("INSERT INTO titles VALUES (?, ?)")
                .bind(id)
                .bind(folder_path)
                .execute(&pool)
                .await
                .unwrap();
        }

        let datastore =
            StoreDatastore::sqlite(pool, std::sync::Arc::new(tokio::sync::Mutex::new(())));
        let rows = SqlRuntime::fetch_all(
            datastore.read_exec(),
            &format!("SELECT id FROM titles WHERE {predicate} ORDER BY id"),
            &args,
        )
        .await
        .unwrap();
        let found = rows
            .iter()
            .map(|row| row.text("id").unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            found,
            vec!["decomposed".to_string(), "upper-accent".to_string()],
            "the narrowing must reach every spelling the matcher accepts"
        );
    }

    #[test]
    fn non_ascii_owner_pattern_pins_ascii_and_escapes_like_metacharacters() {
        assert_eq!(
            folder_path_non_ascii_owner_pattern("C:/M\u{c9}\u{c9}dia/100%_Show!"),
            "c:\\m%dia\\100!%!_show!!"
        );
    }

    /// Off Windows the matcher compares the stored spelling exactly, so the
    /// narrowing must not start folding case or separators.
    #[test]
    fn folder_owner_lookup_stays_exact_off_windows() {
        let candidates = scryer_application::stored_paths::folder_path_match_candidates(
            "/media/movies/Arrival (2016)",
        );
        let (predicate, args) = folder_path_owner_predicate(&candidates, false);
        assert_eq!(predicate.matches("{}").count(), candidates.len());
        assert_eq!(args.len(), candidates.len());
        assert!(!predicate.contains("lower("), "{predicate}");
    }

    #[tokio::test]
    async fn catalog_aggregate_selection_skips_unrequested_tables_and_page_hydration() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        // Deliberately omit all hydration, media, monitored, and status columns.
        sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT, facet TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO titles VALUES ('a','visible','movie'), ('b','hidden','movie')")
            .execute(&pool)
            .await
            .unwrap();
        let store = TitleStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        });
        for (selection, expected) in [
            (scryer_application::TitleCatalogAggregates::default(), 0),
            (
                scryer_application::TitleCatalogAggregates {
                    total_count: true,
                    ..Default::default()
                },
                1,
            ),
        ] {
            let result = store
                .list_for_libraries_catalog(
                    Some(MediaFacet::Movie),
                    &["visible".into()],
                    None,
                    TitleCatalogFilter::default(),
                    TitleCatalogSort::default(),
                    0,
                    0,
                    TitleListProjection::without_canonical_tags().without_external_ids(),
                    selection,
                )
                .await
                .unwrap();
            assert_eq!(result.total_count, expected);
            assert!(result.items.is_empty());
            assert!(!result.has_more);
            assert_eq!(result.managed_bytes, 0);
        }
    }

    #[tokio::test]
    async fn dashboard_counts_need_only_facet_and_monitored_columns() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query("CREATE TABLE titles (facet TEXT NOT NULL, monitored INTEGER NOT NULL)")
            .execute(&pool)
            .await
            .unwrap();
        let store = TitleStore::new(StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        });
        assert_eq!(store.title_counts().await.unwrap().total, 0);
        sqlx::query(
            "INSERT INTO titles VALUES ('movie', 1), ('movie', 0), ('series', 1), ('anime', 0)",
        )
        .execute(&pool)
        .await
        .unwrap();
        let counts = store.title_counts().await.unwrap();
        assert_eq!(
            (
                counts.total,
                counts.monitored,
                counts.movie,
                counts.series,
                counts.anime
            ),
            (4, 2, 2, 1, 1)
        );
    }

    fn hydration_identity(source: &str, value: &str) -> Vec<ExternalId> {
        vec![ExternalId::new(source.to_string(), value.to_string())]
    }

    #[test]
    fn hydration_identity_support_is_facet_aware_and_requires_a_value() {
        for source in ["smg", "tmdb", "imdb", "tvdb"] {
            assert!(external_ids_support_title_hydration(
                &MediaFacet::Movie,
                &hydration_identity(source, "123")
            ));
        }

        assert!(external_ids_support_title_hydration(
            &MediaFacet::Series,
            &hydration_identity("tvdb", "123")
        ));
        assert!(external_ids_support_title_hydration(
            &MediaFacet::Anime,
            &hydration_identity(" TVDB ", "123")
        ));
        assert!(!external_ids_support_title_hydration(
            &MediaFacet::Movie,
            &hydration_identity("tmdb", "   ")
        ));
        assert!(!external_ids_support_title_hydration(
            &MediaFacet::Movie,
            &hydration_identity("wikidata", "Q123")
        ));
        assert!(!external_ids_support_title_hydration(
            &MediaFacet::Series,
            &hydration_identity("wikidata", "Q123")
        ));
    }

    /// A series without a TVDB id is hydrated by SMG from its SMG, TMDB or
    /// IMDb id, so the store must queue it on the same ids.
    #[test]
    fn hydration_identity_support_accepts_series_ids_the_series_ref_accepts() {
        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            assert!(external_ids_support_title_hydration(
                &facet,
                &hydration_identity("smg", "123")
            ));
            assert!(external_ids_support_title_hydration(
                &facet,
                &hydration_identity("tmdb", "123")
            ));
            assert!(external_ids_support_title_hydration(
                &facet,
                &hydration_identity("imdb", "tt0000123")
            ));
            assert!(external_ids_support_title_hydration(
                &facet,
                &[ExternalId::with_kind("tmdb", " Series ", "123")]
            ));
            assert!(external_ids_support_title_hydration(
                &facet,
                &[ExternalId::with_kind("imdb", "  ", "tt0000123")]
            ));
            for source in ["smg", "tvdb", "tmdb", "imdb"] {
                assert!(!external_ids_support_title_hydration(
                    &facet,
                    &hydration_identity(source, "  ")
                ));
            }
            for source in ["anidb", "mal", "anilist"] {
                for kind in ["", "series", "anime"] {
                    assert!(external_ids_support_title_hydration(
                        &facet,
                        &[ExternalId::with_kind(source, kind, "4242")]
                    ));
                }
                assert!(!external_ids_support_title_hydration(
                    &facet,
                    &[ExternalId::with_kind(source, "movie", "4242")]
                ));
                for value in ["  ", "0", "not-a-number"] {
                    assert!(!external_ids_support_title_hydration(
                        &facet,
                        &hydration_identity(source, value)
                    ));
                }
            }
        }
        for source in ["anidb", "mal", "anilist"] {
            assert!(!external_ids_support_title_hydration(
                &MediaFacet::Movie,
                &hydration_identity(source, "4242")
            ));
        }

        // An anime row carries its mapped movies' ids; those alone do not
        // name the series.
        assert!(!external_ids_support_title_hydration(
            &MediaFacet::Anime,
            &[
                ExternalId::with_kind("tmdb", "movie", "123"),
                ExternalId::with_kind("imdb", "movie", "tt0000123"),
            ]
        ));
        assert!(external_ids_support_title_hydration(
            &MediaFacet::Anime,
            &[
                ExternalId::with_kind("tmdb", "movie", "123"),
                ExternalId::with_kind("tmdb", "series", "456"),
            ]
        ));
        // A movie keeps accepting its own kinded ids.
        assert!(external_ids_support_title_hydration(
            &MediaFacet::Movie,
            &[ExternalId::with_kind("tmdb", "movie", "123")]
        ));
    }

    #[test]
    fn hydration_identity_support_falls_back_to_the_stored_imdb_id() {
        let mut title = conflict_test_title(
            "synthetic-series",
            "Synthetic Series",
            "series_default_library",
            "root",
            vec![],
        );
        assert!(!title_has_supported_hydration_identity(&title));
        title.imdb_id = Some("  ".to_string());
        assert!(!title_has_supported_hydration_identity(&title));
        title.imdb_id = Some("tt0000123".to_string());
        assert!(title_has_supported_hydration_identity(&title));
        assert!(scryer_application::SeriesTitleRef::from_title(&title).is_some());
    }

    async fn delete_test_store() -> (TitleStore, sqlx::SqlitePool) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");

        sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY)")
            .execute(&pool)
            .await
            .expect("titles table should be created");
        sqlx::query(
            "CREATE TABLE title_search_terms (
                term_id INTEGER PRIMARY KEY,
                title_id TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("title_search_terms table should be created");
        // Deleting a projection claims the title for the fuzzy index in the
        // same transaction, so the queue has to exist for the delete to run.
        sqlx::query(
            "CREATE TABLE title_search_index_queue (
                seq INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                title_id TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("title_search_index_queue table should be created");
        // The projection's collation keys hang off a term row; deleting a
        // title clears them explicitly rather than trusting SQLite foreign-key
        // enforcement, which is not guaranteed to be on.
        sqlx::query(
            "CREATE TABLE title_search_collation_keys (
                term_id INTEGER NOT NULL,
                profile TEXT NOT NULL,
                collation_key BLOB NOT NULL,
                PRIMARY KEY (term_id, profile)
            )",
        )
        .execute(&pool)
        .await
        .expect("title_search_collation_keys table should be created");
        sqlx::query(
            "CREATE TABLE indexer_search_learning (
                indexer_id TEXT NOT NULL,
                title_id TEXT NOT NULL,
                facet TEXT NOT NULL,
                strategy_key TEXT NOT NULL,
                attempts INTEGER NOT NULL DEFAULT 0,
                empty_successes INTEGER NOT NULL DEFAULT 0,
                usable_successes INTEGER NOT NULL DEFAULT 0,
                last_attempt_at TEXT,
                last_usable_at TEXT,
                suppressed INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
                PRIMARY KEY (indexer_id, title_id, facet, strategy_key)
            )",
        )
        .execute(&pool)
        .await
        .expect("indexer_search_learning table should be created");
        // Mirrors migration 0206: title delete clears the title's monitor
        // selections explicitly, so the table has to exist here too.
        sqlx::query(
            "CREATE TABLE monitor_selections (
                owner_kind TEXT NOT NULL,
                owner_id TEXT NOT NULL,
                entry_kind TEXT NOT NULL,
                entry_key TEXT NOT NULL,
                label TEXT,
                external_ids_json TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (owner_kind, owner_id, entry_kind, entry_key)
            )",
        )
        .execute(&pool)
        .await
        .expect("monitor_selections table should be created");
        // Title delete cancels the title's disc import titles that have not
        // ended, found through its imports and its transcode jobs, so those
        // three tables have to exist here too.
        for table in [
            "CREATE TABLE optical_imports (id TEXT PRIMARY KEY, title_id TEXT, import_id TEXT)",
            "CREATE TABLE transcode_jobs (id TEXT PRIMARY KEY, title_id TEXT, import_id TEXT)",
            "CREATE TABLE disc_import_titles (
                import_id TEXT NOT NULL,
                disc_title_id TEXT NOT NULL,
                state TEXT NOT NULL,
                reason_code TEXT,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (import_id, disc_title_id)
            )",
        ] {
            sqlx::query(table)
                .execute(&pool)
                .await
                .expect("the disc import tables should be created");
        }

        let store = TitleStore::new(StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        });

        (store, pool)
    }

    async fn insert_learning_row(pool: &sqlx::SqlitePool, title_id: &str) {
        sqlx::query(
            "INSERT INTO indexer_search_learning
             (indexer_id, title_id, facet, strategy_key)
             VALUES (?, ?, 'anime', 'ids_abs')",
        )
        .bind(format!("idx-{title_id}"))
        .bind(title_id)
        .execute(pool)
        .await
        .expect("learning row should insert");
    }

    async fn learning_count(pool: &sqlx::SqlitePool, title_id: &str) -> i64 {
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*)
             FROM indexer_search_learning
             WHERE title_id = ?",
        )
        .bind(title_id)
        .fetch_one(pool)
        .await
        .expect("learning count should load")
    }

    #[tokio::test]
    async fn delete_title_clears_only_that_titles_indexer_search_learning_rows() {
        let (store, pool) = delete_test_store().await;
        sqlx::query("INSERT INTO titles (id) VALUES ('title-1'), ('title-2')")
            .execute(&pool)
            .await
            .expect("titles should insert");
        insert_learning_row(&pool, "title-1").await;
        insert_learning_row(&pool, "title-2").await;
        insert_learning_row(&pool, "missing-title").await;

        TitleRepository::delete(&store, "title-1")
            .await
            .expect("title delete should succeed");

        assert_eq!(learning_count(&pool, "title-1").await, 0);
        assert_eq!(learning_count(&pool, "title-2").await, 1);

        let error = TitleRepository::delete(&store, "missing-title")
            .await
            .expect_err("missing title should report not found");
        assert_matches!(
            error,
            AppError::NotFound(_) | AppError::NotFoundReason { .. }
        );
        assert_eq!(learning_count(&pool, "missing-title").await, 1);
    }

    #[tokio::test]
    async fn persist_smg_id_replaces_a_redirected_value_and_rebuilds_external_id_lookups() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
            &pool, None, true,
        )
        .await
        .expect("fresh migrations should apply");
        let store = TitleStore::new(StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        });
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
        let root_folder_id: String = sqlx::query_scalar(
            "SELECT id FROM library_roots
              WHERE library_id = ?
              ORDER BY is_default DESC, path
              LIMIT 1",
        )
        .bind(&library_id)
        .fetch_one(&pool)
        .await
        .expect("default movie root should exist");
        let title = Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "redirected-smg-title".to_string(),
            library_id: library_id.clone(),
            name: "Redirected SMG Title".to_string(),
            facet: MediaFacet::Movie,
            monitored: true,
            tags: vec![],
            external_ids: vec![
                ExternalId::new("SMG".to_string(), "11".to_string()),
                ExternalId::new("tvdb".to_string(), "901001".to_string()),
            ],
            root_folder_id,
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
            canonical_tags: vec![],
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
        };
        TitleRepository::create(&store, title)
            .await
            .expect("title should create");

        TitleRepository::persist_smg_id(&store, "redirected-smg-title", 22, Some(11))
            .await
            .expect("redirected SMG id should persist");

        let found = TitleRepository::find_by_external_id_in_library_and_facet(
            &store,
            &library_id,
            MediaFacet::Movie,
            "SMG",
            "22",
        )
        .await
        .expect("SMG external-id lookup should succeed")
        .expect("new SMG id should resolve");
        assert_eq!(found.id, "redirected-smg-title");
        assert_eq!(
            found
                .external_ids
                .iter()
                .filter(|external_id| external_id.source.eq_ignore_ascii_case("smg"))
                .map(|external_id| external_id.value.as_str())
                .collect::<Vec<_>>(),
            vec!["22"]
        );
        assert!(
            TitleRepository::find_by_external_id_in_library_and_facet(
                &store,
                &library_id,
                MediaFacet::Movie,
                "smg",
                "11",
            )
            .await
            .expect("stale SMG lookup should succeed")
            .is_none()
        );
        let matches = TitleRepository::list_by_external_id_lookups(
            &store,
            &[TitleExternalIdLookup {
                lookup_index: 0,
                source: "smg".to_string(),
                external_id: "22".to_string(),
            }],
        )
        .await
        .expect("batched SMG external-id lookup should succeed");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].title.id, "redirected-smg-title");
    }

    async fn migrated_test_store() -> (TitleStore, sqlx::SqlitePool) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
            &pool, None, true,
        )
        .await
        .expect("fresh migrations should apply");
        let store = TitleStore::new(StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        });
        (store, pool)
    }

    #[tokio::test]
    async fn episode_shapes_are_one_grouped_read_per_chunk() {
        let (store, pool) = migrated_test_store().await;
        // Episode rows only; the shape read never touches the titles table.
        sqlx::query("PRAGMA foreign_keys = OFF")
            .execute(&pool)
            .await
            .unwrap();
        let recycled = format!("/library/Ember Shore{RECYCLE_BIN_PATH_SEGMENT}e5.mkv");
        sqlx::raw_sql(
            "INSERT INTO collections (id, title_id, collection_type, collection_index, created_at) VALUES
                 ('ember-s1', 'show-ember', 'season', '1', '2024-01-01'),
                 ('ember-s2', 'show-ember', 'season', '2', '2024-01-01'),
                 ('ember-sp', 'show-ember', 'specials', '0', '2024-01-01'),
                 ('ash-s1', 'show-ash', 'season', '1', '2024-01-01'),
                 ('cinder-sp', 'show-cinder', 'specials', '0', '2024-01-01');
             INSERT INTO episodes
                 (id, title_id, collection_id, episode_type, season_number, air_date, monitored, created_at)
             VALUES
                 ('e1', 'show-ember', 'ember-s1', 'standard', '1', '2024-01-01', 1, '2024-01-01'),
                 ('e2', 'show-ember', 'ember-s1', 'standard', '1', '2024-01-08', 1, '2024-01-01'),
                 ('e3', 'show-ember', 'ember-s1', 'standard', '1', '2024-01-15', 0, '2024-01-01'),
                 ('e4', 'show-ember', 'ember-s2', 'standard', '2', '2024-02-01T20:00:00Z', 1, '2024-01-01'),
                 ('e5', 'show-ember', 'ember-s2', 'standard', '2', '2024-02-05', 1, '2024-01-01'),
                 ('e6', 'show-ember', 'ember-s2', 'standard', '2', '2024-02-12', 1, '2024-01-01'),
                 ('e7', 'show-ember', 'ember-s2', 'standard', '2', '2024-03-01', 1, '2024-01-01'),
                 ('e8', 'show-ember', 'ember-s2', 'standard', '2', NULL, 1, '2024-01-01'),
                 ('sp1', 'show-ember', 'ember-sp', 'special', '0', '2024-01-20', 1, '2024-01-01'),
                 ('a1', 'show-ash', 'ash-s1', 'standard', '1', '2023-06-01', 1, '2024-01-01'),
                 ('c1', 'show-cinder', 'cinder-sp', 'special', '0', '2023-06-01', 1, '2024-01-01');
             INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, created_at) VALUES
                 ('f1', 'show-ember', '/library/Ember Shore/e1.mkv', 1, 'scanned', '2024-01-01'),
                 ('f4', 'show-ember', '/library/Ember Shore/e4.mkv', 1, 'review_required', '2024-01-01'),
                 ('f6', 'show-ember', '/library/Ember Shore/e2-extra.mkv', 1, 'scanned', '2024-01-01'),
                 ('fsp', 'show-ember', '/library/Ember Shore/sp1.mkv', 1, 'scanned', '2024-01-01'),
                 ('fa1', 'show-ash', '/library/Ash Grove/a1.mkv', 1, 'scanned', '2024-01-01');
             INSERT INTO file_episode_map (file_id, episode_id, role) VALUES
                 ('f1', 'e1', 'primary'),
                 ('f4', 'e4', 'primary'),
                 ('f5', 'e5', 'primary'),
                 ('f6', 'e2', 'additional'),
                 ('fsp', 'sp1', 'primary'),
                 ('fa1', 'a1', 'primary');",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, created_at)
             VALUES ('f5', 'show-ember', ?, 1, 'scanned', '2024-01-01')",
        )
        .bind(&recycled)
        .execute(&pool)
        .await
        .unwrap();

        // More ids than one statement binds, with shows on both sides of the cut.
        let mut ids: Vec<String> = Vec::from_fn(2_100, |index| format!("fixture-title-{index}"));
        ids.insert(0, "show-ember".to_string());
        ids.push("show-ash".to_string());
        ids.push("show-cinder".to_string());
        let today = chrono::NaiveDate::from_ymd_opt(2024, 2, 5).unwrap();
        let shapes: std::collections::HashMap<_, _> = store
            .list_title_episode_shapes(&ids, today)
            .await
            .expect("episode shapes load")
            .into_iter()
            .collect();

        assert_eq!(
            shapes.len(),
            2,
            "only shows with regular episodes have a row"
        );
        assert_eq!(
            shapes["show-ember"],
            scryer_application::TitleEpisodeShape {
                season_count: 2,
                // e1–e5; an episode airing today has aired.
                aired_episode_count: 5,
                // Two scheduled and one with no air date.
                unaired_episode_count: 3,
                // Only e1: e4 awaits review, e5's file is recycled, e2's is
                // not its primary.
                aired_episode_file_count: 1,
                // e2, e4 and e5; e3 is not monitored.
                missing_episode_count: 3,
                latest_season_number: Some(2),
                latest_aired_episode_date: Some("2024-02-05".to_string()),
                next_episode_air_date: Some("2024-02-12".to_string()),
            }
        );
        assert_eq!(
            shapes["show-ash"],
            scryer_application::TitleEpisodeShape {
                season_count: 1,
                aired_episode_count: 1,
                unaired_episode_count: 0,
                aired_episode_file_count: 1,
                missing_episode_count: 0,
                latest_season_number: Some(1),
                latest_aired_episode_date: Some("2023-06-01".to_string()),
                next_episode_air_date: None,
            }
        );

        let aired: std::collections::HashMap<_, _> = store
            .list_title_aired_episode_counts(&ids, today)
            .await
            .expect("aired episode counts load")
            .into_iter()
            .collect();
        assert_eq!(
            aired,
            std::collections::HashMap::from([
                ("show-ember".to_string(), 5),
                ("show-ash".to_string(), 1),
            ])
        );
    }

    fn external_id(source: &str, value: &str) -> ExternalId {
        ExternalId::new(source, value)
    }

    fn kinded_external_id(source: &str, kind: &str, value: &str) -> ExternalId {
        ExternalId::with_kind(source, kind, value)
    }

    async fn default_root_folder_id(pool: &sqlx::SqlitePool, library_id: &str) -> String {
        sqlx::query_scalar(
            "SELECT id FROM library_roots
              WHERE library_id = ?
              ORDER BY is_default DESC, path
              LIMIT 1",
        )
        .bind(library_id)
        .fetch_one(pool)
        .await
        .expect("default library root should exist")
    }

    fn conflict_test_title(
        id: &str,
        name: &str,
        library_id: &str,
        root_folder_id: &str,
        external_ids: Vec<ExternalId>,
    ) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: id.to_string(),
            library_id: library_id.to_string(),
            name: name.to_string(),
            facet: MediaFacet::Series,
            monitored: true,
            tags: vec![],
            external_ids,
            root_folder_id: root_folder_id.to_string(),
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
            canonical_tags: vec![],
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

    /// The projected `source:kind:id` keys for a title, sorted.
    async fn projected_external_ids(pool: &sqlx::SqlitePool, title_id: &str) -> Vec<String> {
        let rows = sqlx::query_as::<_, (String, String, String, Option<String>)>(
            "SELECT source, external_kind, external_id, external_key
             FROM title_external_ids
             WHERE title_id = ?
             ORDER BY source, external_kind, external_id",
        )
        .bind(title_id)
        .fetch_all(pool)
        .await
        .expect("projected external ids should load");

        rows.into_iter()
            .map(|(source, kind, value, key)| {
                let expected = external_id_key(&source, &kind, &value);
                assert_eq!(
                    key.as_deref(),
                    Some(expected.as_str()),
                    "external_key must mirror the projected columns"
                );
                expected
            })
            .collect()
    }

    async fn stored_external_ids_json(pool: &sqlx::SqlitePool, title_id: &str) -> Vec<String> {
        let raw: String = sqlx::query_scalar("SELECT external_ids FROM titles WHERE id = ?")
            .bind(title_id)
            .fetch_one(pool)
            .await
            .expect("titles row should load");
        let external_ids: Vec<ExternalId> =
            serde_json::from_str(&raw).expect("external_ids column should be a JSON array");
        let mut keys = normalized_external_ids(&external_ids)
            .into_iter()
            .map(|(source, kind, value)| external_id_key(&source, &kind, &value))
            .collect::<Vec<_>>();
        keys.sort();
        keys
    }

    #[tokio::test]
    async fn created_series_without_a_tvdb_id_is_due_for_hydration() {
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id = default_root_folder_id(&pool, &library_id).await;

        TitleRepository::create(
            &store,
            conflict_test_title(
                "synthetic-series",
                "Synthetic Series",
                &library_id,
                &root_folder_id,
                vec![
                    external_id("smg", "4242"),
                    kinded_external_id("tmdb", "series", "4243"),
                ],
            ),
        )
        .await
        .expect("series title should create");

        // Mapped movie ids alone do not name a series, so this one is not queued.
        let anime_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
        let anime_root_folder_id = default_root_folder_id(&pool, &anime_library_id).await;
        let mut movie_ids_only = conflict_test_title(
            "synthetic-anime",
            "Synthetic Anime",
            &anime_library_id,
            &anime_root_folder_id,
            vec![kinded_external_id("tmdb", "movie", "4244")],
        );
        movie_ids_only.facet = MediaFacet::Anime;
        TitleRepository::create(&store, movie_ids_only)
            .await
            .expect("anime title should create");

        let due = TitleRepository::list_titles_due_for_hydration(&store, 10, &[])
            .await
            .expect("due titles should load");
        let due_ids = due
            .iter()
            .map(|pending| pending.title.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(due_ids, vec!["synthetic-series"]);
    }

    #[tokio::test]
    async fn hydration_skips_an_external_id_owned_by_another_title_and_persists_the_rest() {
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id: String = sqlx::query_scalar(
            "SELECT id FROM library_roots
              WHERE library_id = ?
              ORDER BY is_default DESC, path
              LIMIT 1",
        )
        .bind(&library_id)
        .fetch_one(&pool)
        .await
        .expect("default series root should exist");

        // The sibling release already owns anidb 7991 in this library.
        TitleRepository::create(
            &store,
            conflict_test_title(
                "owner-title",
                "Berserk: The Golden Age Arc - Memorial Edition",
                &library_id,
                &root_folder_id,
                vec![
                    kinded_external_id("anidb", "anime", "7991"),
                    kinded_external_id("tvdb", "series", "376303"),
                ],
            ),
        )
        .await
        .expect("owner title should create");

        TitleRepository::create(
            &store,
            conflict_test_title(
                "berserk-2016",
                "Berserk",
                &library_id,
                &root_folder_id,
                vec![kinded_external_id("tvdb", "series", "307111")],
            ),
        )
        .await
        .expect("subject title should create");

        let updated = TitleRepository::update_title_hydrated_metadata(
            &store,
            "berserk-2016",
            TitleMetadataUpdate {
                name: Some("Berserk (2016)".to_string()),
                year: Some(2016),
                overview: Some("Guts fights on.".to_string()),
                poster_url: Some("https://example.invalid/berserk.jpg".to_string()),
                metadata_fetched_at: Some(Utc::now().to_rfc3339()),
                extra_external_ids: vec![
                    // Conflicting id manufactured from the season-0 anime mapping.
                    kinded_external_id("anidb", "anime", "7991"),
                    kinded_external_id("anidb", "anime", "11851"),
                    kinded_external_id("mal", "anime", "32379"),
                ],
                ..Default::default()
            },
        )
        .await
        .expect("hydration must not fail because one external id is taken");

        // The rest of the metadata survives.
        assert_eq!(updated.name, "Berserk (2016)");
        assert_eq!(updated.year, Some(2016));
        assert_eq!(updated.overview.as_deref(), Some("Guts fights on."));
        assert!(updated.metadata_fetched_at.is_some());

        // The conflicting id is dropped; every other id is persisted.
        let projected = projected_external_ids(&pool, "berserk-2016").await;
        assert_eq!(
            projected,
            vec![
                "anidb:anime:11851".to_string(),
                "mal:anime:32379".to_string(),
                "tvdb:series:307111".to_string(),
            ]
        );

        // The titles row's JSON column agrees with the projection.
        assert_eq!(stored_external_ids_json(&pool, "berserk-2016").await, {
            let mut expected = projected.clone();
            expected.sort();
            expected
        });
        assert!(
            !updated
                .external_ids
                .iter()
                .any(|value| value.source.eq_ignore_ascii_case("anidb") && value.value == "7991")
        );

        // The other title keeps its row untouched.
        assert_eq!(
            projected_external_ids(&pool, "owner-title").await,
            vec![
                "anidb:anime:7991".to_string(),
                "tvdb:series:376303".to_string(),
            ]
        );
    }

    #[tokio::test]
    async fn a_movie_and_a_series_can_share_a_provider_number_when_the_kinds_differ() {
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id = default_root_folder_id(&pool, &library_id).await;

        // tvdb 7373 is the Golden Age Arc movie; tvdb 307111 is the series.
        // The same number under two kinds must be able to coexist, which is
        // what the old (library_id, source, external_id) key forbade.
        let mut movie_title = conflict_test_title(
            "golden-age-movie",
            "Berserk: The Golden Age Arc I",
            &library_id,
            &root_folder_id,
            vec![kinded_external_id("tvdb", "movie", "7373")],
        );
        movie_title.facet = MediaFacet::Series;
        TitleRepository::create(&store, movie_title)
            .await
            .expect("movie-kinded title should create");

        TitleRepository::create(
            &store,
            conflict_test_title(
                "same-number-series",
                "Some Series",
                &library_id,
                &root_folder_id,
                vec![kinded_external_id("tvdb", "series", "7373")],
            ),
        )
        .await
        .expect("series-kinded title with the same number should create, not be reused");

        assert_eq!(
            projected_external_ids(&pool, "golden-age-movie").await,
            vec!["tvdb:movie:7373".to_string()]
        );
        assert_eq!(
            projected_external_ids(&pool, "same-number-series").await,
            vec!["tvdb:series:7373".to_string()]
        );

        // A caller that supplies no kind still matches, which is what user and
        // plugin input does.
        let matched = TitleRepository::find_by_external_id_in_library_and_facet(
            &store,
            &library_id,
            MediaFacet::Series,
            "tvdb",
            "7373",
        )
        .await
        .expect("kindless lookup should succeed")
        .expect("kindless lookup should match one of the two titles");
        assert_matches!(
            matched.id.as_str(),
            "golden-age-movie" | "same-number-series"
        );
    }

    #[tokio::test]
    async fn a_kinded_id_supersedes_the_same_kindless_id_on_the_same_title() {
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id = default_root_folder_id(&pool, &library_id).await;

        TitleRepository::create(
            &store,
            conflict_test_title(
                "supersede-title",
                "Supersede Title",
                &library_id,
                &root_folder_id,
                vec![
                    external_id("tvdb", "900100"),
                    kinded_external_id("tvdb", "series", "900100"),
                ],
            ),
        )
        .await
        .expect("title should create");

        // Only the more specific entry is projected, and the stored JSON says
        // the same thing.
        assert_eq!(
            projected_external_ids(&pool, "supersede-title").await,
            vec!["tvdb:series:900100".to_string()]
        );
        assert_eq!(
            stored_external_ids_json(&pool, "supersede-title").await,
            vec!["tvdb:series:900100".to_string()]
        );
    }

    #[tokio::test]
    async fn external_id_kinds_round_trip_through_the_titles_json() {
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id = default_root_folder_id(&pool, &library_id).await;

        TitleRepository::create(
            &store,
            conflict_test_title(
                "round-trip-title",
                "Round Trip",
                &library_id,
                &root_folder_id,
                vec![
                    kinded_external_id("tvdb", "SERIES", "700001"),
                    kinded_external_id("anidb", "anime", "11851"),
                    external_id("plugin-source", "abc"),
                ],
            ),
        )
        .await
        .expect("title should create");

        let loaded = TitleRepository::get_by_id(&store, "round-trip-title")
            .await
            .expect("title should load")
            .expect("title should exist");
        assert_eq!(
            loaded
                .external_ids
                .iter()
                .map(ExternalId::key)
                .collect::<Vec<_>>(),
            vec![
                "tvdb:series:700001".to_string(),
                "anidb:anime:11851".to_string(),
                "plugin-source:abc".to_string(),
            ]
        );
        assert_eq!(
            projected_external_ids(&pool, "round-trip-title").await,
            vec![
                "anidb:anime:11851".to_string(),
                "plugin-source:abc".to_string(),
                "tvdb:series:700001".to_string(),
            ]
        );
    }

    #[tokio::test]
    async fn movie_release_dates_round_trip_and_revised_metadata_persists() {
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
        let root_folder_id = default_root_folder_id(&pool, &library_id).await;
        let release_dates = scryer_domain::MovieReleaseDates {
            market: "CA".to_string(),
            fetched: true,
            theatrical_dates: vec!["2025-01-10".to_string()],
            digital_dates: vec!["2025-03-15".to_string()],
            physical_dates: vec!["2025-04-02".to_string()],
            ..Default::default()
        };
        let mut title = conflict_test_title(
            "release-dates-round-trip",
            "Release Dates",
            &library_id,
            &root_folder_id,
            vec![],
        );
        title.facet = MediaFacet::Movie;
        title.movie_release_dates = Some(release_dates.clone());
        TitleRepository::create(&store, title)
            .await
            .expect("movie title should create");

        let revised_dates = scryer_domain::MovieReleaseDates {
            market: "CA".to_string(),
            fetched: true,
            theatrical_dates: vec!["2025-01-10".to_string()],
            digital_dates: vec!["2025-04-15".to_string()],
            physical_dates: vec!["2025-04-02".to_string()],
            any_market_theatrical_dates: vec!["2024-12-20".to_string()],
            any_market_digital_dates: vec!["2025-03-01".to_string()],
            any_market_physical_dates: vec!["2025-03-20".to_string()],
            any_market_home_dates_unusable: true,
        };
        TitleRepository::update_title_hydrated_metadata(
            &store,
            "release-dates-round-trip",
            TitleMetadataUpdate {
                movie_release_dates: Some(revised_dates.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("revised movie release dates should persist");

        let loaded = TitleRepository::get_by_id(&store, "release-dates-round-trip")
            .await
            .expect("movie title should load")
            .expect("movie title should exist");
        assert_ne!(loaded.movie_release_dates, Some(release_dates));
        assert_eq!(loaded.movie_release_dates, Some(revised_dates));
    }

    #[tokio::test]
    async fn hydration_keeps_every_external_id_when_nothing_conflicts() {
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id: String = sqlx::query_scalar(
            "SELECT id FROM library_roots
              WHERE library_id = ?
              ORDER BY is_default DESC, path
              LIMIT 1",
        )
        .bind(&library_id)
        .fetch_one(&pool)
        .await
        .expect("default series root should exist");

        TitleRepository::create(
            &store,
            conflict_test_title(
                "clean-title",
                "Clean Title",
                &library_id,
                &root_folder_id,
                vec![kinded_external_id("tvdb", "series", "500001")],
            ),
        )
        .await
        .expect("title should create");

        TitleRepository::update_title_hydrated_metadata(
            &store,
            "clean-title",
            TitleMetadataUpdate {
                metadata_fetched_at: Some(Utc::now().to_rfc3339()),
                extra_external_ids: vec![
                    kinded_external_id("anidb", "anime", "424242"),
                    kinded_external_id("mal", "anime", "99"),
                ],
                ..Default::default()
            },
        )
        .await
        .expect("hydration should succeed");

        let projected = projected_external_ids(&pool, "clean-title").await;
        assert_eq!(
            projected,
            vec![
                "anidb:anime:424242".to_string(),
                "mal:anime:99".to_string(),
                "tvdb:series:500001".to_string(),
            ]
        );
        assert_eq!(stored_external_ids_json(&pool, "clean-title").await, {
            let mut expected = projected.clone();
            expected.sort();
            expected
        });
    }

    #[test]
    fn title_catalog_rating_sort_scales_fractional_normalized_scores() {
        let sql = title_catalog_external_rating_subquery_scoped(&["imdb"], "");

        assert!(
            sql.contains("WHEN ter.normalized <= 1.0 THEN ter.normalized * 10.0"),
            "rating sort should compare 0-1 and 0-10 normalized scores on the same scale: {sql}"
        );
    }

    #[tokio::test]
    async fn title_catalog_where_sql_combines_advanced_filter_groups() {
        let (store, _pool) = migrated_test_store().await;
        let directory = tempfile::tempdir().unwrap();
        let index = scryer_infrastructure_library_search::TitleFuzzyIndex::open(
            directory.path(),
            std::sync::Arc::new(
                crate::media::titles::fuzzy_source::DatastoreTitleTermSource::new(
                    store.datastore.clone(),
                ),
            ),
        )
        .await
        .unwrap();
        let search = crate::queries::title_search::ResolvedTitleSearch::resolve(
            Some(&index),
            Some(MediaFacet::Movie),
            Some("sample"),
        )
        .await
        .unwrap();
        let filter = TitleCatalogFilter {
            monitored: Some(true),
            content_statuses: vec![TitleCatalogContentStatus::Continuing],
            root_folder_ids: vec!["root-1".to_string(), "root-2".to_string()],
            genre_tag_keys: vec!["canonical:genre:alpha".to_string()],
            theme_tag_keys: vec!["canonical:theme:beta".to_string()],
            user_tags: Vec::new(),
            minimum_year: Some(2000),
            maximum_year: Some(2020),
            minimum_rating: Some(7.5),
            ..TitleCatalogFilter::default()
        };

        let (sql, args) = build_title_catalog_where_sql(
            Some(MediaFacet::Movie),
            &["library-1".to_string()],
            search.as_ref(),
            &filter,
            TitleCatalogSqlDialect::Sqlite,
        );

        assert!(sql.contains("titles.root_folder_id IN"));
        assert!(sql.contains("titles.year >= {}"));
        assert!(sql.contains("titles.year <= {}"));
        assert_eq!(
            sql.matches("FROM title_metadata_tags catalog_tag").count(),
            2
        );
        assert!(sql.contains("FROM title_metadata_rating_summaries catalog_rating"));
        // The store holds no title, so the search matched none and binds nothing.
        assert!(sql.contains("1 = 0"));
        assert!(sql.contains("monitored = {}"));
        assert!(sql.contains("LOWER(TRIM(COALESCE(content_status, ''))) IN"));
        assert_eq!(args.len(), 14);
    }

    /// Presence is a fact about `media_files`, so it is a predicate in the same
    /// WHERE every other filter writes into. Nothing here derives, and nothing here
    /// can drift from acquisition policy.
    #[test]
    fn title_catalog_where_sql_scopes_presence_to_files_on_disk() {
        let sql_for = |presences: Vec<TitleCatalogPresence>| {
            build_title_catalog_where_sql(
                Some(MediaFacet::Series),
                &["library-1".to_string()],
                None,
                &TitleCatalogFilter {
                    presences,
                    ..TitleCatalogFilter::default()
                },
                TitleCatalogSqlDialect::Sqlite,
            )
            .0
        };

        let missing = sql_for(vec![TitleCatalogPresence::Missing]);
        assert!(
            missing.contains("NOT EXISTS (SELECT 1 FROM media_files"),
            "{missing}"
        );
        // A file of any role is a file on disk, so an alternate cut recorded as
        // Additional keeps its movie out of Missing.
        assert!(!missing.contains("catalog_presence_file.role"), "{missing}");
        // Missing asks nothing about episodes, so it must not carry that lookup.
        assert!(!missing.contains("FROM episodes"), "{missing}");

        // Partial asks for a monitored episode that has aired and holds no file.
        let partial = sql_for(vec![TitleCatalogPresence::Partial]);
        assert!(
            partial.contains("EXISTS (SELECT 1 FROM episodes catalog_episode"),
            "{partial}"
        );
        assert!(
            partial.contains("catalog_episode.monitored = 1"),
            "{partial}"
        );
        assert!(
            partial.contains(&crate::media::episode_air::episode_aired_by_sql(
                "catalog_episode",
                "CURRENT_DATE"
            )),
            "{partial}"
        );
        assert!(
            partial.contains("file_episode_map catalog_episode_file"),
            "{partial}"
        );
        // The evidence for the episode is its own lookup, not a grouped scan joined
        // into every catalogue query.
        assert!(!partial.contains("GROUP BY"), "{partial}");
        assert!(!partial.contains("catalog_episode_progress"), "{partial}");

        // The three states partition the catalogue: complete is "has a file and is
        // not short of anything", so nothing falls between them.
        let complete = sql_for(vec![TitleCatalogPresence::Complete]);
        assert!(
            complete.contains("EXISTS (SELECT 1 FROM media_files"),
            "{complete}"
        );
        assert!(
            complete.contains("AND NOT EXISTS (SELECT 1 FROM episodes catalog_episode"),
            "{complete}"
        );

        // Any-of, because the states are toggles an operator combines.
        let combined = sql_for(vec![
            TitleCatalogPresence::Missing,
            TitleCatalogPresence::Partial,
        ]);
        assert!(combined.contains(" OR "), "{combined}");
        assert!(
            combined.contains("NOT EXISTS (SELECT 1 FROM media_files"),
            "{combined}"
        );
        assert!(
            combined.contains("FROM episodes catalog_episode"),
            "{combined}"
        );

        // The Postgres spelling has to say the same thing.
        let postgres = build_title_catalog_where_sql(
            Some(MediaFacet::Series),
            &["library-1".to_string()],
            None,
            &TitleCatalogFilter {
                presences: vec![TitleCatalogPresence::Partial],
                ..TitleCatalogFilter::default()
            },
            TitleCatalogSqlDialect::Postgres,
        )
        .0;
        assert!(
            postgres.contains(&crate::media::episode_air::episode_aired_by_sql(
                "catalog_episode",
                "CAST(CURRENT_DATE AS TEXT)"
            )),
            "{postgres}"
        );
    }

    #[test]
    fn title_catalog_where_sql_filters_attention_on_the_two_file_states() {
        let sql_for = |needs_attention: Option<bool>| {
            build_title_catalog_where_sql(
                None,
                &["library-1".to_string()],
                None,
                &TitleCatalogFilter {
                    needs_attention,
                    ..TitleCatalogFilter::default()
                },
                TitleCatalogSqlDialect::Sqlite,
            )
            .0
        };

        let flagged = sql_for(Some(true));
        assert!(
            flagged.contains("catalog_attention.scan_status IN ('scan_failed', 'review_required')"),
            "{flagged}"
        );
        assert!(
            !flagged.contains("NOT EXISTS (SELECT 1 FROM media_files catalog_attention"),
            "{flagged}"
        );
        // A file still waiting to be analysed is work the system does on its own;
        // counting it would light this filter up across a fresh library.
        assert!(!flagged.contains("'imported'"), "{flagged}");

        let clear = sql_for(Some(false));
        assert!(
            clear.contains("NOT EXISTS (SELECT 1 FROM media_files catalog_attention"),
            "{clear}"
        );

        assert!(!sql_for(None).contains("catalog_attention"));
    }

    /// Every filter count is the page predicate with one dimension swapped, so the
    /// file counts have to keep whatever else the operator filtered on. A count that
    /// dropped the other filters would tell them a number the page can never deliver.
    #[test]
    fn title_catalog_filter_counts_keep_the_other_active_filters() {
        let sql_for = |filter: &TitleCatalogFilter| {
            build_title_catalog_count_sql(
                Some(MediaFacet::Movie),
                &["library-1".to_string()],
                None,
                filter,
                TitleCatalogSqlDialect::Sqlite,
            )
            .0
        };

        let active = TitleCatalogFilter {
            monitored: Some(true),
            minimum_year: Some(2000),
            ..TitleCatalogFilter::default()
        };
        let missing = TitleCatalogFilter {
            presences: vec![TitleCatalogPresence::Missing],
            ..active.clone()
        };
        let attention = TitleCatalogFilter {
            needs_attention: Some(true),
            ..active.clone()
        };

        for sql in [sql_for(&missing), sql_for(&attention)] {
            assert!(sql.contains("monitored = {}"), "{sql}");
            assert!(sql.contains("titles.year >= {}"), "{sql}");
        }
        assert!(
            sql_for(&missing).contains("NOT EXISTS (SELECT 1 FROM media_files"),
            "{missing:?}"
        );
        assert!(
            sql_for(&attention).contains("catalog_attention.scan_status IN"),
            "{}",
            sql_for(&attention)
        );
    }

    /// The monitored and status counts and the total are one statement on both
    /// engines, with one bind per placeholder in placeholder order.
    #[test]
    fn title_catalog_dimension_counts_are_one_statement() {
        for dialect in [
            TitleCatalogSqlDialect::Sqlite,
            TitleCatalogSqlDialect::Postgres,
        ] {
            let (sql, args) = build_title_catalog_dimension_counts_sql(
                Some(MediaFacet::Series),
                &["library-1".to_string(), "library-2".to_string()],
                None,
                &TitleCatalogFilter {
                    monitored: Some(true),
                    content_statuses: vec![TitleCatalogContentStatus::Ended],
                    minimum_year: Some(2000),
                    ..TitleCatalogFilter::default()
                },
                dialect,
            );
            assert_eq!(sql.matches("FROM titles").count(), 1, "{sql}");
            assert_eq!(sql.matches("{}").count(), args.len(), "{sql}");
            let where_sql = &sql[sql.find(" WHERE ").expect("scoped")..];
            assert!(!where_sql.contains("monitored = {}"), "{sql}");
            assert!(!where_sql.contains("content_status"), "{sql}");
            assert_matches!(args.first(), Some(SqlArg::Bool(true)));
            assert_matches!(args.last(), Some(SqlArg::I32(2000)));
        }
    }

    /// The four file counts share one scan because they differ only in the condition
    /// each one counts. The dimensions being swapped have to leave the WHERE clause
    /// and move into the conditions, or the four numbers would be four queries.
    #[test]
    fn title_catalog_file_counts_swap_one_dimension_per_condition() {
        let (sql, args) = build_title_catalog_file_counts_sql(
            Some(MediaFacet::Movie),
            &["library-1".to_string()],
            None,
            &TitleCatalogFilter {
                monitored: Some(true),
                presences: vec![TitleCatalogPresence::Partial],
                needs_attention: Some(true),
                ..TitleCatalogFilter::default()
            },
            TitleCatalogSqlDialect::Sqlite,
        );

        for column in ["missing", "partial", "complete", "needs_attention"] {
            assert!(sql.contains(&format!("AS {column}")), "{sql}");
        }
        assert_eq!(sql.matches("FROM titles").count(), 1, "{sql}");
        // One scan of the titles in scope, with the file tests as conditions: no
        // grouped episode scan is joined in, so the counts cost the same queries the
        // page does.
        assert!(!sql.contains("GROUP BY"), "{sql}");
        assert!(
            sql.contains("EXISTS (SELECT 1 FROM episodes catalog_episode"),
            "{sql}"
        );
        // The count's own dimension is swapped, so neither presence nor attention is
        // left in the WHERE clause deciding what gets counted.
        assert!(
            !sql.contains("WHERE monitored = {} AND catalog_attention"),
            "{sql}"
        );
        assert!(
            sql.contains("NOT EXISTS (SELECT 1 FROM media_files"),
            "{sql}"
        );
        assert!(sql.contains("catalog_attention.scan_status IN"), "{sql}");
        assert_eq!(
            args.len(),
            3,
            "library scope, facet, and the monitored filter only: the four file conditions bind nothing, because they are conditions rather than predicates: {sql}"
        );
    }

    #[test]
    fn title_catalog_where_sql_filters_user_tags_any_of_per_dialect() {
        let filter = TitleCatalogFilter {
            user_tags: vec!["keep".to_string(), "needs review".to_string()],
            ..TitleCatalogFilter::default()
        };

        let (sqlite_sql, sqlite_args) = build_title_catalog_where_sql(
            None,
            &["library-1".to_string()],
            None,
            &filter,
            TitleCatalogSqlDialect::Sqlite,
        );
        assert!(
            sqlite_sql.contains("FROM title_tags AS catalog_user_tag"),
            "{sqlite_sql}"
        );
        assert!(sqlite_sql.contains("catalog_user_tag_definition.label IN ({}, {})"));
        // The label rows are the only thing consulted: a user-tag filter must
        // not reach for the SMG-owned canonical tag table.
        assert!(!sqlite_sql.contains("title_metadata_tags"));
        assert_eq!(sqlite_args.len(), 3);

        let (postgres_sql, postgres_args) = build_title_catalog_where_sql(
            None,
            &["library-1".to_string()],
            None,
            &filter,
            TitleCatalogSqlDialect::Postgres,
        );
        assert!(
            postgres_sql.contains("FROM title_tags AS catalog_user_tag"),
            "{postgres_sql}"
        );
        assert_eq!(postgres_args.len(), 3);

        // No labels means no clause at all, not an always-false one.
        let (empty_sql, empty_args) = build_title_catalog_where_sql(
            None,
            &["library-1".to_string()],
            None,
            &TitleCatalogFilter::default(),
            TitleCatalogSqlDialect::Sqlite,
        );
        assert!(!empty_sql.contains("catalog_user_tag"));
        assert_eq!(empty_args.len(), 1);
    }

    #[test]
    fn user_tag_patch_removes_first_and_enforces_the_ceiling() {
        let mut tags = vec!["keep".to_string(), "needs review".to_string()];
        apply_user_tag_patch(
            &mut tags,
            &["watched".to_string(), "keep".to_string()],
            &["needs review".to_string(), "keep".to_string()],
        )
        .expect("patch should apply");
        // Removals run first and the additions are re-appended, so a label
        // named in both lists survives, at the end.
        assert_eq!(tags, vec!["watched".to_string(), "keep".to_string()]);

        let mut full = Vec::from_fn(MAX_USER_TAGS_PER_TITLE, |index| format!("tag {index}"));
        assert!(apply_user_tag_patch(&mut full, &[], &[]).is_ok());
        let error = apply_user_tag_patch(&mut full, &["one too many".to_string()], &[])
            .expect_err("the ceiling must be enforced");
        assert!(
            error
                .to_string()
                .contains(&MAX_USER_TAGS_PER_TITLE.to_string()),
            "{error}"
        );
    }

    #[test]
    fn user_tag_patch_lets_a_title_over_the_ceiling_keep_or_shrink_only() {
        let sixty = Vec::from_fn(60, |index| format!("tag {index}"));

        let mut swapped = sixty.clone();
        apply_user_tag_patch(&mut swapped, &["new".to_string()], &["tag 0".to_string()])
            .expect("as many labels as before are accepted");
        assert_eq!(swapped.len(), 60);

        let mut fewer = sixty.clone();
        apply_user_tag_patch(&mut fewer, &[], &["tag 0".to_string()])
            .expect("fewer labels are accepted");
        assert_eq!(fewer.len(), 59);

        let mut more = sixty;
        let error = apply_user_tag_patch(&mut more, &["new".to_string()], &[])
            .expect_err("one more label is refused");
        assert_eq!(
            error.validation_reason(),
            Some("MEDIA_TITLE_TAG_LIMIT_EXCEEDED")
        );
    }

    #[test]
    fn title_catalog_filter_options_scope_uses_library_root_and_facet() {
        let (sql, args) = build_title_catalog_options_scope_sql(
            Some(MediaFacet::Series),
            &["library-1".to_string()],
            &["root-1".to_string()],
        );

        assert!(sql.contains("titles.library_id IN"));
        assert!(sql.contains("titles.facet = {}"));
        assert!(sql.contains("titles.root_folder_id IN"));
        assert_eq!(args.len(), 3);
    }

    /// Every stored projection column of one title, `term_id` included, plus
    /// its collation keys, as SQLite quotes them: equal only when the rows
    /// are byte-identical.
    async fn title_search_projection_snapshot(
        pool: &sqlx::SqlitePool,
        title_id: &str,
    ) -> (Vec<String>, Vec<String>) {
        let terms = sqlx::query_scalar(
            "SELECT quote(term_id) || ',' || quote(facet) || ',' || quote(term_kind) || ','
                    || quote(raw_term) || ',' || quote(normalized_term) || ',' || quote(weight)
                    || ',' || quote(literal_term) || ',' || quote(match_term) || ','
                    || quote(match_year) || ',' || quote(stripped_year_key) || ','
                    || quote(script) || ',' || quote(numbers_key) || ',' || quote(char_length)
                    || ',' || quote(romanization_key) || ',' || quote(language_tag) || ','
                    || quote(title_year)
             FROM title_search_terms WHERE title_id = ? ORDER BY term_id",
        )
        .bind(title_id)
        .fetch_all(pool)
        .await
        .expect("projection rows should load");
        let keys = sqlx::query_scalar(
            "SELECT quote(term_id) || ',' || quote(profile) || ',' || quote(collation_key)
             FROM title_search_collation_keys
             WHERE term_id IN (SELECT term_id FROM title_search_terms WHERE title_id = ?)
             ORDER BY term_id, profile",
        )
        .bind(title_id)
        .fetch_all(pool)
        .await
        .expect("collation keys should load");
        (terms, keys)
    }

    async fn title_search_queue(pool: &sqlx::SqlitePool) -> Vec<String> {
        sqlx::query_scalar("SELECT title_id FROM title_search_index_queue ORDER BY seq")
            .fetch_all(pool)
            .await
            .expect("queue should load")
    }

    async fn clear_title_search_queue(pool: &sqlx::SqlitePool) {
        sqlx::query("DELETE FROM title_search_index_queue")
            .execute(pool)
            .await
            .expect("queue should clear");
    }

    async fn create_projection_test_title(store: &TitleStore, pool: &sqlx::SqlitePool) -> String {
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id = default_root_folder_id(pool, &library_id).await;
        let mut title = conflict_test_title(
            "synthetic-projection-title",
            "Synthetic Projection Title",
            &library_id,
            &root_folder_id,
            vec![],
        );
        title.aliases = vec!["Synthetic Alternate Spelling".to_string()];
        title.year = Some(2001);
        TitleRepository::create(store, title)
            .await
            .expect("title should create");
        assert_eq!(
            title_search_queue(pool).await,
            vec!["synthetic-projection-title".to_string()],
            "creating a title claims it for the fuzzy index"
        );
        clear_title_search_queue(pool).await;
        "synthetic-projection-title".to_string()
    }

    #[tokio::test]
    async fn the_name_index_holds_the_names_releases_write_for_a_title() {
        use scryer_application::reference_bundle::{
            ReferenceBundleRepository, parse_reference_bundle,
        };
        let (store, pool) = migrated_test_store().await;
        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        let root_folder_id = default_root_folder_id(&pool, &library_id).await;
        let mut title = conflict_test_title(
            "synthetic-lantern",
            "Synthetic Lantern",
            &library_id,
            &root_folder_id,
            vec![ExternalId {
                source: "tvdb".to_string(),
                kind: None,
                value: "900101".to_string(),
            }],
        );
        title.aliases = vec!["Lantern's Way".to_string()];
        TitleRepository::create(&store, title)
            .await
            .expect("title should create");
        let other = conflict_test_title(
            "synthetic-ember",
            "Ember Second Light",
            &library_id,
            &root_folder_id,
            vec![],
        );
        TitleRepository::create(&store, other)
            .await
            .expect("title should create");
        let names = |names: Vec<scryer_application::TitleNameCandidate>| {
            names
                .into_iter()
                .map(|name| name.literal_term)
                .collect::<BTreeSet<_>>()
        };

        let before = names(
            store
                .list_title_index_names("synthetic-lantern")
                .await
                .unwrap(),
        );
        assert!(before.contains("lanterns way"), "{before:?}");
        assert!(!before.contains("lantern encore"), "{before:?}");

        // A bundle naming the series rewrites its index in the same
        // transaction: the series-wide name is added, a season's name that
        // another title's name compacts to is not.
        let bundle = parse_reference_bundle(
            br#"{"format": 1, "scene_numbering": [{"tvdb_id": 900101, "follows_tvdb": true,
                 "names": [{"name": "Lantern Encore"},
                           {"name": "EmberSecond Light", "scene_season": 2},
                           {"name": "Lantern Finale", "scene_season": 3}]}]}"#,
        )
        .unwrap();
        crate::media::reference_bundle::ReferenceBundleStore::new(store.datastore.clone())
            .replace_reference_bundle("hash-lantern", &bundle)
            .await
            .unwrap();
        let after = names(
            store
                .list_title_index_names("synthetic-lantern")
                .await
                .unwrap(),
        );
        assert!(after.contains("lantern encore"), "{after:?}");
        assert!(after.contains("lantern finale"), "{after:?}");
        assert!(!after.contains("embersecond light"), "{after:?}");
        assert!(after.contains("lanterns way"), "{after:?}");
        // The other title is left as it was.
        assert_eq!(
            names(
                store
                    .list_title_index_names("synthetic-ember")
                    .await
                    .unwrap()
            ),
            BTreeSet::from(["ember second light".to_string()])
        );

        // The bundle restates its series a page at a time. Restating each
        // title on its own afterwards must find nothing to change: the same
        // rows, with the ids the bundle write gave them.
        for title_id in ["synthetic-lantern", "synthetic-ember"] {
            let written = title_search_projection_snapshot(&pool, title_id).await;
            assert!(!written.0.is_empty());
            SqlRuntime::run_in_transaction(&store.datastore, "restate_one_title", move |tx| {
                Box::pin(async move { refresh_title_search_projection_tx(tx, title_id).await })
            })
            .await
            .expect("the title should restate");
            assert_eq!(
                title_search_projection_snapshot(&pool, title_id).await,
                written,
                "restating {title_id} alone changed what the bundle wrote"
            );
        }

        // A full rebuild gives each title the same names, and writes them so
        // that restating a title alone still finds nothing to change.
        scryer_infrastructure_library_search::rebuild_title_search_projection(&pool)
            .await
            .expect("the index should rebuild");
        assert_eq!(
            names(
                store
                    .list_title_index_names("synthetic-lantern")
                    .await
                    .unwrap()
            ),
            after
        );
        for title_id in ["synthetic-lantern", "synthetic-ember"] {
            let rebuilt = title_search_projection_snapshot(&pool, title_id).await;
            assert!(!rebuilt.0.is_empty());
            SqlRuntime::run_in_transaction(&store.datastore, "restate_one_title", move |tx| {
                Box::pin(async move { refresh_title_search_projection_tx(tx, title_id).await })
            })
            .await
            .expect("the title should restate");
            assert_eq!(
                title_search_projection_snapshot(&pool, title_id).await,
                rebuilt,
                "restating {title_id} alone changed what the rebuild wrote"
            );
        }
    }

    #[tokio::test]
    async fn title_search_projection_is_untouched_by_a_persist_that_changes_no_searchable_field() {
        let (store, pool) = migrated_test_store().await;
        let id = create_projection_test_title(&store, &pool).await;
        let before = title_search_projection_snapshot(&pool, &id).await;
        assert!(!before.0.is_empty() && !before.1.is_empty());

        TitleRepository::update_monitored(&store, &id, false)
            .await
            .expect("monitored update should persist");
        TitleRepository::update_metadata(
            &store,
            &id,
            None,
            None,
            Some(scryer_domain::TitleSettingsPatch {
                labels: Some(vec!["synthetic-plain-tag".to_string()]),
                ..Default::default()
            }),
            None,
        )
        .await
        .expect("tag update should persist");

        assert!(
            title_search_queue(&pool).await.is_empty(),
            "a persist that leaves every searchable field alone must not claim the title"
        );
        assert_eq!(
            title_search_projection_snapshot(&pool, &id).await,
            before,
            "the projection rows, ids included, must be left exactly as they were"
        );
    }

    #[tokio::test]
    async fn title_search_projection_rename_claims_the_title_once() {
        let (store, pool) = migrated_test_store().await;
        let id = create_projection_test_title(&store, &pool).await;
        let before = title_search_projection_snapshot(&pool, &id).await;

        for _ in 0..2 {
            TitleRepository::update_metadata(
                &store,
                &id,
                Some("Synthetic Renamed Title".to_string()),
                None,
                None,
                None,
            )
            .await
            .expect("rename should persist");
        }

        assert_eq!(
            title_search_queue(&pool).await,
            vec![id.clone()],
            "the rename claims the title; repeating it changes nothing more"
        );
        let after = title_search_projection_snapshot(&pool, &id).await;
        assert_ne!(after, before);
        assert!(
            after
                .0
                .iter()
                .any(|row| row.contains("'synthetic renamed title'")),
            "the renamed spelling is projected: {after:?}"
        );
    }

    #[tokio::test]
    async fn sqlite_title_json_columns_reject_blank_text() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        let row = sqlx::query(
            r#"SELECT '["synthetic-tag"]' AS tags, NULL AS aliases, '' AS external_ids,
                      '  ' AS genres"#,
        )
        .fetch_one(&pool)
        .await
        .expect("select synthetic row");

        let tags: Vec<String> =
            decode_title_json_or_default(&row, "tags").expect("stored list decodes");
        assert_eq!(tags, vec!["synthetic-tag".to_string()]);
        let aliases: Vec<String> =
            decode_title_json_or_default(&row, "aliases").expect("NULL reads as the default");
        assert!(aliases.is_empty());
        assert!(
            decode_title_json_or_default::<Vec<String>, _>(&row, "external_ids").is_err(),
            "blank text is a corrupt row"
        );
        assert!(
            decode_title_json_or_default::<Vec<String>, _>(&row, "genres").is_err(),
            "whitespace-only text is a corrupt row"
        );

        let wrapped = SqlRow::Sqlite(row);
        assert!(
            decode_title_json_or_default::<Vec<String>, _>(&wrapped, "external_ids").is_err(),
            "blank text is a corrupt row through the shared row type too"
        );
        let tags: Vec<String> =
            decode_title_json_or_default(&wrapped, "tags").expect("stored list decodes");
        assert_eq!(tags, vec!["synthetic-tag".to_string()]);
    }
}
