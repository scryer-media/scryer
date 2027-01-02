use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, CalendarEntryKind, CalendarFilter, CatalogOwnedProbe,
    CatalogOwnedSeriesMovieRecord, CollectionPosterUrl, CollectionPosterUrlUpdate,
    CollectionUpdate, EpisodeImageUrlUpdate, EpisodeOrderSwitch, EpisodeRenumber, EpisodeUpdate,
    EpisodeWrite, FilmFileLink, FilmFileLinkState, PrimaryCollectionSummary,
    RecordedReleaseDecisionCode, ScopedExternalId, SeriesMovieExternalIdLookupMatch,
    SeriesMovieTmdbMatch, ShowRepository, TitleCatalogFilter, TitleExternalIdLookup,
};
use scryer_domain::{
    AbsoluteScale, AnimeCommunitySeason, AnimeNumberingBridge, CalendarEpisode, Collection,
    CollectionType, Episode, EpisodeType, Id, MovieEntity, NumberingBridgeSource, SeriesMovieLink,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use super::bridge_cache::AnimeNumberingBridgeCache;
use crate::media::canonical_tags::{
    load_movie_entity_metadata_ratings, replace_movie_entity_metadata_ratings_tx,
};
use crate::media::id_list_statements::{id_list_statements, max_binds_for_target};
use crate::media::libraries::state_store::PENDING_RELEASE_ACTIVE_STATUSES_SQL;
use crate::media::title_credits::{load_movie_entity_credits, replace_movie_entity_credits_tx};
// Series-movie labels follow the same rules as a title's, so the patch, the
// per-owner cap and the membership write are the title store's functions
// rather than a second copy that could drift from them.
use crate::media::titles::owned_probe;
use crate::media::titles::store::catalog_conditions::text_like_test;
use crate::media::titles::store::settings_rows::{LabelOwner, MissingLabels, replace_labels_tx};
use crate::media::titles::store::{
    TitleCatalogSqlDialect, apply_user_tag_patch, build_title_catalog_condition_sql,
    title_catalog_dialect_for_datastore,
};
use crate::queries::sql_runtime::{
    SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTarget, SqlTx, StoreDatastore,
};

const COLLECTION_COLUMNS: &str = "id, title_id, collection_type, collection_index, label, ordered_path, \
    narrative_order, first_episode_number, last_episode_number, monitored, created_at";

const SERIES_MOVIE_LINK_COLUMNS: &str = "sml.id AS link_id, sml.series_title_id, sml.placement, \
    sml.narrative_order, sml.after_season, sml.before_season, sml.linked_episode_id, \
    sml.association_confidence, sml.continuity_status, sml.movie_form, sml.confidence, \
    sml.signal_summary, sml.source, sml.monitoring_override, sml.metadata_active, \
    sml.monitored AS link_monitored, sml.legacy_collection_id, \
    (SELECT labels FROM series_movie_link_label_lists \
      WHERE series_movie_link_id = sml.id) AS link_tags, \
    sml.created_at AS link_created_at, sml.updated_at AS link_updated_at, \
    me.id AS movie_id, me.title AS movie_title, me.sort_title AS movie_sort_title, \
    me.slug AS movie_slug, me.year AS movie_year, me.overview AS movie_overview, \
    me.poster_url AS movie_poster_url, me.background_url AS movie_background_url, \
    me.language AS movie_language, me.runtime_minutes AS movie_runtime_minutes, \
    me.content_status AS movie_content_status, me.studio AS movie_studio, \
    me.digital_release_date AS movie_digital_release_date, \
    me.imdb_id AS movie_imdb_id, me.tvdb_id AS movie_tvdb_id, me.tmdb_id AS movie_tmdb_id, \
    me.mal_id AS movie_mal_id, me.anidb_id AS movie_anidb_id, me.created_at AS movie_created_at, \
    me.updated_at AS movie_updated_at";

const EPISODE_COLUMNS: &str = "id, title_id, collection_id, episode_type, episode_number, season_number, \
    episode_label, title, air_date, duration_seconds, has_multi_audio, has_subtitle, is_filler, is_recap, \
    absolute_number, contiguous_absolute_number, overview, tvdb_id, tmdb_id, image_url, monitored, created_at, \
    layout_season_number, layout_episode_number, layout_season_name";

const COLLECTION_INSERT_SQL: &str = "INSERT INTO collections (
    id, title_id, collection_type, collection_index, label, ordered_path, narrative_order,
    first_episode_number, last_episode_number, monitored, created_at
) VALUES (
    {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}
)";

/// A row of an unknown type binds no type and keeps its stored one.
const COLLECTION_UPDATE_SQL: &str = "UPDATE collections SET
    title_id = {},
    collection_type = COALESCE({}, collection_type),
    collection_index = {},
    label = {},
    ordered_path = {},
    narrative_order = {},
    first_episode_number = {},
    last_episode_number = {},
    monitored = {}
WHERE id = {}";

const EPISODE_INSERT_SQL: &str = "INSERT INTO episodes (
    id, title_id, collection_id, episode_type, episode_number, season_number,
    episode_label, title, air_date, duration_seconds, has_multi_audio,
    has_subtitle, is_filler, is_recap, absolute_number, contiguous_absolute_number, overview,
    tvdb_id, tmdb_id, image_url, monitored, created_at
) VALUES (
    {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}
)";

/// A row of an unknown type binds no type and keeps its stored one.
const EPISODE_UPDATE_SQL: &str = "UPDATE episodes SET
    title_id = {},
    collection_id = {},
    episode_type = COALESCE({}, episode_type),
    episode_number = {},
    season_number = {},
    episode_label = {},
    title = {},
    air_date = {},
    duration_seconds = {},
    has_multi_audio = {},
    has_subtitle = {},
    is_filler = {},
    is_recap = {},
    absolute_number = {},
    contiguous_absolute_number = {},
    overview = {},
    tvdb_id = {},
    tmdb_id = {},
    image_url = {},
    monitored = {}
WHERE id = {}";

#[derive(Clone)]
pub struct ShowStore {
    datastore: StoreDatastore,
    /// Shared with every other store that can change or remove a bridge row;
    /// see `bridge_cache` for the invalidation contract.
    bridge_cache: Arc<AnimeNumberingBridgeCache>,
}

impl ShowStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self {
            datastore,
            bridge_cache: Arc::new(AnimeNumberingBridgeCache::new()),
        }
    }

    /// Use `cache` for bridge reads. The assembly hands the same cache to the
    /// title and merge stores so their deletes reach it.
    pub fn with_anime_numbering_bridge_cache(
        mut self,
        cache: Arc<AnimeNumberingBridgeCache>,
    ) -> Self {
        self.bridge_cache = cache;
        self
    }

    pub fn anime_numbering_bridge_cache(&self) -> Arc<AnimeNumberingBridgeCache> {
        self.bridge_cache.clone()
    }

    fn read_target(&self) -> SqlTarget<'_> {
        match &self.datastore {
            StoreDatastore::Sqlite { pool, .. } => SqlTarget::Sqlite(pool),
            StoreDatastore::Postgres { pool } => SqlTarget::Postgres(pool),
        }
    }
}

#[async_trait]
impl ShowRepository for ShowStore {
    async fn list_series_movie_links_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<SeriesMovieLink>> {
        list_series_movie_links_for_title_query(self.read_target(), title_id).await
    }

    async fn list_series_movie_links_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<SeriesMovieLink>> {
        list_series_movie_links_for_titles_query(self.read_target(), title_ids).await
    }

    async fn list_catalog_owned_series_movies_matching(
        &self,
        library_ids: &[String],
        probe: &CatalogOwnedProbe,
    ) -> AppResult<Option<Vec<CatalogOwnedSeriesMovieRecord>>> {
        list_catalog_owned_series_movies_matching_query(self.read_target(), library_ids, probe)
            .await
            .map(Some)
    }

    async fn list_series_movie_external_id_lookup_matches(
        &self,
        library_ids: &[String],
        lookups: &[TitleExternalIdLookup],
    ) -> AppResult<Vec<SeriesMovieExternalIdLookupMatch>> {
        list_series_movie_external_id_lookup_matches_query(self.read_target(), library_ids, lookups)
            .await
    }

    async fn list_series_movie_links_by_movie_tmdb_ids(
        &self,
        tmdb_ids: &[String],
    ) -> AppResult<Vec<SeriesMovieTmdbMatch>> {
        list_series_movie_links_by_movie_tmdb_ids_query(self.read_target(), tmdb_ids).await
    }

    async fn get_series_movie_link_by_id(
        &self,
        link_id: &str,
    ) -> AppResult<Option<SeriesMovieLink>> {
        get_series_movie_link_by_id_query(self.read_target(), link_id).await
    }

    async fn list_film_file_links_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<FilmFileLink>> {
        list_film_file_links_for_titles_query(self.read_target(), title_ids).await
    }

    async fn set_film_file_link(&self, link: &FilmFileLink) -> AppResult<()> {
        let updated = SqlRuntime::execute_write(
            &self.datastore,
            "set_film_file_link",
            "UPDATE series_movie_links
             SET linked_movie_title_id = {}, file_link_state = {}, file_link_reason = {},
                 file_linked_at = {}
             WHERE id = {}",
            vec![
                SqlArg::Text(link.movie_title_id.clone()),
                SqlArg::Text(link.state.as_str().to_string()),
                SqlArg::OptText(link.reason.clone()),
                SqlArg::OptText(link.linked_at.clone()),
                SqlArg::Text(link.series_movie_link_id.clone()),
            ],
        )
        .await?;
        if updated == 0 {
            return Err(AppError::not_found_reason(
                crate::error_reasons::ShowStoreReason::SeriesMovieLinkNotFound,
                format!("series movie link {}", link.series_movie_link_id),
            ));
        }
        Ok(())
    }

    async fn clear_film_file_links(
        &self,
        series_movie_link_ids: &[String],
        movie_title_ids: &[String],
    ) -> AppResult<()> {
        if series_movie_link_ids.is_empty() && movie_title_ids.is_empty() {
            return Ok(());
        }
        let series_movie_link_ids = series_movie_link_ids.to_vec();
        let movie_title_ids = movie_title_ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "clear_film_file_links", move |tx| {
            let series_movie_link_ids = series_movie_link_ids.clone();
            let movie_title_ids = movie_title_ids.clone();
            Box::pin(async move {
                for (column, ids) in [
                    ("id", &series_movie_link_ids),
                    ("linked_movie_title_id", &movie_title_ids),
                ] {
                    for chunk in ids.chunks(SQL_BIND_CHUNK) {
                        let sql = format!(
                            "UPDATE series_movie_links
                             SET linked_movie_title_id = NULL, file_link_state = NULL,
                                 file_link_reason = NULL, file_linked_at = NULL
                             WHERE {column} IN ({}) AND linked_movie_title_id IS NOT NULL",
                            bind_placeholders(chunk.len())
                        );
                        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
                        tx.execute(&sql, &args).await?;
                    }
                }
                Ok(())
            })
        })
        .await
    }

    async fn list_movie_entity_credits(
        &self,
        movie_entity_id: &str,
    ) -> AppResult<Vec<scryer_application::TitleCredit>> {
        let mut credits = load_movie_entity_credits(
            SqlExec::Target(self.read_target()),
            &[movie_entity_id.to_string()],
        )
        .await?;
        Ok(credits.remove(movie_entity_id).unwrap_or_default())
    }

    async fn find_series_movie_link_by_legacy_collection_id(
        &self,
        collection_id: &str,
    ) -> AppResult<Option<SeriesMovieLink>> {
        find_series_movie_link_by_legacy_collection_id_query(self.read_target(), collection_id)
            .await
    }

    async fn upsert_series_movie_link(&self, link: SeriesMovieLink) -> AppResult<SeriesMovieLink> {
        SqlRuntime::run_in_transaction(&self.datastore, "upsert_series_movie_link", move |tx| {
            let link = link.clone();
            Box::pin(async move { upsert_series_movie_link_tx(tx, link).await })
        })
        .await
    }

    async fn set_series_movie_links_monitored(
        &self,
        link_ids: &[String],
        monitored: bool,
    ) -> AppResult<()> {
        if link_ids.is_empty() {
            return Ok(());
        }
        let link_ids = link_ids.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_series_movie_links_monitored",
            move |tx| {
                let link_ids = link_ids.clone();
                Box::pin(async move {
                    set_series_movie_links_monitored_tx(tx, &link_ids, monitored).await
                })
            },
        )
        .await
    }

    async fn delete_stale_series_movie_links(
        &self,
        title_id: &str,
        retained_link_ids: &[String],
    ) -> AppResult<()> {
        // Most refreshes retain every link the title has. The update would
        // then match no row, so the writer gate is not taken for it.
        if !has_stale_series_movie_links_query(self.read_target(), title_id, retained_link_ids)
            .await?
        {
            return Ok(());
        }
        let title_id = title_id.to_string();
        let retained_link_ids = retained_link_ids.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_stale_series_movie_links",
            move |tx| {
                let title_id = title_id.clone();
                let retained_link_ids = retained_link_ids.clone();
                Box::pin(async move {
                    delete_stale_series_movie_links_tx(tx, &title_id, &retained_link_ids).await
                })
            },
        )
        .await
    }

    async fn update_series_movie_link_user_tags(
        &self,
        link_id: &str,
        add: &[String],
        remove: &[String],
    ) -> AppResult<SeriesMovieLink> {
        let link_id = link_id.to_string();
        let add = add.to_vec();
        let remove = remove.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_series_movie_link_user_tags",
            move |tx| {
                let link_id = link_id.clone();
                let add = add.clone();
                let remove = remove.clone();
                Box::pin(async move {
                    // Read-modify-write inside the transaction rather than a
                    // whole-bag replace from a value the caller read earlier,
                    // for the same reason the title patch does it: two
                    // concurrent tag saves on one link must not lose each
                    // other's half.
                    let existing =
                        load_series_movie_link_tx(tx, &link_id)
                            .await?
                            .ok_or_else(|| {
                                AppError::not_found_reason(
                                    crate::error_reasons::ShowStoreReason::SeriesMovieLinkNotFound,
                                    format!("series movie link {link_id}"),
                                )
                            })?;
                    let mut tags = existing.tags.clone();
                    apply_user_tag_patch(&mut tags, &add, &remove)?;
                    replace_labels_tx(
                        tx,
                        LabelOwner::SeriesMovieLink,
                        &link_id,
                        &tags,
                        MissingLabels::Register(&add),
                    )
                    .await?;
                    tx.execute(
                        "UPDATE series_movie_links SET updated_at = {} WHERE id = {}",
                        &[SqlArg::Timestamp(Utc::now()), SqlArg::Text(link_id.clone())],
                    )
                    .await?;
                    load_series_movie_link_tx(tx, &link_id)
                        .await?
                        .ok_or_else(|| {
                            AppError::Repository("series movie tag patch returned no row".into())
                        })
                })
            },
        )
        .await
    }

    async fn list_collections_for_title(&self, title_id: &str) -> AppResult<Vec<Collection>> {
        list_collections_for_title_query(self.read_target(), title_id).await
    }

    async fn list_collection_external_ids(
        &self,
        collection_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>> {
        list_collection_external_ids_query(self.read_target(), collection_id).await
    }

    async fn list_external_ids_for_collections(
        &self,
        collection_ids: &[String],
    ) -> AppResult<Vec<ScopedExternalId>> {
        list_scoped_external_ids_query(
            self.read_target(),
            ExternalIdScope::Collection,
            collection_ids,
        )
        .await
    }

    async fn list_collections_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<Collection>>> {
        list_collections_for_titles_query(self.read_target(), title_ids).await
    }

    async fn get_collection_by_id(&self, collection_id: &str) -> AppResult<Option<Collection>> {
        get_collection_by_id_query(self.read_target(), collection_id).await
    }

    async fn get_collections_by_ids(&self, ids: &[String]) -> AppResult<Vec<Collection>> {
        get_collections_by_ids_query(self.read_target(), ids).await
    }

    async fn get_collection_by_ordered_path(
        &self,
        ordered_path: &str,
    ) -> AppResult<Option<Collection>> {
        get_collection_by_ordered_path_query(self.read_target(), ordered_path).await
    }

    async fn list_collections_by_ordered_paths(
        &self,
        ordered_paths: &[String],
    ) -> AppResult<Vec<Collection>> {
        list_collections_by_ordered_paths_query(self.read_target(), ordered_paths).await
    }

    async fn create_collection(&self, collection: Collection) -> AppResult<Collection> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_collection", move |tx| {
            let collection = collection.clone();
            Box::pin(async move {
                insert_collection_tx(tx, &collection).await?;
                Ok(collection)
            })
        })
        .await
    }

    async fn update_collection(
        &self,
        collection_id: &str,
        update: CollectionUpdate,
    ) -> AppResult<Collection> {
        let collection_id = collection_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "update_collection", move |tx| {
            let collection_id = collection_id.clone();
            let update = update.clone();
            Box::pin(async move {
                if collection_update_is_empty(&update) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ShowStoreReason::CollectionUpdateEmpty,
                        "at least one collection field must be provided",
                    ));
                }

                let mut collection =
                    load_collection_tx(tx, &collection_id)
                        .await?
                        .ok_or_else(|| {
                            AppError::not_found_reason(
                                crate::error_reasons::ShowStoreReason::CollectionNotFound,
                                format!("collection {collection_id}"),
                            )
                        })?;

                apply_collection_update(&mut collection, update);
                persist_collection_tx(tx, &collection).await?;
                Ok(collection)
            })
        })
        .await
    }

    async fn set_collection_episodes_monitored(
        &self,
        collection_id: &str,
        monitored: bool,
        skips: scryer_domain::EpisodeSkipPolicy,
    ) -> AppResult<()> {
        let collection_id = collection_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_collection_episodes_monitored",
            move |tx| {
                let collection_id = collection_id.clone();
                Box::pin(async move {
                    set_collection_episodes_monitored_tx(tx, &collection_id, monitored, skips).await
                })
            },
        )
        .await
    }

    async fn set_collections_monitored(
        &self,
        collection_ids: &[String],
        monitored: bool,
    ) -> AppResult<()> {
        let collection_ids = collection_ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "set_collections_monitored", move |tx| {
            let collection_ids = collection_ids.clone();
            Box::pin(
                async move { set_collections_monitored_tx(tx, &collection_ids, monitored).await },
            )
        })
        .await
    }

    async fn delete_collection(&self, collection_id: &str) -> AppResult<()> {
        let collection_id = collection_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_collection", move |tx| {
            let collection_id = collection_id.clone();
            Box::pin(async move { delete_collection_tx(tx, &collection_id).await })
        })
        .await
    }

    async fn delete_collections_for_title(&self, title_id: &str) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_collections_for_title", move |tx| {
            let title_id = title_id.clone();
            Box::pin(async move { delete_collections_for_title_tx(tx, &title_id).await })
        })
        .await
    }

    async fn list_episodes_for_collection(&self, collection_id: &str) -> AppResult<Vec<Episode>> {
        list_episodes_for_collection_query(self.read_target(), collection_id).await
    }

    async fn list_episodes_for_collections(
        &self,
        collection_ids: &[String],
    ) -> AppResult<Vec<Episode>> {
        list_episodes_for_collections_query(self.read_target(), collection_ids).await
    }

    async fn list_episodes_for_title(&self, title_id: &str) -> AppResult<Vec<Episode>> {
        list_episodes_for_title_query(self.read_target(), title_id).await
    }

    async fn shortest_episode_runtime_by_season(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<(Option<String>, i64)>> {
        shortest_episode_runtime_by_season_query(self.read_target(), title_id).await
    }

    async fn list_unmonitored_episode_ids(&self, title_id: &str) -> AppResult<Vec<String>> {
        list_unmonitored_episode_ids_query(self.read_target(), title_id).await
    }

    async fn list_episodes_for_titles(&self, title_ids: &[String]) -> AppResult<Vec<Episode>> {
        list_episodes_for_titles_query(self.read_target(), title_ids).await
    }

    async fn list_unmonitored_episode_ids_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        list_unmonitored_episode_ids_for_titles_query(self.read_target(), title_ids).await
    }

    async fn get_anime_numbering_bridge(
        &self,
        title_id: &str,
    ) -> AppResult<Option<AnimeNumberingBridge>> {
        self.bridge_cache
            .get_or_load(title_id, || {
                get_anime_numbering_bridge_query(self.read_target(), title_id)
            })
            .await
    }

    async fn replace_anime_numbering_bridge(
        &self,
        title_id: &str,
        bridge: Option<&AnimeNumberingBridge>,
    ) -> AppResult<()> {
        let cache_key = title_id.to_string();
        let title_id = title_id.to_string();
        let bridge = bridge.cloned();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_anime_numbering_bridge",
            move |tx| {
                let title_id = title_id.clone();
                let bridge = bridge.clone();
                Box::pin(async move {
                    replace_anime_numbering_bridge_tx(tx, &title_id, bridge.as_ref()).await?;
                    // The search projection carries the bridge's cour names, so
                    // it is restated in the same transaction: a release named
                    // after a cour has to find the title through the
                    // projection, which is the only index the resolver reads.
                    crate::media::titles::store::refresh_title_search_projection_tx(tx, &title_id)
                        .await
                })
            },
        )
        .await;
        // After the transaction, committed or not: a failed commit whose
        // outcome is unknown must not leave the old value cached.
        self.bridge_cache.invalidate(&cache_key);
        result
    }

    async fn get_followed_episode_order(
        &self,
        title_id: &str,
    ) -> AppResult<Option<NumberingBridgeSource>> {
        get_followed_episode_order_query(self.read_target(), title_id).await
    }

    async fn set_followed_episode_order(
        &self,
        title_id: &str,
        order: NumberingBridgeSource,
    ) -> AppResult<()> {
        let cache_key = title_id.to_string();
        let title_id = title_id.to_string();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_followed_episode_order",
            move |tx| {
                let title_id = title_id.clone();
                Box::pin(async move {
                    replace_followed_episode_order_tx(tx, &title_id, Some(order)).await
                })
            },
        )
        .await;
        self.bridge_cache.invalidate(&cache_key);
        result
    }

    async fn apply_episode_order_switch(
        &self,
        title_id: &str,
        switch: &EpisodeOrderSwitch,
    ) -> AppResult<()> {
        let cache_key = title_id.to_string();
        let title_id = title_id.to_string();
        let switch = Arc::new(switch.clone());
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "apply_episode_order_switch",
            move |tx| {
                let title_id = title_id.clone();
                let switch = Arc::clone(&switch);
                Box::pin(async move {
                    renumber_episodes_tx(tx, &title_id, &switch.renumbered).await?;
                    retire_episodes_tx(tx, &title_id, &switch.retired_episode_ids).await?;
                    displace_episodes_tx(tx, &title_id, &switch.displaced_episode_ids).await?;
                    replace_followed_episode_order_tx(tx, &title_id, switch.follows).await
                })
            },
        )
        .await;
        self.bridge_cache.invalidate(&cache_key);
        result
    }

    async fn list_episode_external_ids(
        &self,
        episode_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>> {
        list_episode_external_ids_query(self.read_target(), episode_id).await
    }

    async fn list_external_ids_for_episodes(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<ScopedExternalId>> {
        list_scoped_external_ids_query(self.read_target(), ExternalIdScope::Episode, episode_ids)
            .await
    }

    async fn list_episode_external_ids_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>> {
        list_episode_external_ids_for_title_query(self.read_target(), title_id).await
    }

    async fn get_episode_by_id(&self, episode_id: &str) -> AppResult<Option<Episode>> {
        get_episode_by_id_query(self.read_target(), episode_id).await
    }

    async fn get_episodes_by_ids(&self, ids: &[String]) -> AppResult<Vec<Episode>> {
        get_episodes_by_ids_query(self.read_target(), ids).await
    }

    async fn create_episode(&self, episode: Episode) -> AppResult<Episode> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_episode", move |tx| {
            let episode = episode.clone();
            Box::pin(async move {
                insert_episode_tx(tx, &episode).await?;
                Ok(episode)
            })
        })
        .await
    }

    async fn update_episode(&self, episode_id: &str, update: EpisodeUpdate) -> AppResult<Episode> {
        let episode_id = episode_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "update_episode", move |tx| {
            let episode_id = episode_id.clone();
            let update = update.clone();
            Box::pin(async move { update_episode_tx(tx, &episode_id, update).await })
        })
        .await
    }

    async fn apply_episode_writes(&self, writes: Vec<EpisodeWrite>) -> Vec<AppResult<Episode>> {
        let mut results = Vec::with_capacity(writes.len());
        for chunk in writes.chunks(EPISODE_WRITE_CHUNK) {
            let shared: Arc<[EpisodeWrite]> = Arc::from(chunk);
            let batched = SqlRuntime::run_in_transaction(
                &self.datastore,
                "apply_episode_writes",
                move |tx| {
                    let chunk = Arc::clone(&shared);
                    Box::pin(async move {
                        let mut applied = Vec::with_capacity(chunk.len());
                        for write in chunk.iter() {
                            applied.push(match write {
                                EpisodeWrite::Create(episode) => {
                                    insert_episode_tx(tx, episode).await?;
                                    episode.clone()
                                }
                                EpisodeWrite::Update { episode_id, update } => {
                                    update_episode_tx(tx, episode_id, update.clone()).await?
                                }
                            });
                        }
                        Ok(applied)
                    })
                },
            )
            .await;
            match batched {
                Ok(applied) => results.extend(applied.into_iter().map(Ok)),
                // One refused write fails the transaction for the whole
                // chunk. Replaying the chunk one write at a time lands every
                // other write and reports each failure for its own row.
                Err(_) => {
                    for write in chunk {
                        results.push(match write.clone() {
                            EpisodeWrite::Create(episode) => self.create_episode(episode).await,
                            EpisodeWrite::Update { episode_id, update } => {
                                self.update_episode(&episode_id, update).await
                            }
                        });
                    }
                }
            }
        }
        results
    }

    async fn set_episodes_monitored(
        &self,
        episode_ids: &[String],
        monitored: bool,
    ) -> AppResult<()> {
        let episode_ids = episode_ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "set_episodes_monitored", move |tx| {
            let episode_ids = episode_ids.clone();
            Box::pin(async move { set_episodes_monitored_tx(tx, &episode_ids, monitored).await })
        })
        .await
    }

    async fn delete_episode(&self, episode_id: &str) -> AppResult<()> {
        let episode_id = episode_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_episode", move |tx| {
            let episode_id = episode_id.clone();
            Box::pin(async move { delete_episode_tx(tx, &episode_id).await })
        })
        .await
    }

    async fn update_episode_image_urls(&self, updates: &[EpisodeImageUrlUpdate]) -> AppResult<u64> {
        if updates.is_empty() {
            return Ok(0);
        }
        let updates = updates.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "update_episode_image_urls", move |tx| {
            let updates = updates.clone();
            Box::pin(async move {
                let mut changed = 0_u64;
                for update in updates {
                    let rows = tx
                        .execute(
                            "UPDATE episodes
                                SET image_url = {}
                              WHERE id = {}
                                AND COALESCE(image_url, '') <> COALESCE({}, '')",
                            &[
                                SqlArg::OptText(update.image_url.clone()),
                                SqlArg::Text(update.episode_id.clone()),
                                SqlArg::OptText(update.image_url),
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

    async fn list_collection_poster_urls(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<CollectionPosterUrl>> {
        let mut posters = Vec::new();
        for chunk in title_ids.chunks(SQL_BIND_CHUNK) {
            let sql = format!(
                "SELECT title_id, id, poster_url
                   FROM collections
                  WHERE title_id IN ({})
                    AND poster_url IS NOT NULL
                    AND poster_url <> ''",
                bind_placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in
                SqlRuntime::fetch_all(SqlExec::Target(self.read_target()), &sql, &args).await?
            {
                posters.push(CollectionPosterUrl {
                    title_id: row.text("title_id")?,
                    collection_id: row.text("id")?,
                    poster_url: row.text("poster_url")?,
                });
            }
        }
        Ok(posters)
    }

    async fn update_collection_poster_urls(
        &self,
        updates: &[CollectionPosterUrlUpdate],
    ) -> AppResult<u64> {
        if updates.is_empty() {
            return Ok(0);
        }
        let updates = updates.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_collection_poster_urls",
            move |tx| {
                let updates = updates.clone();
                Box::pin(async move {
                    let mut changed = 0_u64;
                    for update in updates {
                        changed += tx
                            .execute(
                                "UPDATE collections
                                    SET poster_url = {}
                                  WHERE id = {}
                                    AND COALESCE(poster_url, '') <> {}",
                                &[
                                    SqlArg::Text(update.poster_url.clone()),
                                    SqlArg::Text(update.collection_id),
                                    SqlArg::Text(update.poster_url),
                                ],
                            )
                            .await?;
                    }
                    Ok(changed)
                })
            },
        )
        .await
    }

    async fn list_layout_season_assignments(
        &self,
        title_id: &str,
        numbering: &str,
    ) -> AppResult<Vec<scryer_domain::LayoutSeasonAssignment>> {
        let rows = SqlRuntime::fetch_all(
            SqlExec::Target(self.read_target()),
            "SELECT entry_key, season_number, anidb_id, anilist_id, mal_id \
             FROM title_library_layout_assignments \
             WHERE title_id = {} AND numbering = {} ORDER BY entry_key",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(numbering.to_string()),
            ],
        )
        .await?;
        rows.iter().map(decode_layout_assignment_row).collect()
    }

    async fn apply_episode_layouts(
        &self,
        title_id: &str,
        numbering: &str,
        rekeyed: &[scryer_domain::LayoutSeasonRekey],
        new_assignments: &[scryer_domain::LayoutSeasonAssignment],
        layouts: &[scryer_application::EpisodeLayoutWrite],
    ) -> AppResult<()> {
        if rekeyed.is_empty() && new_assignments.is_empty() && layouts.is_empty() {
            return Ok(());
        }
        let title_id = title_id.to_string();
        let numbering = numbering.to_string();
        let rekeyed = rekeyed.to_vec();
        let new_assignments = new_assignments.to_vec();
        let layouts = layouts.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "apply_episode_layouts", move |tx| {
            let title_id = title_id.clone();
            let numbering = numbering.clone();
            let rekeyed = rekeyed.clone();
            let new_assignments = new_assignments.clone();
            let mut layouts = layouts.clone();
            Box::pin(async move {
                rekey_layout_assignments_tx(tx, &title_id, &numbering, &rekeyed).await?;
                let now = Utc::now();
                for chunk in new_assignments.chunks(LAYOUT_ASSIGNMENT_CHUNK) {
                    let values = vec!["({}, {}, {}, {}, {}, {}, {}, {})"; chunk.len()].join(", ");
                    let mut args = Vec::with_capacity(chunk.len() * 8);
                    for assignment in chunk {
                        args.push(SqlArg::Text(title_id.clone()));
                        args.push(SqlArg::Text(numbering.clone()));
                        args.push(SqlArg::Text(assignment.entry_key.clone()));
                        args.push(SqlArg::I64(i64::from(assignment.season_number)));
                        args.push(SqlArg::OptI64(assignment.anidb_id));
                        args.push(SqlArg::OptI64(assignment.anilist_id));
                        args.push(SqlArg::OptI64(assignment.mal_id));
                        args.push(SqlArg::Timestamp(now));
                    }
                    // An entry frozen meanwhile keeps the number it has, and a
                    // number another entry holds stays with that entry.
                    let sql = format!(
                        "INSERT INTO title_library_layout_assignments \
                         (title_id, numbering, entry_key, season_number, \
                          anidb_id, anilist_id, mal_id, created_at) \
                         VALUES {values} \
                         ON CONFLICT DO NOTHING"
                    );
                    tx.execute(&sql, &args).await?;
                }
                if !new_assignments.is_empty() {
                    let stored = SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        "SELECT entry_key, season_number, anidb_id, anilist_id, mal_id \
                         FROM title_library_layout_assignments \
                         WHERE title_id = {} AND numbering = {}",
                        &[
                            SqlArg::Text(title_id.clone()),
                            SqlArg::Text(numbering.clone()),
                        ],
                    )
                    .await?
                    .iter()
                    .map(decode_layout_assignment_row)
                    .collect::<AppResult<Vec<_>>>()?;
                    let held = stored
                        .iter()
                        .map(|row| (row.entry_key.as_str(), row.season_number))
                        .collect::<std::collections::HashSet<_>>();
                    let lost = new_assignments
                        .iter()
                        .filter(|row| !held.contains(&(row.entry_key.as_str(), row.season_number)))
                        .map(|row| row.entry_key.clone())
                        .collect::<std::collections::HashSet<_>>();
                    if !lost.is_empty() {
                        for write in &mut layouts {
                            if write
                                .entry_key
                                .as_ref()
                                .is_some_and(|key| lost.contains(key))
                            {
                                write.layout = None;
                                write.entry_key = None;
                            }
                        }
                    }
                }
                // A file whose episode moves to other layout numbers no longer
                // follows the layout, so the title is no longer known to.
                if layout_pair_changes_for_filed_episodes_tx(tx, &title_id, &layouts).await? {
                    crate::media::titles::store::set_library_layout_applied_tx(
                        tx, &title_id, false,
                    )
                    .await?;
                }
                write_episode_layouts_tx(tx, &title_id, &layouts).await
            })
        })
        .await
    }

    async fn delete_episodes_for_title(&self, title_id: &str) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_episodes_for_title", move |tx| {
            let title_id = title_id.clone();
            Box::pin(async move { delete_episodes_for_title_tx(tx, &title_id).await })
        })
        .await
    }

    async fn find_episode_by_title_and_numbers(
        &self,
        title_id: &str,
        season_number: &str,
        episode_number: &str,
    ) -> AppResult<Option<Episode>> {
        find_episode_by_title_and_numbers_query(
            self.read_target(),
            title_id,
            season_number,
            episode_number,
        )
        .await
    }

    async fn find_episode_by_title_and_absolute_number(
        &self,
        title_id: &str,
        absolute_number: &str,
    ) -> AppResult<Option<Episode>> {
        find_episode_by_title_and_absolute_number_query(
            self.read_target(),
            title_id,
            absolute_number,
        )
        .await
    }

    async fn absolute_scale_for_title(&self, title_id: &str) -> AppResult<AbsoluteScale> {
        absolute_scale_for_title_query(self.read_target(), title_id).await
    }

    async fn list_primary_collection_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PrimaryCollectionSummary>> {
        list_primary_collection_summaries_query(self.read_target(), title_ids).await
    }

    async fn list_episodes_in_date_range(
        &self,
        start_date: &str,
        end_date: &str,
        library_ids: &[String],
        filter: &CalendarFilter,
    ) -> AppResult<Vec<CalendarEpisode>> {
        let dialect = title_catalog_dialect_for_datastore(&self.datastore);
        list_episodes_in_date_range_query(
            self.read_target(),
            start_date,
            end_date,
            library_ids,
            filter,
            dialect,
        )
        .await
    }

    async fn replace_anibridge_scoped_external_ids_for_title(
        &self,
        title_id: &str,
        collection_ids: Vec<ScopedExternalId>,
        episode_ids: Vec<ScopedExternalId>,
    ) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_anibridge_scoped_external_ids_for_title",
            move |tx| {
                let title_id = title_id.clone();
                let collection_ids = collection_ids.clone();
                let episode_ids = episode_ids.clone();
                Box::pin(async move {
                    replace_anibridge_scoped_external_ids_for_title_tx(
                        tx,
                        &title_id,
                        &collection_ids,
                        &episode_ids,
                    )
                    .await
                })
            },
        )
        .await
    }
}

async fn list_series_movie_links_for_title_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Vec<SeriesMovieLink>> {
    let sql = format!(
        "SELECT {SERIES_MOVIE_LINK_COLUMNS}
         FROM series_movie_links sml
         INNER JOIN movie_entities me ON me.id = sml.movie_entity_id
         WHERE sml.series_title_id = {{}}
         ORDER BY COALESCE(sml.narrative_order, ''), sml.created_at ASC, sml.id ASC"
    );
    let query_target = match &target {
        SqlTarget::Sqlite(pool) => SqlTarget::Sqlite(pool),
        SqlTarget::Postgres(pool) => SqlTarget::Postgres(pool),
    };
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(query_target),
        &sql,
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    let mut links = rows
        .iter()
        .map(row_to_series_movie_link)
        .collect::<AppResult<Vec<_>>>()?;
    attach_movie_entity_ratings(SqlExec::Target(target), &mut links).await?;
    Ok(links)
}

async fn list_series_movie_links_for_titles_query(
    target: SqlTarget<'_>,
    title_ids: &[String],
) -> AppResult<Vec<SeriesMovieLink>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let (title_ids, per_statement) = id_list_statements(
        title_ids,
        1,
        0,
        max_binds_for_target(target),
        SQL_BIND_CHUNK,
    );
    let mut links = Vec::new();
    for chunk in title_ids.chunks(per_statement) {
        links.extend(series_movie_links_statement(target, chunk).await?);
    }
    attach_movie_entity_ratings(SqlExec::Target(target), &mut links).await?;
    Ok(links)
}

/// One statement of [`list_series_movie_links_for_titles_query`].
async fn series_movie_links_statement(
    target: SqlTarget<'_>,
    title_ids: &[String],
) -> AppResult<Vec<SeriesMovieLink>> {
    let placeholders = bind_placeholders(title_ids.len());
    let sql = format!(
        "SELECT {SERIES_MOVIE_LINK_COLUMNS}
         FROM series_movie_links sml
         INNER JOIN movie_entities me ON me.id = sml.movie_entity_id
         WHERE sml.series_title_id IN ({placeholders})
         ORDER BY sml.series_title_id ASC, COALESCE(sml.narrative_order, ''), sml.created_at ASC, sml.id ASC"
    );
    let args = title_ids
        .iter()
        .cloned()
        .map(SqlArg::Text)
        .collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
    rows.iter().map(row_to_series_movie_link).collect()
}

/// The linked movies of series in `library_ids` that `probe` names by any of
/// their five ids. The movie ids carry no expression index, so this reads
/// the links of those libraries' series; the rows it returns are bounded by
/// the probe.
async fn list_catalog_owned_series_movies_matching_query(
    target: SqlTarget<'_>,
    library_ids: &[String],
    probe: &CatalogOwnedProbe,
) -> AppResult<Vec<CatalogOwnedSeriesMovieRecord>> {
    if library_ids.is_empty() || probe.values.is_empty() && probe.numeric_values.is_empty() {
        return Ok(Vec::new());
    }
    let postgres = matches!(target, SqlTarget::Postgres(_));
    let id_clauses = ["imdb_id", "tvdb_id", "tmdb_id", "mal_id", "anidb_id"]
        .iter()
        .map(|column| owned_probe::probe_id_match_clause(postgres, &format!("me.{column}")))
        .collect::<Vec<_>>()
        .join("\n               OR ");
    let library_placeholders = bind_placeholders(library_ids.len());
    let sql = format!(
        "WITH {ctes}
         SELECT DISTINCT me.imdb_id AS imdb_id, me.tvdb_id AS tvdb_id, me.tmdb_id AS tmdb_id,
                me.mal_id AS mal_id, me.anidb_id AS anidb_id
         FROM series_movie_links sml
         INNER JOIN titles series ON series.id = sml.series_title_id
         INNER JOIN movie_entities me ON me.id = sml.movie_entity_id
         WHERE series.library_id IN ({library_placeholders})
           AND ({id_clauses})",
        ctes = owned_probe::probe_ctes(postgres),
    );
    let args = owned_probe::probe_args(probe)
        .into_iter()
        .chain(library_ids.iter().cloned().map(SqlArg::Text))
        .collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
    rows.iter()
        .map(|row| {
            Ok(CatalogOwnedSeriesMovieRecord {
                imdb_id: row.opt_text("imdb_id")?,
                tvdb_id: row.opt_text("tvdb_id")?,
                tmdb_id: row.opt_text("tmdb_id")?,
                mal_id: row.opt_text("mal_id")?,
                anidb_id: row.opt_text("anidb_id")?,
            })
        })
        .collect()
}

fn movie_entity_external_id_column(source: &str) -> Option<&'static str> {
    match source.trim().to_ascii_lowercase().as_str() {
        "imdb" => Some("imdb_id"),
        "tvdb" | "tvdb_movie" => Some("tvdb_id"),
        "tmdb" | "tmdb_movie" => Some("tmdb_id"),
        "mal" | "myanimelist" => Some("mal_id"),
        "anidb" => Some("anidb_id"),
        _ => None,
    }
}

async fn list_series_movie_external_id_lookup_matches_query(
    target: SqlTarget<'_>,
    library_ids: &[String],
    lookups: &[TitleExternalIdLookup],
) -> AppResult<Vec<SeriesMovieExternalIdLookupMatch>> {
    if library_ids.is_empty() || lookups.is_empty() {
        return Ok(Vec::new());
    }

    // Keep each provider in its own query so the matching movie_entities ID index remains usable.
    let mut lookup_indexes_by_column_and_id =
        HashMap::<&'static str, HashMap<String, Vec<usize>>>::new();
    for lookup in lookups {
        let Some(column) = movie_entity_external_id_column(&lookup.source) else {
            continue;
        };
        let external_id = lookup.external_id.trim();
        if external_id.is_empty() {
            continue;
        }
        lookup_indexes_by_column_and_id
            .entry(column)
            .or_default()
            .entry(external_id.to_string())
            .or_default()
            .push(lookup.lookup_index);
    }

    let library_placeholders = bind_placeholders(library_ids.len());
    let mut matched_lookup_indexes = BTreeSet::new();
    for (column, lookup_indexes_by_id) in lookup_indexes_by_column_and_id {
        let external_ids = lookup_indexes_by_id.keys().cloned().collect::<Vec<_>>();
        let external_id_placeholders = bind_placeholders(external_ids.len());
        let sql = format!(
            "SELECT DISTINCT me.{column} AS external_id
             FROM movie_entities me
             INNER JOIN series_movie_links sml ON sml.movie_entity_id = me.id
             INNER JOIN titles parent ON parent.id = sml.series_title_id
             WHERE parent.library_id IN ({library_placeholders})
               AND me.{column} IS NOT NULL
               AND me.{column} <> ''
               AND me.{column} IN ({external_id_placeholders})"
        );
        let args = library_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .chain(external_ids.into_iter().map(SqlArg::Text))
            .collect::<Vec<_>>();
        let execution_target = match &target {
            SqlTarget::Sqlite(pool) => SqlTarget::Sqlite(pool),
            SqlTarget::Postgres(pool) => SqlTarget::Postgres(pool),
        };
        for row in SqlRuntime::fetch_all(SqlExec::Target(execution_target), &sql, &args).await? {
            let external_id = row.text("external_id")?;
            if let Some(lookup_indexes) = lookup_indexes_by_id.get(&external_id) {
                matched_lookup_indexes.extend(lookup_indexes.iter().copied());
            }
        }
    }

    Ok(matched_lookup_indexes
        .into_iter()
        .map(|lookup_index| SeriesMovieExternalIdLookupMatch { lookup_index })
        .collect())
}

/// The links whose movie has one of `tmdb_ids`, through
/// `idx_movie_entities_tmdb_id` and `idx_series_movie_links_movie`. The
/// predicate repeats the partial index's own condition so SQLite can use it
/// with bound ids.
async fn list_series_movie_links_by_movie_tmdb_ids_query(
    target: SqlTarget<'_>,
    tmdb_ids: &[String],
) -> AppResult<Vec<SeriesMovieTmdbMatch>> {
    let tmdb_ids = tmdb_ids
        .iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if tmdb_ids.is_empty() {
        return Ok(Vec::new());
    }
    let (tmdb_ids, per_statement) = id_list_statements(
        &tmdb_ids,
        1,
        0,
        max_binds_for_target(target),
        SQL_BIND_CHUNK,
    );
    let mut matches = Vec::new();
    for chunk in tmdb_ids.chunks(per_statement) {
        let sql = format!(
            "SELECT sml.id AS link_id, sml.series_title_id AS series_title_id,
                    me.tmdb_id AS tmdb_id
             FROM movie_entities me
             INNER JOIN series_movie_links sml ON sml.movie_entity_id = me.id
             WHERE me.tmdb_id IS NOT NULL
               AND me.tmdb_id <> ''
               AND me.tmdb_id IN ({})
             ORDER BY sml.series_title_id ASC, sml.id ASC",
            bind_placeholders(chunk.len())
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let execution_target = match &target {
            SqlTarget::Sqlite(pool) => SqlTarget::Sqlite(pool),
            SqlTarget::Postgres(pool) => SqlTarget::Postgres(pool),
        };
        for row in SqlRuntime::fetch_all(SqlExec::Target(execution_target), &sql, &args).await? {
            matches.push(SeriesMovieTmdbMatch {
                series_movie_link_id: row.text("link_id")?,
                series_title_id: row.text("series_title_id")?,
                tmdb_id: row.text("tmdb_id")?,
            });
        }
    }
    Ok(matches)
}

/// The hard-linked film pairs that involve any of `title_ids`, on either side:
/// as the series title through `idx_series_movie_links_title` and as the
/// movie title through `idx_series_movie_links_linked_movie_title`.
async fn list_film_file_links_for_titles_query(
    target: SqlTarget<'_>,
    title_ids: &[String],
) -> AppResult<Vec<FilmFileLink>> {
    let title_ids = title_ids
        .iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let (title_ids, per_statement) = id_list_statements(
        &title_ids,
        2,
        0,
        max_binds_for_target(target),
        SQL_BIND_CHUNK,
    );
    let mut links = BTreeMap::new();
    for chunk in title_ids.chunks(per_statement) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!(
            "SELECT id, series_title_id, linked_movie_title_id, file_link_state,
                    file_link_reason, file_linked_at
             FROM series_movie_links
             WHERE linked_movie_title_id IS NOT NULL
               AND (series_title_id IN ({placeholders})
                    OR linked_movie_title_id IN ({placeholders}))
             ORDER BY id ASC"
        );
        let args = chunk
            .iter()
            .chain(chunk.iter())
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        let execution_target = match &target {
            SqlTarget::Sqlite(pool) => SqlTarget::Sqlite(pool),
            SqlTarget::Postgres(pool) => SqlTarget::Postgres(pool),
        };
        for row in SqlRuntime::fetch_all(SqlExec::Target(execution_target), &sql, &args).await? {
            let Some(movie_title_id) = row.opt_text("linked_movie_title_id")? else {
                continue;
            };
            let state = row
                .opt_text("file_link_state")?
                .as_deref()
                .and_then(FilmFileLinkState::parse)
                .unwrap_or(FilmFileLinkState::Broken);
            let id = row.text("id")?;
            links.insert(
                id.clone(),
                FilmFileLink {
                    series_movie_link_id: id,
                    series_title_id: row.text("series_title_id")?,
                    movie_title_id,
                    state,
                    reason: row.opt_text("file_link_reason")?,
                    linked_at: row.opt_text("file_linked_at")?,
                },
            );
        }
    }
    Ok(links.into_values().collect())
}

async fn get_series_movie_link_by_id_query(
    target: SqlTarget<'_>,
    link_id: &str,
) -> AppResult<Option<SeriesMovieLink>> {
    let sql = format!(
        "SELECT {SERIES_MOVIE_LINK_COLUMNS}
         FROM series_movie_links sml
         INNER JOIN movie_entities me ON me.id = sml.movie_entity_id
         WHERE sml.id = {{}}
         LIMIT 1"
    );
    let query_target = match &target {
        SqlTarget::Sqlite(pool) => SqlTarget::Sqlite(pool),
        SqlTarget::Postgres(pool) => SqlTarget::Postgres(pool),
    };
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(query_target),
        &sql,
        &[SqlArg::Text(link_id.to_string())],
    )
    .await?;
    let mut link = row.as_ref().map(row_to_series_movie_link).transpose()?;
    if let Some(link) = &mut link {
        attach_movie_entity_ratings(SqlExec::Target(target), std::slice::from_mut(link)).await?;
    }
    Ok(link)
}

async fn find_series_movie_link_by_legacy_collection_id_query(
    target: SqlTarget<'_>,
    collection_id: &str,
) -> AppResult<Option<SeriesMovieLink>> {
    let sql = format!(
        "SELECT {SERIES_MOVIE_LINK_COLUMNS}
         FROM series_movie_links sml
         INNER JOIN movie_entities me ON me.id = sml.movie_entity_id
         WHERE sml.legacy_collection_id = {{}}
         LIMIT 1"
    );
    let query_target = match &target {
        SqlTarget::Sqlite(pool) => SqlTarget::Sqlite(pool),
        SqlTarget::Postgres(pool) => SqlTarget::Postgres(pool),
    };
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(query_target),
        &sql,
        &[SqlArg::Text(collection_id.to_string())],
    )
    .await?;
    let mut link = row.as_ref().map(row_to_series_movie_link).transpose()?;
    if let Some(link) = &mut link {
        attach_movie_entity_ratings(SqlExec::Target(target), std::slice::from_mut(link)).await?;
    }
    Ok(link)
}

async fn upsert_series_movie_link_tx(
    tx: &mut SqlTx<'_>,
    mut link: SeriesMovieLink,
) -> AppResult<SeriesMovieLink> {
    let movie_id = find_existing_movie_entity_id_tx(tx, &link.movie)
        .await?
        .unwrap_or_else(|| link.movie.id.clone());
    link.movie.id = movie_id.clone();
    upsert_movie_entity_tx(tx, &link.movie).await?;

    if let Some(existing_link_id) =
        find_existing_series_movie_link_id_tx(tx, &link.series_title_id, &movie_id).await?
    {
        link.id = existing_link_id;
        if let Some(existing) = load_series_movie_link_tx(tx, &link.id).await? {
            if link.monitoring_override.is_none() {
                link.monitoring_override = existing.monitoring_override;
            }
            if let Some(monitored) = link.monitoring_override {
                link.monitored = monitored;
            }
        }
    }

    // The insert below also lands on a link that has this id under another
    // series or movie, and that one is not new either.
    let is_new = !link.tags.is_empty()
        && SqlRuntime::fetch_optional(
            SqlExec::Tx(tx),
            "SELECT id FROM series_movie_links WHERE id = {}",
            &[SqlArg::Text(link.id.clone())],
        )
        .await?
        .is_none();

    tx.execute(
        "INSERT INTO series_movie_links (
             id, series_title_id, movie_entity_id, placement, narrative_order, after_season,
             before_season, linked_episode_id, association_confidence, continuity_status,
             movie_form, confidence, signal_summary, source, monitoring_override, metadata_active,
             monitored, legacy_collection_id, created_at, updated_at
         ) VALUES (
             {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}
         )
         ON CONFLICT(id) DO UPDATE SET
             series_title_id = excluded.series_title_id,
             movie_entity_id = excluded.movie_entity_id,
             placement = excluded.placement,
             narrative_order = excluded.narrative_order,
             after_season = excluded.after_season,
             before_season = excluded.before_season,
             linked_episode_id = excluded.linked_episode_id,
             association_confidence = excluded.association_confidence,
             continuity_status = excluded.continuity_status,
             movie_form = excluded.movie_form,
             confidence = excluded.confidence,
             signal_summary = excluded.signal_summary,
             source = excluded.source,
             monitoring_override = excluded.monitoring_override,
             metadata_active = excluded.metadata_active,
             monitored = excluded.monitored,
             legacy_collection_id = COALESCE(excluded.legacy_collection_id, series_movie_links.legacy_collection_id),
             updated_at = excluded.updated_at",
        // Labels are not written here. This upsert is the metadata-sync
        // write, and operator label membership is not something a provider
        // reports. Only a link this call creates takes the labels it came
        // with; an existing one keeps what the operator left, also nothing.
        &[
            SqlArg::Text(link.id.clone()),
            SqlArg::Text(link.series_title_id.clone()),
            SqlArg::Text(movie_id),
            SqlArg::OptText(link.placement.clone()),
            SqlArg::OptText(link.narrative_order.clone()),
            SqlArg::OptI32(link.after_season),
            SqlArg::OptI32(link.before_season),
            SqlArg::OptText(link.linked_episode_id.clone()),
            SqlArg::OptText(link.association_confidence.clone()),
            SqlArg::OptText(link.continuity_status.clone()),
            SqlArg::OptText(link.movie_form.clone()),
            SqlArg::OptText(link.confidence.clone()),
            SqlArg::OptText(link.signal_summary.clone()),
            SqlArg::OptText(link.source.clone()),
            SqlArg::OptBool(link.monitoring_override),
            SqlArg::Bool(link.metadata_active),
            SqlArg::Bool(link.monitored),
            SqlArg::OptText(link.legacy_collection_id.clone()),
            SqlArg::Timestamp(link.created_at),
            SqlArg::Timestamp(link.updated_at),
        ],
    )
    .await?;
    if is_new {
        replace_labels_tx(
            tx,
            LabelOwner::SeriesMovieLink,
            &link.id,
            &link.tags,
            MissingLabels::Register(&link.tags),
        )
        .await?;
    }

    load_series_movie_link_tx(tx, &link.id)
        .await?
        .ok_or_else(|| AppError::Repository("series movie link upsert returned no row".into()))
}

async fn upsert_movie_entity_tx(tx: &mut SqlTx<'_>, movie: &MovieEntity) -> AppResult<()> {
    tx.execute(
        "INSERT INTO movie_entities (
             id, title, sort_title, slug, year, overview, poster_url, background_url, language,
             runtime_minutes, content_status, studio, digital_release_date,
             imdb_id, tvdb_id, tmdb_id, mal_id, anidb_id, created_at, updated_at
         ) VALUES (
             {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}
         )
         ON CONFLICT(id) DO UPDATE SET
             title = excluded.title,
             sort_title = excluded.sort_title,
             slug = excluded.slug,
             year = excluded.year,
             overview = excluded.overview,
             poster_url = excluded.poster_url,
             background_url = excluded.background_url,
             language = excluded.language,
             runtime_minutes = excluded.runtime_minutes,
             content_status = excluded.content_status,
             studio = excluded.studio,
             digital_release_date = excluded.digital_release_date,
             imdb_id = COALESCE(excluded.imdb_id, movie_entities.imdb_id),
             tvdb_id = COALESCE(excluded.tvdb_id, movie_entities.tvdb_id),
             tmdb_id = COALESCE(excluded.tmdb_id, movie_entities.tmdb_id),
             mal_id = COALESCE(excluded.mal_id, movie_entities.mal_id),
             anidb_id = COALESCE(excluded.anidb_id, movie_entities.anidb_id),
             updated_at = excluded.updated_at",
        &[
            SqlArg::Text(movie.id.clone()),
            SqlArg::Text(movie.title.clone()),
            SqlArg::OptText(movie.sort_title.clone()),
            SqlArg::OptText(movie.slug.clone()),
            SqlArg::OptI32(movie.year),
            SqlArg::OptText(movie.overview.clone()),
            SqlArg::OptText(movie.poster_url.clone()),
            SqlArg::OptText(movie.background_url.clone()),
            SqlArg::OptText(movie.language.clone()),
            SqlArg::OptI32(movie.runtime_minutes),
            SqlArg::OptText(movie.content_status.clone()),
            SqlArg::OptText(movie.studio.clone()),
            SqlArg::OptText(movie.digital_release_date.clone()),
            SqlArg::OptText(movie.imdb_id.clone()),
            SqlArg::OptText(movie.tvdb_id.clone()),
            SqlArg::OptText(movie.tmdb_id.clone()),
            SqlArg::OptText(movie.mal_id.clone()),
            SqlArg::OptText(movie.anidb_id.clone()),
            SqlArg::Timestamp(movie.created_at),
            SqlArg::Timestamp(movie.updated_at),
        ],
    )
    .await?;
    if let Some(ratings) = &movie.ratings {
        replace_movie_entity_metadata_ratings_tx(tx, &movie.id, ratings).await?;
    }
    if let Some(credits) = &movie.credits {
        replace_movie_entity_credits_tx(tx, &movie.id, credits).await?;
    }
    Ok(())
}

async fn find_existing_movie_entity_id_tx(
    tx: &mut SqlTx<'_>,
    movie: &MovieEntity,
) -> AppResult<Option<String>> {
    for (column, value) in [
        ("tvdb_id", movie.tvdb_id.as_deref()),
        ("tmdb_id", movie.tmdb_id.as_deref()),
        ("imdb_id", movie.imdb_id.as_deref()),
        ("mal_id", movie.mal_id.as_deref()),
        ("anidb_id", movie.anidb_id.as_deref()),
    ] {
        let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
            continue;
        };
        let sql = format!("SELECT id FROM movie_entities WHERE {column} = {{}} LIMIT 1");
        if let Some(row) =
            SqlRuntime::fetch_optional(SqlExec::Tx(tx), &sql, &[SqlArg::Text(value.to_string())])
                .await?
        {
            return row.opt_text("id");
        }
    }

    let title = movie.title.trim();
    if title.is_empty() {
        return Ok(None);
    }
    let (sql, args) = if let Some(year) = movie.year {
        (
            "SELECT id FROM movie_entities WHERE lower(title) = lower({}) AND year = {} LIMIT 1",
            vec![SqlArg::Text(title.to_string()), SqlArg::I32(year)],
        )
    } else {
        (
            "SELECT id FROM movie_entities WHERE lower(title) = lower({}) AND year IS NULL LIMIT 1",
            vec![SqlArg::Text(title.to_string())],
        )
    };
    let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx), sql, &args).await?;
    row.as_ref().map(|row| row.text("id")).transpose()
}

async fn find_existing_series_movie_link_id_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    movie_id: &str,
) -> AppResult<Option<String>> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM series_movie_links WHERE series_title_id = {} AND movie_entity_id = {} LIMIT 1",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(movie_id.to_string()),
        ],
    )
    .await?;
    row.as_ref().map(|row| row.text("id")).transpose()
}

async fn load_series_movie_link_tx(
    tx: &mut SqlTx<'_>,
    link_id: &str,
) -> AppResult<Option<SeriesMovieLink>> {
    let sql = format!(
        "SELECT {SERIES_MOVIE_LINK_COLUMNS}
         FROM series_movie_links sml
         INNER JOIN movie_entities me ON me.id = sml.movie_entity_id
         WHERE sml.id = {{}}
         LIMIT 1"
    );
    let row =
        SqlRuntime::fetch_optional(SqlExec::Tx(tx), &sql, &[SqlArg::Text(link_id.to_string())])
            .await?;
    let mut link = row.as_ref().map(row_to_series_movie_link).transpose()?;
    if let Some(link) = &mut link {
        attach_movie_entity_ratings(SqlExec::Tx(tx), std::slice::from_mut(link)).await?;
    }
    Ok(link)
}

/// Whether [`delete_stale_series_movie_links_tx`] would match a row: the
/// title has an anibridge link that is not retained. A title's links are few
/// and read through the title index; the retained ids are compared here
/// rather than bound, so the read has one bind however many are retained.
async fn has_stale_series_movie_links_query(
    target: SqlTarget<'_>,
    title_id: &str,
    retained_link_ids: &[String],
) -> AppResult<bool> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        "SELECT id FROM series_movie_links
         WHERE series_title_id = {} AND COALESCE(source, '') = 'anibridge'",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    let retained: HashSet<&str> = retained_link_ids.iter().map(String::as_str).collect();
    for row in &rows {
        if !retained.contains(row.text("id")?.as_str()) {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn delete_stale_series_movie_links_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    retained_link_ids: &[String],
) -> AppResult<()> {
    let now = chrono::Utc::now();
    if retained_link_ids.is_empty() {
        tx.execute(
            "UPDATE series_movie_links
             SET metadata_active = {},
                 monitored = CASE WHEN monitoring_override IS NULL THEN {} ELSE monitored END,
                 updated_at = {}
             WHERE series_title_id = {} AND COALESCE(source, '') = 'anibridge'",
            &[
                SqlArg::Bool(false),
                SqlArg::Bool(false),
                SqlArg::Timestamp(now),
                SqlArg::Text(title_id.to_string()),
            ],
        )
        .await?;
        return Ok(());
    }

    let placeholders = bind_placeholders(retained_link_ids.len());
    let sql = format!(
        "UPDATE series_movie_links
         SET metadata_active = {{}},
             monitored = CASE WHEN monitoring_override IS NULL THEN {{}} ELSE monitored END,
             updated_at = {{}}
         WHERE series_title_id = {{}}
           AND COALESCE(source, '') = 'anibridge'
           AND id NOT IN ({placeholders})"
    );
    let mut args = Vec::with_capacity(retained_link_ids.len() + 4);
    args.push(SqlArg::Bool(false));
    args.push(SqlArg::Bool(false));
    args.push(SqlArg::Timestamp(now));
    args.push(SqlArg::Text(title_id.to_string()));
    args.extend(retained_link_ids.iter().cloned().map(SqlArg::Text));
    tx.execute(&sql, &args).await?;
    Ok(())
}

async fn list_collections_for_title_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Vec<Collection>> {
    let sql = format!(
        "SELECT {COLLECTION_COLUMNS} FROM collections WHERE title_id = {{}} ORDER BY collection_index ASC, id ASC"
    );
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        &sql,
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter().map(row_to_collection).collect()
}

async fn list_collection_external_ids_query(
    target: SqlTarget<'_>,
    collection_id: &str,
) -> AppResult<Vec<ScopedExternalId>> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        "SELECT collection_id AS scope_id, source, external_id, provenance, source_scope \
         FROM collection_external_ids WHERE collection_id = {} \
         ORDER BY source ASC, external_id ASC, source_scope ASC",
        &[SqlArg::Text(collection_id.to_string())],
    )
    .await?;
    rows.iter().map(row_to_scoped_external_id).collect()
}

/// What a scoped external id belongs to.
#[derive(Clone, Copy)]
enum ExternalIdScope {
    Collection,
    Episode,
}

/// The external ids of many collections or episodes: each one's rows as
/// [`list_collection_external_ids_query`] or
/// [`list_episode_external_ids_query`] returns them.
async fn list_scoped_external_ids_query(
    target: SqlTarget<'_>,
    scope: ExternalIdScope,
    scope_ids: &[String],
) -> AppResult<Vec<ScopedExternalId>> {
    if scope_ids.is_empty() {
        return Ok(Vec::new());
    }
    let (table, column) = match scope {
        ExternalIdScope::Collection => ("collection_external_ids", "collection_id"),
        ExternalIdScope::Episode => ("episode_external_ids", "episode_id"),
    };
    // A split list is distinct, so each scope's rows come from one statement.
    let (scope_ids, per_statement) = id_list_statements(
        scope_ids,
        1,
        0,
        max_binds_for_target(target),
        SQL_BIND_CHUNK,
    );
    let mut external_ids = Vec::new();
    for chunk in scope_ids.chunks(per_statement) {
        let sql = format!(
            "SELECT {column} AS scope_id, source, external_id, provenance, source_scope \
             FROM {table} WHERE {column} IN ({}) \
             ORDER BY {column} ASC, source ASC, external_id ASC, source_scope ASC",
            bind_placeholders(chunk.len())
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        for row in &SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await? {
            external_ids.push(row_to_scoped_external_id(row)?);
        }
    }
    Ok(external_ids)
}

async fn list_collections_for_titles_query(
    target: SqlTarget<'_>,
    title_ids: &[String],
) -> AppResult<HashMap<String, Vec<Collection>>> {
    if title_ids.is_empty() {
        return Ok(HashMap::new());
    }

    // A split list is distinct, so each title's collections come from one
    // statement in its own order.
    let (title_ids, per_statement) = id_list_statements(
        title_ids,
        1,
        0,
        max_binds_for_target(target),
        SQL_BIND_CHUNK,
    );
    let mut grouped = HashMap::<String, Vec<Collection>>::new();
    for chunk in title_ids.chunks(per_statement) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!(
            "SELECT {COLLECTION_COLUMNS} FROM collections WHERE title_id IN ({placeholders}) ORDER BY title_id ASC, collection_index ASC, id ASC"
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
        for row in &rows {
            let collection = row_to_collection(row)?;
            grouped
                .entry(collection.title_id.clone())
                .or_default()
                .push(collection);
        }
    }

    Ok(grouped)
}

async fn list_primary_collection_summaries_query(
    target: SqlTarget<'_>,
    title_ids: &[String],
) -> AppResult<Vec<PrimaryCollectionSummary>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }

    let placeholders = bind_placeholders(title_ids.len());
    let sql = format!(
        "SELECT title_id, collection_type, collection_index, label, ordered_path FROM collections \
         WHERE title_id IN ({placeholders}) AND (collection_index = '0' OR collection_type = 'movie')"
    );
    let args = title_ids
        .iter()
        .cloned()
        .map(SqlArg::Text)
        .collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;

    let mut candidates = rows
        .iter()
        .map(summary_candidate_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    candidates.sort_by_key(summary_candidate_sort_key);

    let mut seen = HashSet::new();
    let mut summaries = Vec::new();
    for candidate in candidates {
        if seen.contains(candidate.title_id.as_str()) {
            continue;
        }
        if !summary_candidate_should_include(&candidate) {
            continue;
        }
        seen.insert(candidate.title_id.clone());
        summaries.push(PrimaryCollectionSummary {
            title_id: candidate.title_id,
            label: candidate.label,
            ordered_path: candidate.ordered_path,
        });
    }

    Ok(summaries)
}

async fn get_collection_by_id_query(
    target: SqlTarget<'_>,
    collection_id: &str,
) -> AppResult<Option<Collection>> {
    let sql = format!("SELECT {COLLECTION_COLUMNS} FROM collections WHERE id = {{}}");
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(target),
        &sql,
        &[SqlArg::Text(collection_id.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_collection).transpose()
}

async fn get_collections_by_ids_query(
    target: SqlTarget<'_>,
    ids: &[String],
) -> AppResult<Vec<Collection>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = bind_placeholders(ids.len());
    let sql = format!("SELECT {COLLECTION_COLUMNS} FROM collections WHERE id IN ({placeholders})");
    let args = ids.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
    rows.iter().map(row_to_collection).collect()
}

async fn get_collection_by_ordered_path_query(
    target: SqlTarget<'_>,
    ordered_path: &str,
) -> AppResult<Option<Collection>> {
    let sql = format!(
        "SELECT {COLLECTION_COLUMNS} FROM collections WHERE ordered_path = {{}} ORDER BY id ASC LIMIT 1"
    );
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(target),
        &sql,
        &[SqlArg::Text(ordered_path.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_collection).transpose()
}

async fn list_collections_by_ordered_paths_query(
    target: SqlTarget<'_>,
    ordered_paths: &[String],
) -> AppResult<Vec<Collection>> {
    if ordered_paths.is_empty() {
        return Ok(Vec::new());
    }
    let mut collections = Vec::new();
    for chunk in ordered_paths.chunks(SQL_BIND_CHUNK) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!(
            "SELECT {COLLECTION_COLUMNS} FROM collections WHERE ordered_path IN ({placeholders}) ORDER BY id ASC"
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
        for row in &rows {
            collections.push(row_to_collection(row)?);
        }
    }
    Ok(collections)
}

async fn list_episodes_for_collection_query(
    target: SqlTarget<'_>,
    collection_id: &str,
) -> AppResult<Vec<Episode>> {
    let sql = format!(
        "SELECT {EPISODE_COLUMNS} FROM episodes WHERE collection_id = {{}} ORDER BY episode_number ASC, id ASC"
    );
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        &sql,
        &[SqlArg::Text(collection_id.to_string())],
    )
    .await?;
    rows.iter().map(row_to_episode).collect()
}

async fn list_episodes_for_collections_query(
    target: SqlTarget<'_>,
    collection_ids: &[String],
) -> AppResult<Vec<Episode>> {
    if collection_ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = bind_placeholders(collection_ids.len());
    let sql = format!(
        "SELECT {EPISODE_COLUMNS} FROM episodes WHERE collection_id IN ({placeholders}) ORDER BY collection_id ASC, episode_number ASC, id ASC"
    );
    let args = collection_ids
        .iter()
        .cloned()
        .map(SqlArg::Text)
        .collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
    rows.iter().map(row_to_episode).collect()
}

/// Per title, the same order `list_episodes_for_title_query` returns.
async fn list_episodes_for_titles_query(
    target: SqlTarget<'_>,
    title_ids: &[String],
) -> AppResult<Vec<Episode>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let (title_ids, per_statement) = id_list_statements(
        title_ids,
        1,
        0,
        max_binds_for_target(target),
        SQL_BIND_CHUNK,
    );
    let mut episodes = Vec::new();
    for chunk in title_ids.chunks(per_statement) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!(
            "SELECT {EPISODE_COLUMNS} FROM episodes WHERE title_id IN ({placeholders}) ORDER BY title_id ASC, season_number ASC, episode_number ASC, id ASC"
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
        for row in &rows {
            episodes.push(row_to_episode(row)?);
        }
    }
    Ok(episodes)
}

async fn list_unmonitored_episode_ids_for_titles_query(
    target: SqlTarget<'_>,
    title_ids: &[String],
) -> AppResult<Vec<String>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let (title_ids, per_statement) = id_list_statements(
        title_ids,
        1,
        1,
        max_binds_for_target(target),
        SQL_BIND_CHUNK,
    );
    let mut ids = Vec::new();
    for chunk in title_ids.chunks(per_statement) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!(
            "SELECT id FROM episodes WHERE title_id IN ({placeholders}) AND monitored = {{}}"
        );
        let mut args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        args.push(SqlArg::Bool(false));
        for row in SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await? {
            ids.push(row.text("id")?);
        }
    }
    Ok(ids)
}

async fn list_unmonitored_episode_ids_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Vec<String>> {
    SqlRuntime::fetch_all(
        SqlExec::Target(target),
        "SELECT id FROM episodes WHERE title_id = {} AND monitored = {}",
        &[SqlArg::Text(title_id.to_string()), SqlArg::Bool(false)],
    )
    .await?
    .iter()
    .map(|row| row.text("id"))
    .collect()
}

async fn list_episodes_for_title_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Vec<Episode>> {
    let sql = format!(
        "SELECT {EPISODE_COLUMNS} FROM episodes WHERE title_id = {{}} ORDER BY season_number ASC, episode_number ASC, id ASC"
    );
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        &sql,
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter().map(row_to_episode).collect()
}

/// One grouped read over the title's episodes, served by the
/// `(title_id, season_number)` index: one row per season.
async fn shortest_episode_runtime_by_season_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Vec<(Option<String>, i64)>> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        "SELECT season_number, MIN(duration_seconds) AS shortest FROM episodes \
         WHERE title_id = {} AND duration_seconds > 0 GROUP BY season_number",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| Ok((row.opt_text("season_number")?, row.i64("shortest")?)))
        .collect()
}

async fn list_episode_external_ids_query(
    target: SqlTarget<'_>,
    episode_id: &str,
) -> AppResult<Vec<ScopedExternalId>> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        "SELECT episode_id AS scope_id, source, external_id, provenance, source_scope \
         FROM episode_external_ids WHERE episode_id = {} \
         ORDER BY source ASC, external_id ASC, source_scope ASC",
        &[SqlArg::Text(episode_id.to_string())],
    )
    .await?;
    rows.iter().map(row_to_scoped_external_id).collect()
}

/// [`list_episode_external_ids_query`] for every episode of a title at once.
/// Rows are selected by the episode they belong to, exactly as the
/// per-episode query selects them, rather than by the row's own `title_id`.
async fn list_episode_external_ids_for_title_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Vec<ScopedExternalId>> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Target(target),
        "SELECT episode_id AS scope_id, source, external_id, provenance, source_scope \
         FROM episode_external_ids \
         WHERE episode_id IN (SELECT id FROM episodes WHERE title_id = {}) \
         ORDER BY episode_id ASC, source ASC, external_id ASC, source_scope ASC",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter().map(row_to_scoped_external_id).collect()
}

async fn get_episode_by_id_query(
    target: SqlTarget<'_>,
    episode_id: &str,
) -> AppResult<Option<Episode>> {
    let sql = format!("SELECT {EPISODE_COLUMNS} FROM episodes WHERE id = {{}}");
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(target),
        &sql,
        &[SqlArg::Text(episode_id.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_episode).transpose()
}

async fn get_episodes_by_ids_query(
    target: SqlTarget<'_>,
    ids: &[String],
) -> AppResult<Vec<Episode>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    // A split list is distinct, so no episode is returned by two statements.
    let (ids, per_statement) =
        id_list_statements(ids, 1, 0, max_binds_for_target(target), SQL_BIND_CHUNK);
    let mut episodes = Vec::new();
    for chunk in ids.chunks(per_statement) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!("SELECT {EPISODE_COLUMNS} FROM episodes WHERE id IN ({placeholders})");
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
        for row in &rows {
            episodes.push(row_to_episode(row)?);
        }
    }
    Ok(episodes)
}

async fn find_episode_by_title_and_numbers_query(
    target: SqlTarget<'_>,
    title_id: &str,
    season_number: &str,
    episode_number: &str,
) -> AppResult<Option<Episode>> {
    let sql = "SELECT e.id, e.title_id, e.collection_id, e.episode_type, e.episode_number, \
               e.season_number, e.episode_label, e.title, e.air_date, e.duration_seconds, \
               e.has_multi_audio, e.has_subtitle, e.is_filler, e.is_recap, e.absolute_number, \
               e.contiguous_absolute_number, e.overview, e.tvdb_id, e.tmdb_id, e.image_url, e.monitored, e.created_at, \
               e.layout_season_number, e.layout_episode_number, e.layout_season_name \
          FROM episodes e \
          INNER JOIN collections c ON c.id = e.collection_id \
         WHERE e.title_id = {} \
           AND c.collection_index = {} \
           AND e.episode_number = {} \
         LIMIT 1";
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(target),
        sql,
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(season_number.to_string()),
            SqlArg::Text(episode_number.to_string()),
        ],
    )
    .await?;
    row.as_ref().map(row_to_episode).transpose()
}

/// The same rule as [`AbsoluteScale::for_catalog`], answered without loading
/// the catalog. An existence probe: no row's identity is read, so it needs no
/// ordering and stops at the first match.
async fn absolute_scale_for_title_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<AbsoluteScale> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(target),
        "SELECT 1 AS present FROM episodes WHERE title_id = {} AND contiguous_absolute_number > 0 LIMIT 1",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(if row.is_some() {
        AbsoluteScale::Contiguous
    } else {
        AbsoluteScale::Raw
    })
}

/// The episode carrying `absolute_number` on the title's own absolute scale.
/// Should a stale row share the number, the pick is still deterministic: the
/// lowest (season, episode, id) wins.
async fn find_episode_by_title_and_absolute_number_query(
    target: SqlTarget<'_>,
    title_id: &str,
    absolute_number: &str,
) -> AppResult<Option<Episode>> {
    let row = match absolute_scale_for_title_query(target, title_id).await? {
        AbsoluteScale::Raw => {
            let sql = format!(
                "SELECT {EPISODE_COLUMNS} FROM episodes WHERE title_id = {{}} AND absolute_number = {{}} ORDER BY season_number, episode_number, id LIMIT 1"
            );
            SqlRuntime::fetch_optional(
                SqlExec::Target(target),
                &sql,
                &[
                    SqlArg::Text(title_id.to_string()),
                    SqlArg::Text(absolute_number.to_string()),
                ],
            )
            .await?
        }
        AbsoluteScale::Contiguous => {
            let Ok(number) = absolute_number.trim().parse::<i64>() else {
                return Ok(None);
            };
            let sql = format!(
                "SELECT {EPISODE_COLUMNS} FROM episodes WHERE title_id = {{}} AND contiguous_absolute_number = {{}} ORDER BY season_number, episode_number, id LIMIT 1"
            );
            SqlRuntime::fetch_optional(
                SqlExec::Target(target),
                &sql,
                &[SqlArg::Text(title_id.to_string()), SqlArg::I64(number)],
            )
            .await?
        }
    };
    row.as_ref().map(row_to_episode).transpose()
}

async fn list_episodes_in_date_range_query(
    target: SqlTarget<'_>,
    start_date: &str,
    end_date: &str,
    library_ids: &[String],
    filter: &CalendarFilter,
    dialect: TitleCatalogSqlDialect,
) -> AppResult<Vec<CalendarEpisode>> {
    if library_ids.is_empty() {
        return Ok(Vec::new());
    }
    // The range reads `idx_episodes_air_date`; the library and facet terms
    // only narrow the titles each episode in the range is joined to. The
    // filter's terms are tests on those same rows: the title conditions
    // probe the title by its key, and a season finale probes
    // `idx_episodes_title` for a later episode of the season and for an
    // episode of a later season.
    let library_placeholders = std::iter::repeat_n("{}", library_ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    let mut args = vec![
        SqlArg::Text(start_date.to_string()),
        SqlArg::Text(end_date.to_string()),
    ];
    args.extend(library_ids.iter().cloned().map(SqlArg::Text));
    let filter_sql = calendar_filter_sql(filter, dialect, &mut args);
    let sql = format!(
        "SELECT e.id, e.title_id, t.library_id, l.name AS library_name, l.slug AS library_slug, \
                t.name AS title_name, t.slug AS title_slug, t.facet AS title_facet, \
                e.season_number, e.episode_number, e.title AS episode_title, \
                CASE WHEN t.facet = 'movie' THEN t.overview ELSE COALESCE(e.overview, t.overview) END AS overview, \
                CASE WHEN t.facet = 'movie' THEN t.poster_url ELSE e.image_url END AS image_url, \
                CASE WHEN t.facet = 'movie' THEN NULL ELSE t.background_url END AS title_background_url, \
                e.air_date, (e.monitored AND t.monitored) AS monitored \
           FROM episodes e \
           JOIN titles t ON e.title_id = t.id \
           LEFT JOIN libraries l ON l.id = t.library_id \
          WHERE e.air_date IS NOT NULL AND e.air_date != '' \
            AND e.air_date >= {{}} AND e.air_date <= {{}} \
            AND t.facet != 'movie' \
            AND t.library_id IN ({library_placeholders}){filter_sql} \
          ORDER BY e.air_date ASC"
    );
    let rows = SqlRuntime::fetch_all(SqlExec::Target(target), &sql, &args).await?;
    rows.iter().map(row_to_calendar_episode).collect()
}

/// The calendar filter's terms on `episodes e JOIN titles t`, each led by
/// ` AND `, with their arguments pushed in order. Empty for an empty filter.
fn calendar_filter_sql(
    filter: &CalendarFilter,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    let mut sql = String::new();
    if filter.title != TitleCatalogFilter::default() {
        // The catalog's own predicate, on the joined title; the outer
        // query already scopes it to the libraries in view.
        let (where_sql, where_args) = build_title_catalog_condition_sql(&filter.title, dialect);
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM titles WHERE titles.id = t.id AND {where_sql})"
        ));
        args.extend(where_args);
    }
    let postgres = matches!(dialect, TitleCatalogSqlDialect::Postgres);
    if !filter.kinds.is_empty() {
        let tests = filter
            .kinds
            .iter()
            .map(|kind| calendar_entry_kind_test(*kind, postgres))
            .collect::<Vec<_>>();
        sql.push_str(&format!(" AND ({})", tests.join(" OR ")));
    }
    for kind in &filter.exclude_kinds {
        sql.push_str(&format!(
            " AND NOT ({})",
            calendar_entry_kind_test(*kind, postgres)
        ));
    }
    for condition in &filter.episode_title {
        let test = text_like_test(
            "e.title",
            condition.operator,
            &condition.value,
            dialect,
            args,
        );
        if condition.negate {
            sql.push_str(&format!(" AND NOT ({test})"));
        } else {
            sql.push_str(&format!(" AND {test}"));
        }
    }
    sql
}

/// A stored episode or season number read as a number: its trailing digits,
/// NULL when it ends in none. SQLite would read such text as 0, so it is
/// guarded to give NULL there as Postgres does.
pub(crate) fn calendar_number(postgres: bool, column: &str) -> String {
    let number = owned_probe::probe_numeric_expression(postgres, column);
    if postgres {
        number
    } else {
        format!("CASE WHEN TRIM({column}) GLOB '*[0-9]' THEN {number} END")
    }
}

/// Whether the episode `e` is of `kind`, read from its stored numbers. A
/// number that does not parse matches no kind; the test is false, never
/// NULL, so `NOT` keeps such an episode.
fn calendar_entry_kind_test(kind: CalendarEntryKind, postgres: bool) -> String {
    let season = calendar_number(postgres, "e.season_number");
    let episode = calendar_number(postgres, "e.episode_number");
    match kind {
        CalendarEntryKind::SeriesPremiere => {
            format!("COALESCE({season} = 1 AND {episode} = 1, FALSE)")
        }
        CalendarEntryKind::SeasonPremiere => {
            format!("COALESCE({season} > 0 AND {episode} = 1, FALSE)")
        }
        CalendarEntryKind::Special => format!("COALESCE({season} = 0, FALSE)"),
        // No finale marker is stored, so the season must be known to be
        // closed: the last stored episode of a numbered season, once a later
        // season has an episode or the title has ended (the catalog's
        // "ended" statuses). The newest episode of an airing season is not
        // a finale.
        CalendarEntryKind::SeasonFinale => {
            let later = calendar_number(postgres, "later.episode_number");
            let later_season = calendar_number(postgres, "season_after.season_number");
            format!(
                "COALESCE({season} > 0 AND {episode} IS NOT NULL AND NOT EXISTS (\
                    SELECT 1 FROM episodes later \
                     WHERE later.title_id = e.title_id \
                       AND later.season_number = e.season_number \
                       AND {later} > {episode}) \
                   AND (LOWER(TRIM(COALESCE(t.content_status, ''))) IN ('ended', 'finished') \
                        OR EXISTS (\
                            SELECT 1 FROM episodes season_after \
                             WHERE season_after.title_id = e.title_id \
                               AND {later_season} > {season})), FALSE)"
            )
        }
    }
}

async fn load_collection_tx(
    tx: &mut SqlTx<'_>,
    collection_id: &str,
) -> AppResult<Option<Collection>> {
    let sql = format!("SELECT {COLLECTION_COLUMNS} FROM collections WHERE id = {{}}");
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &sql,
        &[SqlArg::Text(collection_id.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_collection).transpose()
}

async fn insert_collection_tx(tx: &mut SqlTx<'_>, collection: &Collection) -> AppResult<()> {
    let args = vec![
        SqlArg::Text(collection.id.clone()),
        SqlArg::Text(collection.title_id.clone()),
        SqlArg::Text(collection.collection_type.as_str().to_string()),
        SqlArg::Text(collection.collection_index.clone()),
        SqlArg::OptText(collection.label.clone()),
        SqlArg::OptText(collection.ordered_path.clone()),
        SqlArg::OptText(collection.narrative_order.clone()),
        SqlArg::OptText(collection.first_episode_number.clone()),
        SqlArg::OptText(collection.last_episode_number.clone()),
        SqlArg::Bool(collection.monitored),
        SqlArg::Timestamp(collection.created_at),
    ];

    tx.execute(COLLECTION_INSERT_SQL, &args).await?;

    Ok(())
}

async fn persist_collection_tx(tx: &mut SqlTx<'_>, collection: &Collection) -> AppResult<()> {
    let args = vec![
        SqlArg::Text(collection.title_id.clone()),
        SqlArg::OptText(
            (collection.collection_type != CollectionType::Unknown)
                .then(|| collection.collection_type.as_str().to_string()),
        ),
        SqlArg::Text(collection.collection_index.clone()),
        SqlArg::OptText(collection.label.clone()),
        SqlArg::OptText(collection.ordered_path.clone()),
        SqlArg::OptText(collection.narrative_order.clone()),
        SqlArg::OptText(collection.first_episode_number.clone()),
        SqlArg::OptText(collection.last_episode_number.clone()),
        SqlArg::Bool(collection.monitored),
    ];

    let mut args = args;
    args.push(SqlArg::Text(collection.id.clone()));
    tx.execute(COLLECTION_UPDATE_SQL, &args).await?;

    Ok(())
}

/// One statement for the whole collection: the episodes `skips` leaves
/// unmonitored are matched out and keep their flag.
async fn set_collection_episodes_monitored_tx(
    tx: &mut SqlTx<'_>,
    collection_id: &str,
    monitored: bool,
    skips: scryer_domain::EpisodeSkipPolicy,
) -> AppResult<()> {
    tx.execute(
        "UPDATE episodes SET monitored = {} WHERE collection_id = {} \
         AND NOT ({} AND COALESCE(is_filler, FALSE)) \
         AND NOT ({} AND COALESCE(is_recap, FALSE))",
        &[
            SqlArg::Bool(monitored),
            SqlArg::Text(collection_id.to_string()),
            SqlArg::Bool(skips.filler),
            SqlArg::Bool(skips.recap),
        ],
    )
    .await?;
    Ok(())
}

async fn set_collections_monitored_tx(
    tx: &mut SqlTx<'_>,
    collection_ids: &[String],
    monitored: bool,
) -> AppResult<()> {
    set_monitored_by_ids_tx(tx, "collections", collection_ids, monitored).await
}

async fn delete_collection_tx(tx: &mut SqlTx<'_>, collection_id: &str) -> AppResult<()> {
    let rows = tx
        .execute(
            "DELETE FROM collections WHERE id = {}",
            &[SqlArg::Text(collection_id.to_string())],
        )
        .await?;
    if rows == 0 {
        return Err(AppError::not_found_reason(
            crate::error_reasons::ShowStoreReason::CollectionNotFound,
            format!("collection {collection_id}"),
        ));
    }
    Ok(())
}

async fn get_anime_numbering_bridge_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Option<AnimeNumberingBridge>> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(target),
        "SELECT generated_on, corroborating_order, source, seasons_json \
         FROM title_anime_numbering_bridges WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let seasons_json = row.text("seasons_json")?;
    // A row whose payload no longer parses is an error, not an absent bridge.
    // Readers that can live without one (search, RSS, imports) already fall
    // back to TVDB numbering on an error, but a reader that trusts the
    // numbering completely (a scan replacing stored episode links) must be able
    // to tell "this title has no bridge" from "its bridge could not be read".
    let seasons = scryer_codec::json::from_str::<Vec<AnimeCommunitySeason>>(&seasons_json)
        .map_err(|error| {
            tracing::warn!(
                title_id,
                error = %error,
                "stored anime numbering bridge is unreadable"
            );
            AppError::Repository(format!(
                "stored anime numbering bridge for title {title_id} is unreadable: {error}"
            ))
        })?;
    if seasons.is_empty() {
        return Ok(None);
    }
    Ok(Some(AnimeNumberingBridge {
        generated_on: row.text("generated_on")?,
        corroborating_order: row
            .opt_text("corroborating_order")?
            .filter(|value| !value.trim().is_empty()),
        // An unreadable or unknown source reads back as the pre-0240 meaning,
        // which keeps a stale row on exactly today's anime behaviour.
        source: row
            .opt_text("source")?
            .as_deref()
            .map_or_default(scryer_domain::NumberingBridgeSource::from_str_or_default),
        seasons,
    }))
}

async fn replace_anime_numbering_bridge_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    bridge: Option<&AnimeNumberingBridge>,
) -> AppResult<()> {
    tx.execute(
        "DELETE FROM title_anime_numbering_bridges WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    let Some(bridge) = bridge.filter(|bridge| !bridge.is_empty()) else {
        return Ok(());
    };
    let seasons_json = scryer_codec::json::to_string(&bridge.seasons).map_err(|error| {
        AppError::Repository(format!("serialize anime numbering bridge seasons: {error}"))
    })?;
    tx.execute(
        "INSERT INTO title_anime_numbering_bridges \
         (title_id, generated_on, corroborating_order, source, seasons_json, updated_at) \
         VALUES ({}, {}, {}, {}, {}, {})",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(bridge.generated_on.clone()),
            SqlArg::OptText(bridge.corroborating_order.clone()),
            SqlArg::Text(bridge.source.as_str().to_string()),
            SqlArg::Text(seasons_json),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await?;
    Ok(())
}

/// What the bridge row's `seasons_json` holds for a title whose rows follow
/// the order its `source` names: nothing to translate.
const NO_BRIDGE_SEASONS: &str = "[]";

async fn get_followed_episode_order_query(
    target: SqlTarget<'_>,
    title_id: &str,
) -> AppResult<Option<NumberingBridgeSource>> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Target(target),
        "SELECT source FROM title_anime_numbering_bridges \
         WHERE title_id = {} AND seasons_json = {}",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(NO_BRIDGE_SEASONS.to_string()),
        ],
    )
    .await?;
    Ok(row
        .map(|row| row.opt_text("source"))
        .transpose()?
        .flatten()
        .as_deref()
        .map(NumberingBridgeSource::from_str_or_default)
        .filter(|source| source.is_tvdb_alternate_order()))
}

async fn replace_followed_episode_order_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    order: Option<NumberingBridgeSource>,
) -> AppResult<()> {
    replace_anime_numbering_bridge_tx(tx, title_id, None).await?;
    if let Some(order) = order {
        let now = Utc::now();
        tx.execute(
            "INSERT INTO title_anime_numbering_bridges \
             (title_id, generated_on, corroborating_order, source, seasons_json, updated_at) \
             VALUES ({}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(now.format("%Y-%m-%d").to_string()),
                SqlArg::OptText(None),
                SqlArg::Text(order.as_str().to_string()),
                SqlArg::Text(NO_BRIDGE_SEASONS.to_string()),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }
    crate::media::titles::store::refresh_title_search_projection_tx(tx, title_id).await
}

/// One statement per chunk: every column is a `CASE id` over the chunk's rows.
async fn renumber_episodes_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    renumbered: &[EpisodeRenumber],
) -> AppResult<()> {
    for chunk in renumbered.chunks(EPISODE_LAYOUT_CHUNK) {
        let mut args = Vec::with_capacity(chunk.len() * 9 + 1);
        let mut case_for = |column: fn(&EpisodeRenumber) -> SqlArg| {
            let mut sql = String::from("CASE id");
            for row in chunk {
                sql.push_str(" WHEN {} THEN {}");
                args.push(SqlArg::Text(row.episode_id.clone()));
                args.push(column(row));
            }
            sql.push_str(" END");
            sql
        };
        let season = case_for(|row| SqlArg::Text(row.season_number.clone()));
        let episode = case_for(|row| SqlArg::Text(row.episode_number.clone()));
        let collection = case_for(|row| SqlArg::OptText(row.collection_id.clone()));
        let episode_type =
            case_for(|row| SqlArg::OptText(row.episode_type.map(|kind| kind.as_str().to_string())));
        let placeholders = vec!["{}"; chunk.len()].join(", ");
        args.push(SqlArg::Text(title_id.to_string()));
        args.extend(chunk.iter().map(|row| SqlArg::Text(row.episode_id.clone())));
        let sql = format!(
            "UPDATE episodes SET season_number = {season}, episode_number = {episode}, \
             collection_id = {collection}, episode_type = COALESCE({episode_type}, episode_type) \
             WHERE title_id = {{}} AND id IN ({placeholders})"
        );
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

/// Removes the rows no file is linked to, and takes the numbers off the rest,
/// which keep their files. No file is touched.
async fn retire_episodes_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    episode_ids: &[String],
) -> AppResult<()> {
    for chunk in episode_ids.chunks(EPISODE_LAYOUT_CHUNK) {
        let (placeholders, args) = title_episode_args(title_id, chunk);
        expire_held_releases_tx(tx, &placeholders, &args).await?;
        tx.execute(
            &format!(
                "DELETE FROM episodes WHERE title_id = {{}} AND id IN ({placeholders}) \
                 AND NOT EXISTS (SELECT 1 FROM file_episode_map m WHERE m.episode_id = episodes.id)"
            ),
            &args,
        )
        .await?;
        clear_episode_numbers_tx(tx, &placeholders, &args).await?;
    }
    Ok(())
}

/// Takes the numbers off the rows and keeps every one of them.
async fn displace_episodes_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    episode_ids: &[String],
) -> AppResult<()> {
    for chunk in episode_ids.chunks(EPISODE_LAYOUT_CHUNK) {
        let (placeholders, args) = title_episode_args(title_id, chunk);
        expire_held_releases_tx(tx, &placeholders, &args).await?;
        clear_episode_numbers_tx(tx, &placeholders, &args).await?;
    }
    Ok(())
}

fn title_episode_args(title_id: &str, episode_ids: &[String]) -> (String, Vec<SqlArg>) {
    let mut args = Vec::with_capacity(episode_ids.len() + 1);
    args.push(SqlArg::Text(title_id.to_string()));
    args.extend(episode_ids.iter().cloned().map(SqlArg::Text));
    (vec!["{}"; episode_ids.len()].join(", "), args)
}

async fn clear_episode_numbers_tx(
    tx: &mut SqlTx<'_>,
    placeholders: &str,
    args: &[SqlArg],
) -> AppResult<()> {
    tx.execute(
        &format!(
            "UPDATE episodes SET season_number = NULL, episode_number = NULL, \
             absolute_number = NULL, contiguous_absolute_number = NULL \
             WHERE title_id = {{}} AND id IN ({placeholders})"
        ),
        args,
    )
    .await?;
    Ok(())
}

/// Expires the releases held for episodes that stop being searched for. The
/// link from a held release to its wanted item is not a foreign key, so
/// removing the episode would leave them waiting for nothing.
async fn expire_held_releases_tx(
    tx: &mut SqlTx<'_>,
    placeholders: &str,
    episode_args: &[SqlArg],
) -> AppResult<()> {
    let mut args = Vec::with_capacity(episode_args.len() + 1);
    args.push(SqlArg::Text(
        RecordedReleaseDecisionCode::WantedItemMissing
            .as_str()
            .to_string(),
    ));
    args.extend(episode_args.iter().cloned());
    tx.execute(
        &format!(
            "UPDATE pending_releases SET status = 'expired', last_decision_code = {{}} \
             WHERE status IN {PENDING_RELEASE_ACTIVE_STATUSES_SQL} AND wanted_item_id IN \
             (SELECT id FROM wanted_items WHERE title_id = {{}} AND episode_id IN ({placeholders}))"
        ),
        &args,
    )
    .await?;
    Ok(())
}

async fn delete_collections_for_title_tx(tx: &mut SqlTx<'_>, title_id: &str) -> AppResult<()> {
    tx.execute(
        "DELETE FROM collections WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(())
}

async fn load_episode_tx(tx: &mut SqlTx<'_>, episode_id: &str) -> AppResult<Option<Episode>> {
    let sql = format!("SELECT {EPISODE_COLUMNS} FROM episodes WHERE id = {{}}");
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &sql,
        &[SqlArg::Text(episode_id.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_episode).transpose()
}

async fn insert_episode_tx(tx: &mut SqlTx<'_>, episode: &Episode) -> AppResult<()> {
    let args = vec![
        SqlArg::Text(episode.id.clone()),
        SqlArg::Text(episode.title_id.clone()),
        SqlArg::OptText(episode.collection_id.clone()),
        SqlArg::Text(episode.episode_type.as_str().to_string()),
        SqlArg::OptText(episode.episode_number.clone()),
        SqlArg::OptText(episode.season_number.clone()),
        SqlArg::OptText(episode.episode_label.clone()),
        SqlArg::OptText(episode.title.clone()),
        SqlArg::OptText(episode.air_date.clone()),
        SqlArg::OptI64(episode.duration_seconds),
        SqlArg::Bool(episode.has_multi_audio),
        SqlArg::Bool(episode.has_subtitle),
        SqlArg::Bool(episode.is_filler),
        SqlArg::Bool(episode.is_recap),
        SqlArg::OptText(episode.absolute_number.clone()),
        SqlArg::OptI64(episode.contiguous_absolute_number.map(i64::from)),
        SqlArg::OptText(episode.overview.clone()),
        SqlArg::OptText(episode.tvdb_id.clone()),
        SqlArg::OptText(episode.tmdb_id.clone()),
        SqlArg::OptText(episode.image_url.clone()),
        SqlArg::Bool(episode.monitored),
        SqlArg::Timestamp(episode.created_at),
    ];

    tx.execute(EPISODE_INSERT_SQL, &args).await?;

    Ok(())
}

/// Episode writes applied per transaction by `apply_episode_writes`. An
/// update reads its row before it writes it, so this bounds how long one
/// refresh holds the writer gate at a time.
const EPISODE_WRITE_CHUNK: usize = 100;

async fn update_episode_tx(
    tx: &mut SqlTx<'_>,
    episode_id: &str,
    update: EpisodeUpdate,
) -> AppResult<Episode> {
    if !update.has_changes() {
        return Err(AppError::validation_refused(
            crate::error_reasons::ShowStoreReason::EpisodeUpdateEmpty,
            "at least one episode field must be provided",
        ));
    }

    let mut episode = load_episode_tx(tx, episode_id).await?.ok_or_else(|| {
        AppError::not_found_reason(
            crate::error_reasons::ShowStoreReason::EpisodeNotFound,
            format!("episode {episode_id}"),
        )
    })?;

    apply_episode_update(&mut episode, update);
    persist_episode_tx(tx, &episode).await?;
    Ok(episode)
}

async fn persist_episode_tx(tx: &mut SqlTx<'_>, episode: &Episode) -> AppResult<()> {
    let args = vec![
        SqlArg::Text(episode.title_id.clone()),
        SqlArg::OptText(episode.collection_id.clone()),
        SqlArg::OptText(
            episode
                .episode_type
                .is_known()
                .then(|| episode.episode_type.as_str().to_string()),
        ),
        SqlArg::OptText(episode.episode_number.clone()),
        SqlArg::OptText(episode.season_number.clone()),
        SqlArg::OptText(episode.episode_label.clone()),
        SqlArg::OptText(episode.title.clone()),
        SqlArg::OptText(episode.air_date.clone()),
        SqlArg::OptI64(episode.duration_seconds),
        SqlArg::Bool(episode.has_multi_audio),
        SqlArg::Bool(episode.has_subtitle),
        SqlArg::Bool(episode.is_filler),
        SqlArg::Bool(episode.is_recap),
        SqlArg::OptText(episode.absolute_number.clone()),
        SqlArg::OptI64(episode.contiguous_absolute_number.map(i64::from)),
        SqlArg::OptText(episode.overview.clone()),
        SqlArg::OptText(episode.tvdb_id.clone()),
        SqlArg::OptText(episode.tmdb_id.clone()),
        SqlArg::OptText(episode.image_url.clone()),
        SqlArg::Bool(episode.monitored),
    ];

    let mut args = args;
    args.push(SqlArg::Text(episode.id.clone()));
    tx.execute(EPISODE_UPDATE_SQL, &args).await?;

    Ok(())
}

async fn set_episodes_monitored_tx(
    tx: &mut SqlTx<'_>,
    episode_ids: &[String],
    monitored: bool,
) -> AppResult<()> {
    set_monitored_by_ids_tx(tx, "episodes", episode_ids, monitored).await
}

/// `UPDATE {table} SET monitored = ? WHERE id IN (...)` for every id, split
/// across statements only when one statement would exceed the engine's bind
/// limit. Every statement runs in the caller's transaction.
async fn set_monitored_by_ids_tx(
    tx: &mut SqlTx<'_>,
    table: &'static str,
    ids: &[String],
    monitored: bool,
) -> AppResult<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let limit = crate::media::id_list_statements::max_binds(&SqlExec::Tx(&mut *tx));
    let (ids, per_statement) = id_list_statements(ids, 1, 1, limit, SQL_BIND_CHUNK);
    for chunk in ids.chunks(per_statement) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!("UPDATE {table} SET monitored = {{}} WHERE id IN ({placeholders})");
        let mut args = vec![SqlArg::Bool(monitored)];
        args.extend(chunk.iter().cloned().map(SqlArg::Text));
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

/// Sets the flag and the operator's override of every link in `link_ids`, in
/// the caller's transaction.
async fn set_series_movie_links_monitored_tx(
    tx: &mut SqlTx<'_>,
    link_ids: &[String],
    monitored: bool,
) -> AppResult<()> {
    let limit = crate::media::id_list_statements::max_binds(&SqlExec::Tx(&mut *tx));
    let (link_ids, per_statement) = id_list_statements(link_ids, 1, 3, limit, SQL_BIND_CHUNK);
    let now = Utc::now();
    for chunk in link_ids.chunks(per_statement) {
        let placeholders = bind_placeholders(chunk.len());
        let sql = format!(
            "UPDATE series_movie_links
             SET monitored = {{}}, monitoring_override = {{}}, updated_at = {{}}
             WHERE id IN ({placeholders})"
        );
        let mut args = vec![
            SqlArg::Bool(monitored),
            SqlArg::OptBool(Some(monitored)),
            SqlArg::Timestamp(now),
        ];
        args.extend(chunk.iter().cloned().map(SqlArg::Text));
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

async fn delete_episode_tx(tx: &mut SqlTx<'_>, episode_id: &str) -> AppResult<()> {
    let rows = tx
        .execute(
            "DELETE FROM episodes WHERE id = {}",
            &[SqlArg::Text(episode_id.to_string())],
        )
        .await?;
    if rows == 0 {
        return Err(AppError::not_found_reason(
            crate::error_reasons::ShowStoreReason::EpisodeNotFound,
            format!("episode {episode_id}"),
        ));
    }
    Ok(())
}

async fn delete_episodes_for_title_tx(tx: &mut SqlTx<'_>, title_id: &str) -> AppResult<()> {
    tx.execute(
        "DELETE FROM episodes WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(())
}

async fn replace_anibridge_scoped_external_ids_for_title_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    collection_ids: &[ScopedExternalId],
    episode_ids: &[ScopedExternalId],
) -> AppResult<()> {
    let now = Utc::now();
    replace_anibridge_scoped_ids_tx(
        tx,
        "collection_external_ids",
        "collection_id",
        title_id,
        collection_ids,
        now,
    )
    .await?;
    replace_anibridge_scoped_ids_tx(
        tx,
        "episode_external_ids",
        "episode_id",
        title_id,
        episode_ids,
        now,
    )
    .await
}

/// Leaves one scoped id table holding exactly the rows a delete of the
/// title's anibridge rows followed by an insert of `scoped_ids` would leave,
/// but writes only the difference. A hydration that maps the same ids as the
/// last one therefore issues no statement, and rows that stay keep their id
/// and timestamps.
async fn replace_anibridge_scoped_ids_tx(
    tx: &mut SqlTx<'_>,
    table: &str,
    scope_column: &str,
    title_id: &str,
    scoped_ids: &[ScopedExternalId],
    now: chrono::DateTime<Utc>,
) -> AppResult<()> {
    let stored_rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT id, {scope_column} AS scope_id, source, external_id, source_scope \
             FROM {table} WHERE title_id = {{}} AND provenance = 'anibridge'"
        ),
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    let mut stored = HashMap::with_capacity(stored_rows.len());
    for row in &stored_rows {
        stored.insert(
            (
                row.text("scope_id")?,
                row.text("source")?,
                row.text("external_id")?,
                row.opt_text("source_scope")?.unwrap_or_default(),
            ),
            row.text("id")?,
        );
    }

    // A key repeated in the input is one row, as the unique index made it.
    let mut wanted = HashSet::with_capacity(scoped_ids.len());
    let mut missing: Vec<Vec<SqlArg>> = Vec::new();
    for scoped_id in scoped_ids {
        let Some(key) = normalized_scoped_external_id(scoped_id) else {
            continue;
        };
        if !wanted.insert(key.clone()) || stored.contains_key(&key) {
            continue;
        }
        let (scope_id, source, external_id, source_scope) = key;
        missing.push(vec![
            SqlArg::Text(Id::new().0),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(scope_id),
            SqlArg::Text(source),
            SqlArg::Text(external_id),
            SqlArg::Text("anibridge".to_string()),
            SqlArg::Text(source_scope),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ]);
    }

    let stale: Vec<SqlArg> = stored
        .into_iter()
        .filter(|(key, _)| !wanted.contains(key))
        .map(|(_, id)| SqlArg::Text(id))
        .collect();
    for chunk in stale.chunks(SQL_BIND_CHUNK) {
        let placeholders = bind_placeholders(chunk.len());
        tx.execute(
            &format!("DELETE FROM {table} WHERE id IN ({placeholders})"),
            chunk,
        )
        .await?;
    }

    // A row another title already holds under the same key is left alone, as
    // it was when each row was its own ignoring insert.
    let (insert_verb, suffix) = match tx {
        SqlTx::Sqlite(_) => ("INSERT OR IGNORE INTO", ""),
        SqlTx::Postgres(_) => ("INSERT INTO", "ON CONFLICT DO NOTHING"),
    };
    SqlRuntime::execute_batch_insert(
        tx,
        &format!(
            "{insert_verb} {table} (id, title_id, {scope_column}, source, external_id, \
             provenance, source_scope, created_at, updated_at)"
        ),
        9,
        missing,
        suffix,
    )
    .await?;

    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SummaryCandidate {
    title_id: String,
    collection_type: CollectionType,
    collection_index: String,
    label: Option<String>,
    ordered_path: Option<String>,
}

fn collection_update_is_empty(update: &CollectionUpdate) -> bool {
    update.collection_type.is_none()
        && update.collection_index.is_none()
        && update.label.is_none()
        && update.ordered_path.is_none()
        && !update.clear_ordered_path
        && update.first_episode_number.is_none()
        && update.last_episode_number.is_none()
        && update.monitored.is_none()
}

fn apply_collection_update(collection: &mut Collection, update: CollectionUpdate) {
    if let Some(value) = update.collection_type {
        collection.collection_type = value;
    }
    if let Some(value) = update.collection_index {
        collection.collection_index = value;
    }
    if let Some(value) = update.label {
        collection.label = Some(value);
    }
    if update.clear_ordered_path {
        collection.ordered_path = None;
    } else if let Some(value) = update.ordered_path {
        collection.ordered_path = Some(value);
    }
    if let Some(value) = update.first_episode_number {
        collection.first_episode_number = Some(value);
    }
    if let Some(value) = update.last_episode_number {
        collection.last_episode_number = Some(value);
    }
    if let Some(value) = update.monitored {
        collection.monitored = value;
    }
}

fn apply_episode_update(episode: &mut Episode, update: EpisodeUpdate) {
    if let Some(value) = update.episode_type {
        episode.episode_type = value;
    }
    if let Some(value) = update.episode_number {
        episode.episode_number = Some(value);
    }
    if let Some(value) = update.season_number {
        episode.season_number = Some(value);
    }
    if let Some(value) = update.episode_label {
        episode.episode_label = value;
    }
    if let Some(value) = update.title {
        episode.title = value;
    }
    if let Some(value) = update.air_date {
        episode.air_date = value;
    }
    if let Some(value) = update.duration_seconds {
        episode.duration_seconds = Some(value);
    }
    if let Some(value) = update.has_multi_audio {
        episode.has_multi_audio = value;
    }
    if let Some(value) = update.has_subtitle {
        episode.has_subtitle = value;
    }
    if let Some(value) = update.is_filler {
        episode.is_filler = value;
    }
    if let Some(value) = update.is_recap {
        episode.is_recap = value;
    }
    if let Some(value) = update.monitored {
        episode.monitored = value;
    }
    if let Some(value) = update.collection_id {
        episode.collection_id = Some(value);
    }
    if let Some(value) = update.overview {
        episode.overview = value;
    }
    if let Some(value) = update.tvdb_id {
        episode.tvdb_id = value;
    }
    if let Some(value) = update.tmdb_id {
        episode.tmdb_id = value;
    }
    if update.clear_image_url {
        episode.image_url = None;
    } else if let Some(value) = update.image_url {
        episode.image_url = Some(value);
    }
    if let Some(value) = update.absolute_number {
        episode.absolute_number = value;
    }
    if let Some(value) = update.contiguous_absolute_number {
        episode.contiguous_absolute_number = value;
    }
}

fn normalized_scoped_external_id(
    scoped_id: &ScopedExternalId,
) -> Option<(String, String, String, String)> {
    let scope_id = scoped_id.scope_id.trim();
    let source = scoped_id.source.trim().to_ascii_lowercase();
    let external_id = scoped_id.external_id.trim();
    if scope_id.is_empty() || source.is_empty() || external_id.is_empty() {
        return None;
    }

    let source_scope = scoped_id
        .source_scope
        .as_deref()
        .map_or_default(str::trim)
        .to_string();

    Some((
        scope_id.to_string(),
        source,
        external_id.to_string(),
        source_scope,
    ))
}

fn summary_candidate_from_row(row: &SqlRow) -> AppResult<SummaryCandidate> {
    Ok(SummaryCandidate {
        title_id: row.text("title_id")?,
        collection_type: CollectionType::from_stored(&row.text("collection_type")?),
        collection_index: row.text("collection_index")?,
        label: row.opt_text("label")?,
        ordered_path: row.opt_text("ordered_path")?,
    })
}

fn summary_candidate_should_include(candidate: &SummaryCandidate) -> bool {
    match candidate.collection_type {
        CollectionType::Movie => true,
        CollectionType::Season | CollectionType::Arc | CollectionType::Specials => {
            candidate.collection_index.trim() == "0"
        }
        CollectionType::Unknown => false,
    }
}

fn summary_candidate_sort_key(candidate: &SummaryCandidate) -> (String, bool, bool, u32, String) {
    (
        candidate.title_id.clone(),
        candidate.collection_type != CollectionType::Movie,
        candidate
            .ordered_path
            .as_deref()
            .is_none_or(|path| path.trim().is_empty()),
        candidate
            .collection_index
            .parse::<u32>()
            .unwrap_or(u32::MAX),
        candidate.collection_index.clone(),
    )
}

fn bind_placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Binds per `IN (...)` lookup, kept at or below sqlite's historical 999
/// variable ceiling and postgres' 65535-parameter wire limit.
const SQL_BIND_CHUNK: usize = 900;

fn row_to_scoped_external_id(row: &SqlRow) -> AppResult<ScopedExternalId> {
    let source_scope = row.opt_text("source_scope")?.unwrap_or_default();
    Ok(ScopedExternalId {
        scope_id: row.text("scope_id")?,
        source: row.text("source")?,
        external_id: row.text("external_id")?,
        provenance: row.text("provenance")?,
        source_scope: if source_scope.trim().is_empty() {
            None
        } else {
            Some(source_scope)
        },
    })
}

fn row_to_collection(row: &SqlRow) -> AppResult<Collection> {
    let collection_type = CollectionType::from_stored(&row.text("collection_type")?);
    Ok(Collection {
        id: row.text("id")?,
        title_id: row.text("title_id")?,
        collection_type,
        collection_index: row.text("collection_index")?,
        label: row.opt_text("label")?,
        ordered_path: row.opt_text("ordered_path")?,
        narrative_order: row.opt_text("narrative_order")?,
        first_episode_number: row.opt_text("first_episode_number")?,
        last_episode_number: row.opt_text("last_episode_number")?,
        monitored: row.bool("monitored")?,
        created_at: row.timestamp("created_at")?,
    })
}

async fn attach_movie_entity_ratings(
    exec: SqlExec<'_, '_>,
    links: &mut [SeriesMovieLink],
) -> AppResult<()> {
    let movie_entity_ids = links
        .iter()
        .map(|link| link.movie.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let ratings = load_movie_entity_metadata_ratings(exec, &movie_entity_ids).await?;
    for link in links {
        link.movie.ratings = ratings.get(&link.movie.id).cloned();
    }
    Ok(())
}

fn row_to_series_movie_link(row: &SqlRow) -> AppResult<SeriesMovieLink> {
    Ok(SeriesMovieLink {
        id: row.text("link_id")?,
        series_title_id: row.text("series_title_id")?,
        movie: MovieEntity {
            id: row.text("movie_id")?,
            title: row.text("movie_title")?,
            sort_title: row.opt_text("movie_sort_title")?,
            slug: row.opt_text("movie_slug")?,
            year: row.opt_i32("movie_year")?,
            overview: row.opt_text("movie_overview")?,
            poster_url: row.opt_text("movie_poster_url")?,
            background_url: row.opt_text("movie_background_url")?,
            language: row.opt_text("movie_language")?,
            runtime_minutes: row.opt_i32("movie_runtime_minutes")?,
            content_status: row.opt_text("movie_content_status")?,
            studio: row.opt_text("movie_studio")?,
            digital_release_date: row.opt_text("movie_digital_release_date")?,
            imdb_id: row.opt_text("movie_imdb_id")?,
            tvdb_id: row.opt_text("movie_tvdb_id")?,
            tmdb_id: row.opt_text("movie_tmdb_id")?,
            mal_id: row.opt_text("movie_mal_id")?,
            anidb_id: row.opt_text("movie_anidb_id")?,
            ratings: None,
            credits: None,
            created_at: row.timestamp("movie_created_at")?,
            updated_at: row.timestamp("movie_updated_at")?,
        },
        placement: row.opt_text("placement")?,
        narrative_order: row.opt_text("narrative_order")?,
        after_season: row.opt_i32("after_season")?,
        before_season: row.opt_i32("before_season")?,
        linked_episode_id: row.opt_text("linked_episode_id")?,
        association_confidence: row.opt_text("association_confidence")?,
        continuity_status: row.opt_text("continuity_status")?,
        movie_form: row.opt_text("movie_form")?,
        confidence: row.opt_text("confidence")?,
        signal_summary: row.opt_text("signal_summary")?,
        source: row.opt_text("source")?,
        monitoring_override: row.opt_bool("monitoring_override")?,
        metadata_active: row.bool("metadata_active")?,
        monitored: row.bool("link_monitored")?,
        legacy_collection_id: row.opt_text("legacy_collection_id")?,
        tags: decode_series_movie_link_tags(row)?,
        created_at: row.timestamp("link_created_at")?,
        updated_at: row.timestamp("link_updated_at")?,
    })
}

/// The link's tag bag, defaulting to empty.
///
/// A row written before migration 0221 reads as `[]` from the column default,
/// and a bag that is not an array of strings is a corrupt row rather than a
/// reason to fail the whole read: the link is still a real link, so it comes
/// back untagged and the next tag write rewrites the column.
fn decode_series_movie_link_tags(row: &SqlRow) -> AppResult<Vec<String>> {
    decode_series_movie_link_tag_column(row, "link_tags")
}

/// A stored series-movie link tag bag as read from its column: an array of
/// strings, or any other well-formed JSON value, which carries no tags.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum StoredSeriesMovieLinkTagBag {
    Tags(Vec<String>),
    NotTags(serde::de::IgnoredAny),
}

/// A series-movie link tag column decoded to its tags. A column that cannot
/// be read, or text that is not JSON, is an error returned to the caller; a
/// well-formed value that is not an array of strings, NULL or blank text read
/// as no tags.
pub(crate) fn decode_series_movie_link_tag_column(
    row: &SqlRow,
    column: &str,
) -> AppResult<Vec<String>> {
    Ok(match row.json_as::<StoredSeriesMovieLinkTagBag>(column)? {
        Some(StoredSeriesMovieLinkTagBag::Tags(tags)) => tags,
        Some(StoredSeriesMovieLinkTagBag::NotTags(_)) | None => Vec::new(),
    })
}

fn row_to_episode(row: &SqlRow) -> AppResult<Episode> {
    let episode_type = EpisodeType::from_stored(&row.text("episode_type")?);
    Ok(Episode {
        id: row.text("id")?,
        title_id: row.text("title_id")?,
        collection_id: row.opt_text("collection_id")?,
        episode_type,
        episode_number: row.opt_text("episode_number")?,
        season_number: row.opt_text("season_number")?,
        episode_label: row.opt_text("episode_label")?,
        title: row.opt_text("title")?,
        air_date: row.opt_text("air_date")?,
        duration_seconds: row.opt_i64("duration_seconds")?,
        has_multi_audio: row.bool("has_multi_audio")?,
        has_subtitle: row.bool("has_subtitle")?,
        is_filler: row.opt_bool("is_filler")?.unwrap_or(false),
        is_recap: row.opt_bool("is_recap")?.unwrap_or(false),
        absolute_number: row.opt_text("absolute_number")?,
        contiguous_absolute_number: row
            .opt_i64("contiguous_absolute_number")?
            .and_then(|number| i32::try_from(number).ok()),
        overview: row.opt_text("overview")?,
        tvdb_id: row.opt_text("tvdb_id")?,
        tmdb_id: row.opt_text("tmdb_id")?,
        image_url: row.opt_text("image_url")?,
        monitored: row.bool("monitored")?,
        created_at: row.timestamp("created_at")?,
        layout: decode_episode_layout(row)?,
    })
}

/// The episode's materialized layout. A row carries one only when both
/// layout numbers are set; anything else lays it out under official numbers.
fn decode_episode_layout(row: &SqlRow) -> AppResult<Option<scryer_domain::EpisodeLayout>> {
    let season = row
        .opt_i64("layout_season_number")?
        .and_then(|number| i32::try_from(number).ok());
    let episode = row
        .opt_i64("layout_episode_number")?
        .and_then(|number| i32::try_from(number).ok());
    let (Some(season_number), Some(episode_number)) = (season, episode) else {
        return Ok(None);
    };
    Ok(Some(scryer_domain::EpisodeLayout {
        season_number,
        episode_number,
        season_name: row.opt_text("layout_season_name")?,
    }))
}

/// Rows per layout `UPDATE`: each binds seven values, plus one for the title,
/// so a chunk stays far below both engines' bind limits.
const EPISODE_LAYOUT_CHUNK: usize = 500;

/// Rows per assignment `INSERT` or re-key `UPDATE`: at most nine binds each,
/// plus three, far below both engines' bind limits.
const LAYOUT_ASSIGNMENT_CHUNK: usize = 500;

fn decode_layout_assignment_row(row: &SqlRow) -> AppResult<scryer_domain::LayoutSeasonAssignment> {
    let stored = row.i64("season_number")?;
    let season_number = i32::try_from(stored).map_err(|_| {
        AppError::Repository(format!(
            "layout season number {stored} does not fit a season number"
        ))
    })?;
    Ok(scryer_domain::LayoutSeasonAssignment {
        entry_key: row.text("entry_key")?,
        season_number,
        anidb_id: row.opt_i64("anidb_id")?,
        anilist_id: row.opt_i64("anilist_id")?,
        mal_id: row.opt_i64("mal_id")?,
    })
}

/// Store each re-keyed frozen row under its entry's current key and ids, in
/// one statement per chunk. The season number never changes.
async fn rekey_layout_assignments_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    numbering: &str,
    rekeyed: &[scryer_domain::LayoutSeasonRekey],
) -> AppResult<()> {
    for chunk in rekeyed.chunks(LAYOUT_ASSIGNMENT_CHUNK) {
        let mut args = Vec::with_capacity(chunk.len() * 9 + 2);
        let mut case_for = |column: fn(&scryer_domain::LayoutSeasonAssignment) -> SqlArg| {
            let mut sql = String::from("CASE entry_key");
            for rekey in chunk {
                sql.push_str(" WHEN {} THEN {}");
                args.push(SqlArg::Text(rekey.previous_entry_key.clone()));
                args.push(column(&rekey.assignment));
            }
            sql.push_str(" END");
            sql
        };
        let key = case_for(|row| SqlArg::Text(row.entry_key.clone()));
        let anidb = case_for(|row| SqlArg::OptI64(row.anidb_id));
        let anilist = case_for(|row| SqlArg::OptI64(row.anilist_id));
        let mal = case_for(|row| SqlArg::OptI64(row.mal_id));
        args.push(SqlArg::Text(title_id.to_string()));
        args.push(SqlArg::Text(numbering.to_string()));
        args.extend(
            chunk
                .iter()
                .map(|rekey| SqlArg::Text(rekey.previous_entry_key.clone())),
        );
        let placeholders = vec!["{}"; chunk.len()].join(", ");
        let sql = format!(
            "UPDATE title_library_layout_assignments              SET entry_key = {key}, anidb_id = {anidb}, anilist_id = {anilist}, mal_id = {mal}              WHERE title_id = {{}} AND numbering = {{}} AND entry_key IN ({placeholders})"
        );
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

/// Whether any of `layouts` gives an episode that has a file other layout
/// numbers than it holds now. Only episodes with a file are read; a season
/// name change alone moves no file.
async fn layout_pair_changes_for_filed_episodes_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    layouts: &[scryer_application::EpisodeLayoutWrite],
) -> AppResult<bool> {
    let next = layouts
        .iter()
        .map(|write| {
            (
                write.episode_id.as_str(),
                write.layout.as_ref().map(|layout| {
                    (
                        i64::from(layout.season_number),
                        i64::from(layout.episode_number),
                    )
                }),
            )
        })
        .collect::<HashMap<_, _>>();
    for chunk in layouts.chunks(EPISODE_LAYOUT_CHUNK) {
        let placeholders = vec!["{}"; chunk.len()].join(", ");
        let mut args = Vec::with_capacity(chunk.len() + 1);
        args.push(SqlArg::Text(title_id.to_string()));
        args.extend(
            chunk
                .iter()
                .map(|write| SqlArg::Text(write.episode_id.clone())),
        );
        let sql = format!(
            "SELECT e.id, e.layout_season_number, e.layout_episode_number \
             FROM episodes e \
             WHERE e.title_id = {{}} AND e.id IN ({placeholders}) \
               AND EXISTS (SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id)"
        );
        let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await?;
        for row in &rows {
            let id = row.text("id")?;
            let current = match (
                row.opt_i64("layout_season_number")?,
                row.opt_i64("layout_episode_number")?,
            ) {
                (Some(season), Some(episode)) => Some((season, episode)),
                _ => None,
            };
            if next.get(id.as_str()).is_some_and(|next| *next != current) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// One statement per chunk: every column is a `CASE id` over the chunk's rows.
async fn write_episode_layouts_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    layouts: &[scryer_application::EpisodeLayoutWrite],
) -> AppResult<()> {
    for chunk in layouts.chunks(EPISODE_LAYOUT_CHUNK) {
        let mut args = Vec::with_capacity(chunk.len() * 7 + 1);
        let mut case_for = |column: fn(&scryer_application::EpisodeLayoutWrite) -> SqlArg| {
            let mut sql = String::from("CASE id");
            for write in chunk {
                sql.push_str(" WHEN {} THEN {}");
                args.push(SqlArg::Text(write.episode_id.clone()));
                args.push(column(write));
            }
            sql.push_str(" END");
            sql
        };
        let season = case_for(|write| {
            SqlArg::OptI64(
                write
                    .layout
                    .as_ref()
                    .map(|layout| i64::from(layout.season_number)),
            )
        });
        let episode = case_for(|write| {
            SqlArg::OptI64(
                write
                    .layout
                    .as_ref()
                    .map(|layout| i64::from(layout.episode_number)),
            )
        });
        let name = case_for(|write| {
            SqlArg::OptText(
                write
                    .layout
                    .as_ref()
                    .and_then(|layout| layout.season_name.clone()),
            )
        });
        let placeholders = vec!["{}"; chunk.len()].join(", ");
        args.push(SqlArg::Text(title_id.to_string()));
        args.extend(
            chunk
                .iter()
                .map(|write| SqlArg::Text(write.episode_id.clone())),
        );
        let sql = format!(
            "UPDATE episodes SET layout_season_number = {season}, \
             layout_episode_number = {episode}, layout_season_name = {name} \
             WHERE title_id = {{}} AND id IN ({placeholders})"
        );
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

fn row_to_calendar_episode(row: &SqlRow) -> AppResult<CalendarEpisode> {
    Ok(CalendarEpisode {
        id: row.text("id")?,
        title_id: row.text("title_id")?,
        library_id: row.text("library_id")?,
        library_name: row.opt_text("library_name")?,
        library_slug: row.opt_text("library_slug")?,
        title_name: row.text("title_name")?,
        title_slug: row.opt_text("title_slug")?,
        title_facet: row.text("title_facet")?,
        season_number: row.opt_text("season_number")?,
        episode_number: row.opt_text("episode_number")?,
        episode_title: row.opt_text("episode_title")?,
        overview: row.opt_text("overview")?,
        image_url: row.opt_text("image_url")?,
        title_background_url: row.opt_text("title_background_url")?,
        air_date: row.opt_text("air_date")?,
        air_date_estimated: false,
        monitored: row.bool("monitored")?,
    })
}

#[cfg(test)]
mod tests {
    use super::{SqlArg, TitleCatalogSqlDialect};
    use super::{
        SqlTarget, SummaryCandidate, list_series_movie_external_id_lookup_matches_query,
        summary_candidate_should_include, summary_candidate_sort_key,
    };
    use scryer_application::{
        CalendarEntryKind, CalendarFilter, CalendarTextCondition, TitleCatalogFilter,
        TitleCatalogTextOperator, TitleExternalIdLookup,
    };
    use scryer_domain::CollectionType;
    use sqlx::sqlite::SqlitePoolOptions;

    #[tokio::test]
    async fn shortest_episode_runtime_is_read_once_per_season_of_one_title() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query(
            "CREATE TABLE episodes (id TEXT PRIMARY KEY, title_id TEXT NOT NULL, \
             season_number TEXT, duration_seconds INTEGER)",
        )
        .execute(&pool)
        .await
        .expect("create episodes");
        for (id, title_id, season, seconds) in [
            ("e1", "series-a", Some("1"), Some(1440)),
            ("e2", "series-a", Some("1"), Some(1380)),
            ("e3", "series-a", Some("2"), Some(1500)),
            ("e4", "series-a", Some("2"), None),
            ("e5", "series-a", Some("0"), Some(90)),
            ("e6", "series-a", Some("3"), Some(0)),
            ("e7", "series-a", None, Some(1600)),
            ("e8", "series-b", Some("1"), Some(60)),
        ] {
            sqlx::query(
                "INSERT INTO episodes (id, title_id, season_number, duration_seconds) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(id)
            .bind(title_id)
            .bind(season)
            .bind(seconds)
            .execute(&pool)
            .await
            .expect("insert episode");
        }
        let mut seasons =
            super::shortest_episode_runtime_by_season_query(SqlTarget::Sqlite(&pool), "series-a")
                .await
                .expect("read shortest runtimes");
        seasons.sort();
        assert_eq!(
            seasons,
            vec![
                (None, 1600),
                (Some("0".to_string()), 90),
                (Some("1".to_string()), 1380),
                (Some("2".to_string()), 1500),
            ]
        );
    }

    #[tokio::test]
    async fn series_movie_external_id_lookup_respects_parent_library_access() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        for sql in [
            "CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT NOT NULL)",
            "CREATE TABLE movie_entities (id TEXT PRIMARY KEY, tvdb_id TEXT)",
            "CREATE TABLE series_movie_links (series_title_id TEXT NOT NULL, movie_entity_id TEXT NOT NULL)",
        ] {
            sqlx::query(sql)
                .execute(&pool)
                .await
                .expect("create lookup table");
        }
        for (id, library_id) in [
            ("visible-series", "library-visible"),
            ("hidden-series", "library-hidden"),
        ] {
            sqlx::query("INSERT INTO titles (id, library_id) VALUES (?, ?)")
                .bind(id)
                .bind(library_id)
                .execute(&pool)
                .await
                .expect("insert series parent");
        }
        for (id, tvdb_id) in [("visible-movie", "604"), ("hidden-movie", "605")] {
            sqlx::query("INSERT INTO movie_entities (id, tvdb_id) VALUES (?, ?)")
                .bind(id)
                .bind(tvdb_id)
                .execute(&pool)
                .await
                .expect("insert movie entity");
        }
        for (series_title_id, movie_entity_id) in [
            ("visible-series", "visible-movie"),
            ("hidden-series", "hidden-movie"),
        ] {
            sqlx::query(
                "INSERT INTO series_movie_links (series_title_id, movie_entity_id) VALUES (?, ?)",
            )
            .bind(series_title_id)
            .bind(movie_entity_id)
            .execute(&pool)
            .await
            .expect("link series movie");
        }

        let matches = list_series_movie_external_id_lookup_matches_query(
            SqlTarget::Sqlite(&pool),
            &["library-visible".to_string()],
            &[
                TitleExternalIdLookup {
                    lookup_index: 3,
                    source: "tvdb".to_string(),
                    external_id: "604".to_string(),
                },
                TitleExternalIdLookup {
                    lookup_index: 4,
                    source: "tvdb_movie".to_string(),
                    external_id: "605".to_string(),
                },
            ],
        )
        .await
        .expect("lookup linked movie ownership");

        assert_eq!(
            matches
                .into_iter()
                .map(|matched| matched.lookup_index)
                .collect::<Vec<_>>(),
            vec![3]
        );
    }

    async fn calendar_range_pool() -> sqlx::SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        for sql in [
            "CREATE TABLE libraries (id TEXT PRIMARY KEY, name TEXT, slug TEXT)",
            "CREATE TABLE titles (id TEXT PRIMARY KEY, library_id TEXT NOT NULL, name TEXT NOT NULL, \
             slug TEXT, facet TEXT NOT NULL, overview TEXT, poster_url TEXT, background_url TEXT, \
             monitored INTEGER NOT NULL DEFAULT 1, content_status TEXT)",
            "CREATE TABLE episodes (id TEXT PRIMARY KEY, title_id TEXT NOT NULL, season_number TEXT, \
             episode_number TEXT, title TEXT, overview TEXT, image_url TEXT, air_date TEXT, \
             monitored INTEGER NOT NULL DEFAULT 1)",
        ] {
            sqlx::query(sql)
                .execute(&pool)
                .await
                .expect("create calendar table");
        }
        for (id, library_id, facet) in [
            ("series-shown", "library-series", "series"),
            ("anime-shown", "library-anime", "anime"),
            ("series-other-library", "library-other", "series"),
            ("movie-in-series-library", "library-series", "movie"),
        ] {
            sqlx::query(
                "INSERT INTO titles (id, library_id, name, facet) VALUES (?, ?, 'Synthetic Title', ?)",
            )
            .bind(id)
            .bind(library_id)
            .bind(facet)
            .execute(&pool)
            .await
            .expect("insert title");
        }
        for (id, title_id, air_date) in [
            ("ep-before-start", "series-shown", Some("2031-03-31")),
            ("ep-on-start", "series-shown", Some("2031-04-01")),
            ("ep-inside", "anime-shown", Some("2031-04-15")),
            ("ep-on-end", "series-shown", Some("2031-04-30")),
            ("ep-after-end", "series-shown", Some("2031-05-01")),
            ("ep-null-date", "series-shown", None),
            ("ep-empty-date", "series-shown", Some("")),
            (
                "ep-other-library",
                "series-other-library",
                Some("2031-04-10"),
            ),
            (
                "ep-movie-facet",
                "movie-in-series-library",
                Some("2031-04-10"),
            ),
        ] {
            sqlx::query("INSERT INTO episodes (id, title_id, air_date) VALUES (?, ?, ?)")
                .bind(id)
                .bind(title_id)
                .bind(air_date)
                .execute(&pool)
                .await
                .expect("insert episode");
        }
        pool
    }

    #[tokio::test]
    async fn calendar_episode_range_keeps_boundaries_and_respects_libraries() {
        let pool = calendar_range_pool().await;
        let episodes = super::list_episodes_in_date_range_query(
            SqlTarget::Sqlite(&pool),
            "2031-04-01",
            "2031-04-30",
            &["library-series".to_string(), "library-anime".to_string()],
            &CalendarFilter::default(),
            TitleCatalogSqlDialect::Sqlite,
        )
        .await
        .expect("list calendar range");

        assert_eq!(
            episodes
                .iter()
                .map(|episode| episode.id.as_str())
                .collect::<Vec<_>>(),
            vec!["ep-on-start", "ep-inside", "ep-on-end"]
        );
    }

    #[tokio::test]
    async fn calendar_episode_range_with_no_libraries_is_empty() {
        let pool = calendar_range_pool().await;
        let episodes = super::list_episodes_in_date_range_query(
            SqlTarget::Sqlite(&pool),
            "2031-01-01",
            "2031-12-31",
            &[],
            &CalendarFilter::default(),
            TitleCatalogSqlDialect::Sqlite,
        )
        .await
        .expect("list calendar range");
        assert!(episodes.is_empty());
    }

    #[tokio::test]
    async fn unmonitored_episode_ids_are_the_titles_own() {
        let pool = calendar_range_pool().await;
        sqlx::query("UPDATE episodes SET monitored = 0 WHERE id IN ('ep-on-start', 'ep-inside')")
            .execute(&pool)
            .await
            .expect("unmonitor episodes");
        for (title, expected) in [
            ("series-shown", vec!["ep-on-start"]),
            ("anime-shown", vec!["ep-inside"]),
            ("series-other-library", vec![]),
        ] {
            assert_eq!(
                super::list_unmonitored_episode_ids_query(SqlTarget::Sqlite(&pool), title)
                    .await
                    .unwrap(),
                expected
            );
        }
    }

    #[test]
    fn an_empty_calendar_filter_leaves_the_range_query_unchanged() {
        for dialect in [
            TitleCatalogSqlDialect::Sqlite,
            TitleCatalogSqlDialect::Postgres,
        ] {
            let mut args = vec![SqlArg::Text("2031-04-01".to_string())];
            let sql = super::calendar_filter_sql(&CalendarFilter::default(), dialect, &mut args);
            assert_eq!(sql, "");
            assert_eq!(args.len(), 1);
        }
    }

    /// One library, two shows. `show-a` is still airing: it carries
    /// premieres, a mid-season episode, a finale closed by season 2, the
    /// newest episode of season 2 (not a finale yet), a special and an
    /// episode whose numbers do not parse. `show-b` has ended and is
    /// unmonitored, with a single-episode season.
    async fn calendar_filter_pool() -> sqlx::SqlitePool {
        let pool = calendar_range_pool().await;
        for sql in [
            "DELETE FROM episodes",
            "UPDATE titles SET content_status = 'continuing' WHERE id = 'series-shown'",
            "INSERT INTO titles (id, library_id, name, facet, monitored, content_status) \
             VALUES ('show-b', 'library-series', 'Synthetic Other', 'series', 0, 'Ended')",
        ] {
            sqlx::query(sql)
                .execute(&pool)
                .await
                .expect("seed calendar filter");
        }
        for (id, title_id, season, episode, name, air_date) in [
            (
                "a-s1e1",
                "series-shown",
                "1",
                "1",
                Some("Pilot"),
                "2031-04-01",
            ),
            (
                "a-s1e2",
                "series-shown",
                "1",
                "2",
                Some("Middle"),
                "2031-04-02",
            ),
            (
                "a-s1e3",
                "series-shown",
                "1",
                "3",
                Some("Finale Night"),
                "2031-04-03",
            ),
            (
                "a-s2e1",
                "series-shown",
                "2",
                "1",
                Some("Return"),
                "2031-04-04",
            ),
            ("a-s2e2", "series-shown", "2", "2", None, "2031-04-05"),
            (
                "a-s0e1",
                "series-shown",
                "0",
                "1",
                Some("Special Cut"),
                "2031-04-06",
            ),
            (
                "a-odd",
                "series-shown",
                "x",
                "y",
                Some("Odd Numbers"),
                "2031-04-07",
            ),
            ("b-s1e1", "show-b", "1", "1", Some("Only One"), "2031-04-08"),
        ] {
            sqlx::query(
                "INSERT INTO episodes (id, title_id, season_number, episode_number, title, air_date) \
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(id)
            .bind(title_id)
            .bind(season)
            .bind(episode)
            .bind(name)
            .bind(air_date)
            .execute(&pool)
            .await
            .expect("insert calendar filter episode");
        }
        pool
    }

    async fn filtered_calendar_ids(pool: &sqlx::SqlitePool, filter: CalendarFilter) -> Vec<String> {
        super::list_episodes_in_date_range_query(
            SqlTarget::Sqlite(pool),
            "2031-04-01",
            "2031-04-30",
            &["library-series".to_string()],
            &filter,
            TitleCatalogSqlDialect::Sqlite,
        )
        .await
        .expect("list filtered calendar range")
        .into_iter()
        .map(|episode| episode.id)
        .collect()
    }

    #[tokio::test]
    async fn calendar_entry_kinds_include_and_exclude_by_stored_numbers() {
        let pool = calendar_filter_pool().await;
        let kinds = |kinds: Vec<CalendarEntryKind>| CalendarFilter {
            kinds,
            ..CalendarFilter::default()
        };
        assert_eq!(
            filtered_calendar_ids(&pool, CalendarFilter::default()).await,
            vec![
                "a-s1e1", "a-s1e2", "a-s1e3", "a-s2e1", "a-s2e2", "a-s0e1", "a-odd", "b-s1e1"
            ]
        );
        assert_eq!(
            filtered_calendar_ids(&pool, kinds(vec![CalendarEntryKind::SeriesPremiere])).await,
            vec!["a-s1e1", "b-s1e1"]
        );
        assert_eq!(
            filtered_calendar_ids(&pool, kinds(vec![CalendarEntryKind::SeasonPremiere])).await,
            vec!["a-s1e1", "a-s2e1", "b-s1e1"]
        );
        // The last numbered episode of a season once a later season exists
        // or the title has ended, a lone episode included. The newest
        // episode of an airing season is not a finale, and specials never
        // close a season.
        assert_eq!(
            filtered_calendar_ids(&pool, kinds(vec![CalendarEntryKind::SeasonFinale])).await,
            vec!["a-s1e3", "b-s1e1"]
        );
        assert_eq!(
            filtered_calendar_ids(&pool, kinds(vec![CalendarEntryKind::Special])).await,
            vec!["a-s0e1"]
        );
        // Kinds are any-of.
        assert_eq!(
            filtered_calendar_ids(
                &pool,
                kinds(vec![
                    CalendarEntryKind::Special,
                    CalendarEntryKind::SeriesPremiere
                ])
            )
            .await,
            vec!["a-s1e1", "a-s0e1", "b-s1e1"]
        );
        // Exclusion keeps the episode whose numbers do not parse.
        assert_eq!(
            filtered_calendar_ids(
                &pool,
                CalendarFilter {
                    exclude_kinds: vec![
                        CalendarEntryKind::SeasonPremiere,
                        CalendarEntryKind::SeasonFinale,
                    ],
                    ..CalendarFilter::default()
                }
            )
            .await,
            vec!["a-s1e2", "a-s2e2", "a-s0e1", "a-odd"]
        );
    }

    #[tokio::test]
    async fn calendar_episode_title_text_matches_and_negates_with_missing_titles_kept() {
        let pool = calendar_filter_pool().await;
        let text = |operator, value: &str, negate| CalendarFilter {
            episode_title: vec![CalendarTextCondition {
                operator,
                value: value.to_string(),
                negate,
            }],
            ..CalendarFilter::default()
        };
        assert_eq!(
            filtered_calendar_ids(
                &pool,
                text(TitleCatalogTextOperator::Contains, "FINALE", false)
            )
            .await,
            vec!["a-s1e3"]
        );
        assert_eq!(
            filtered_calendar_ids(
                &pool,
                text(TitleCatalogTextOperator::StartsWith, "o", false)
            )
            .await,
            vec!["a-odd", "b-s1e1"]
        );
        assert_eq!(
            filtered_calendar_ids(
                &pool,
                text(TitleCatalogTextOperator::Equals, "Return", false)
            )
            .await,
            vec!["a-s2e1"]
        );
        // A negated text keeps the episode with no stored title.
        assert_eq!(
            filtered_calendar_ids(&pool, text(TitleCatalogTextOperator::Contains, "e", true)).await,
            vec!["a-s1e1", "a-s2e2"]
        );
    }

    #[tokio::test]
    async fn calendar_title_conditions_test_the_joined_title() {
        let pool = calendar_filter_pool().await;
        let monitored = |monitored| CalendarFilter {
            title: TitleCatalogFilter {
                monitored: Some(monitored),
                ..TitleCatalogFilter::default()
            },
            ..CalendarFilter::default()
        };
        assert_eq!(
            filtered_calendar_ids(&pool, monitored(false)).await,
            vec!["b-s1e1"]
        );
        assert_eq!(filtered_calendar_ids(&pool, monitored(true)).await.len(), 7);
        // Title and episode terms combine with AND.
        assert_eq!(
            filtered_calendar_ids(
                &pool,
                CalendarFilter {
                    kinds: vec![CalendarEntryKind::SeriesPremiere],
                    ..monitored(true)
                }
            )
            .await,
            vec!["a-s1e1"]
        );
    }

    /// The bridge table as migrations 0209 + 0240 leave it.
    async fn numbering_bridge_pool() -> sqlx::SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query(
            "CREATE TABLE title_anime_numbering_bridges ( \
                 title_id TEXT PRIMARY KEY, \
                 generated_on TEXT NOT NULL, \
                 corroborating_order TEXT, \
                 seasons_json TEXT NOT NULL DEFAULT '[]', \
                 updated_at TEXT NOT NULL, \
                 source TEXT NOT NULL DEFAULT 'anime_community')",
        )
        .execute(&pool)
        .await
        .expect("create bridge table");
        pool
    }

    fn alternate_bridge_fixture() -> scryer_domain::AnimeNumberingBridge {
        scryer_domain::AnimeNumberingBridge {
            generated_on: "alternate".to_string(),
            corroborating_order: Some("alternate".to_string()),
            source: scryer_domain::NumberingBridgeSource::TvdbAlternate,
            seasons: vec![scryer_domain::AnimeCommunitySeason {
                season_number: None,
                display_title: None,
                index: 1,
                anidb_id: None,
                anilist_id: None,
                mal_id: None,
                titles: Vec::new(),
                ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                    community_episode_start: 25,
                    community_episode_end: Some(29),
                    tvdb_season: 1,
                    tvdb_episode_start: 24,
                    tvdb_episode_end: Some(28),
                }],
                absolute_start: None,
                contiguous_absolute_start: None,
                episode_count: None,
            }],
        }
    }

    #[tokio::test]
    async fn a_numbering_bridge_round_trips_its_source() {
        let pool = numbering_bridge_pool().await;
        let stored = alternate_bridge_fixture();
        let mut tx = super::SqlTx::Sqlite(pool.begin().await.expect("begin"));
        super::replace_anime_numbering_bridge_tx(&mut tx, "title-1", Some(&stored))
            .await
            .expect("write bridge");
        let super::SqlTx::Sqlite(tx) = tx else {
            unreachable!("sqlite transaction")
        };
        tx.commit().await.expect("commit");

        let read = super::get_anime_numbering_bridge_query(SqlTarget::Sqlite(&pool), "title-1")
            .await
            .expect("read bridge")
            .expect("bridge present");
        assert_eq!(read, stored);
        assert!(read.source.is_tvdb_alternate_order());
    }

    #[tokio::test]
    async fn an_unreadable_stored_bridge_is_an_error_rather_than_no_bridge() {
        let pool = numbering_bridge_pool().await;
        sqlx::query(
            "INSERT INTO title_anime_numbering_bridges \
             (title_id, generated_on, corroborating_order, seasons_json, updated_at) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind("title-garbled")
        .bind("2026-08-30")
        .bind("dvd")
        .bind("[{\"index\": \"not a number\"")
        .bind("2026-08-30T00:00:00Z")
        .execute(&pool)
        .await
        .expect("insert garbled row");

        super::get_anime_numbering_bridge_query(SqlTarget::Sqlite(&pool), "title-garbled")
            .await
            .expect_err("an unreadable bridge must not read as absent");
        assert!(
            super::get_anime_numbering_bridge_query(SqlTarget::Sqlite(&pool), "title-missing")
                .await
                .expect("a title without a row reads cleanly")
                .is_none()
        );
    }

    /// A row written before 0240 carries the column default, and has to read
    /// back as the anime community bridge it was.
    #[tokio::test]
    async fn a_pre_0240_row_reads_back_as_an_anime_community_bridge() {
        let pool = numbering_bridge_pool().await;
        sqlx::query(
            "INSERT INTO title_anime_numbering_bridges \
             (title_id, generated_on, corroborating_order, seasons_json, updated_at) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind("title-legacy")
        .bind("2026-08-30")
        .bind("dvd")
        .bind(
            r#"[{"index":1,"titles":["Cour One"],"ranges":[{"community_episode_start":1,"community_episode_end":14,"tvdb_season":1,"tvdb_episode_start":1,"tvdb_episode_end":14}]}]"#,
        )
        .bind("2026-08-30T00:00:00Z")
        .execute(&pool)
        .await
        .expect("insert legacy row");

        let read =
            super::get_anime_numbering_bridge_query(SqlTarget::Sqlite(&pool), "title-legacy")
                .await
                .expect("read bridge")
                .expect("bridge present");
        assert_eq!(
            read.source,
            scryer_domain::NumberingBridgeSource::AnimeCommunity
        );
        assert_eq!(read.seasons.len(), 1);
        assert_eq!(read.seasons[0].titles, vec!["Cour One".to_string()]);
    }

    #[test]
    fn movie_collection_wins_over_index_zero_fallback() {
        let mut candidates = [
            SummaryCandidate {
                title_id: "title-1".to_string(),
                collection_type: CollectionType::Season,
                collection_index: "0".to_string(),
                label: Some("Specials".to_string()),
                ordered_path: None,
            },
            SummaryCandidate {
                title_id: "title-1".to_string(),
                collection_type: CollectionType::Movie,
                collection_index: "1".to_string(),
                label: Some("1080P".to_string()),
                ordered_path: Some("/data/movies/Movie/Movie.1080P.mkv".to_string()),
            },
        ];
        candidates.sort_by_key(summary_candidate_sort_key);

        assert_eq!(candidates[0].collection_type, CollectionType::Movie);
        assert_eq!(candidates[0].label.as_deref(), Some("1080P"));
    }

    #[test]
    fn a_collection_of_an_unknown_type_is_no_titles_summary() {
        let mut candidate = SummaryCandidate {
            title_id: "title-1".to_string(),
            collection_type: CollectionType::Season,
            collection_index: "0".to_string(),
            label: None,
            ordered_path: None,
        };
        assert!(summary_candidate_should_include(&candidate));
        candidate.collection_type = CollectionType::Unknown;
        assert!(!summary_candidate_should_include(&candidate));
    }

    #[test]
    fn movie_collection_with_path_wins_over_pathless_movie_collection() {
        let mut candidates = [
            SummaryCandidate {
                title_id: "title-1".to_string(),
                collection_type: CollectionType::Movie,
                collection_index: "2".to_string(),
                label: Some("2160P".to_string()),
                ordered_path: None,
            },
            SummaryCandidate {
                title_id: "title-1".to_string(),
                collection_type: CollectionType::Movie,
                collection_index: "1".to_string(),
                label: Some("1080P".to_string()),
                ordered_path: Some("/data/movies/Movie/Movie.1080P.mkv".to_string()),
            },
        ];
        candidates.sort_by_key(summary_candidate_sort_key);

        assert_eq!(candidates[0].collection_index, "1");
        assert_eq!(candidates[0].label.as_deref(), Some("1080P"));
    }

    async fn monitored_rows_after(ids: &[&str], max_binds: Option<usize>) -> Vec<(String, bool)> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query("CREATE TABLE episodes (id TEXT PRIMARY KEY, monitored INTEGER NOT NULL)")
            .execute(&pool)
            .await
            .expect("create episodes");
        for id in ["ep-a", "ep-b", "ep-c", "ep-d", "ep-e"] {
            sqlx::query("INSERT INTO episodes (id, monitored) VALUES (?, 1)")
                .bind(id)
                .execute(&pool)
                .await
                .expect("seed episode");
        }
        let ids = ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        let mut tx = super::SqlTx::Sqlite(pool.begin().await.expect("begin"));
        {
            let _lowered =
                max_binds.map(crate::media::id_list_statements::lower_max_binds_for_tests);
            super::set_episodes_monitored_tx(&mut tx, &ids, false)
                .await
                .expect("unmonitor episodes");
        }
        let super::SqlTx::Sqlite(tx) = tx else {
            unreachable!("sqlite transaction")
        };
        tx.commit().await.expect("commit");
        sqlx::query_as::<_, (String, bool)>("SELECT id, monitored FROM episodes ORDER BY id")
            .fetch_all(&pool)
            .await
            .expect("read episodes")
    }

    /// A list longer than one statement can bind changes the same rows as the
    /// single statement does.
    #[tokio::test]
    async fn an_episode_id_list_past_the_bind_limit_sets_what_one_statement_would() {
        let ids = ["ep-d", "ep-a", "ep-d", "ep-b", "ep-missing"];
        let single = monitored_rows_after(&ids, None).await;
        let chunked = monitored_rows_after(&ids, Some(2)).await;

        assert_eq!(chunked, single);
        assert_eq!(
            single,
            vec![
                ("ep-a".to_string(), false),
                ("ep-b".to_string(), false),
                ("ep-c".to_string(), true),
                ("ep-d".to_string(), false),
                ("ep-e".to_string(), true),
            ]
        );
    }

    #[tokio::test]
    async fn series_movie_link_tag_column_returns_read_and_syntax_errors() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        let read = |sql: &'static str| {
            let pool = pool.clone();
            async move {
                let row = sqlx::query(sql)
                    .fetch_one(&pool)
                    .await
                    .expect("select synthetic row");
                super::decode_series_movie_link_tag_column(&super::SqlRow::Sqlite(row), "tags")
            }
        };

        assert_eq!(
            read(r#"SELECT '["synthetic-a","synthetic-b"]' AS tags"#)
                .await
                .expect("a list of strings decodes"),
            vec!["synthetic-a".to_string(), "synthetic-b".to_string()]
        );
        for sql in [
            r#"SELECT '{"synthetic":1}' AS tags"#,
            r#"SELECT '[1,2]' AS tags"#,
            "SELECT NULL AS tags",
            "SELECT '' AS tags",
        ] {
            assert_eq!(
                read(sql).await.expect("no tags, not an error"),
                Vec::<String>::new(),
                "{sql}"
            );
        }
        assert!(
            read("SELECT 'synthetic not json' AS tags").await.is_err(),
            "text that is not JSON is returned as an error"
        );
        assert!(
            read("SELECT 1 AS other").await.is_err(),
            "a column that cannot be read is returned as an error"
        );
    }
}

#[cfg(test)]
mod collection_ordered_path_tests {
    use super::{
        SqlTarget, get_collection_by_ordered_path_query, list_collections_by_ordered_paths_query,
        list_episodes_for_title_query, list_episodes_for_titles_query,
    };
    use sqlx::sqlite::SqlitePoolOptions;

    /// `ordered_path` has no unique constraint, so the batched lookup has to
    /// resolve duplicates exactly like the single-path query it replaced:
    /// lowest id wins. Callers key the batch by first-seen, so the order this
    /// returns is the contract.
    #[tokio::test]
    async fn batched_ordered_path_lookup_matches_single_path_winner() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query(
            "CREATE TABLE collections (
                id TEXT PRIMARY KEY,
                title_id TEXT NOT NULL,
                collection_type TEXT NOT NULL,
                collection_index TEXT NOT NULL,
                label TEXT,
                ordered_path TEXT,
                narrative_order TEXT,
                first_episode_number TEXT,
                last_episode_number TEXT,
                monitored INTEGER NOT NULL,
                created_at TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("create collections table");

        // Inserted highest id first so a naive last-wins map would pick "b".
        for id in ["collection-b", "collection-a"] {
            sqlx::query(
                "INSERT INTO collections (
                    id, title_id, collection_type, collection_index, label, ordered_path,
                    narrative_order, first_episode_number, last_episode_number, monitored, created_at
                ) VALUES (?, 'title-1', 'season', '1', 'Season 1', '/media/Show/Season 1',
                    NULL, NULL, NULL, 1, '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .execute(&pool)
            .await
            .expect("insert collection");
        }

        let single =
            get_collection_by_ordered_path_query(SqlTarget::Sqlite(&pool), "/media/Show/Season 1")
                .await
                .expect("single lookup")
                .expect("collection present");
        assert_eq!(single.id, "collection-a");

        let batched = list_collections_by_ordered_paths_query(
            SqlTarget::Sqlite(&pool),
            &["/media/Show/Season 1".to_string()],
        )
        .await
        .expect("batched lookup");
        assert_eq!(batched.len(), 2, "both duplicates are returned");
        assert_eq!(
            batched.first().map(|collection| collection.id.as_str()),
            Some(single.id.as_str()),
            "the first batched row is the single-path winner"
        );
    }

    #[tokio::test]
    async fn batched_title_episodes_match_the_per_title_listing() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query(
            "CREATE TABLE episodes (
                id TEXT PRIMARY KEY, title_id TEXT NOT NULL, collection_id TEXT,
                episode_type TEXT NOT NULL, episode_number TEXT, season_number TEXT,
                episode_label TEXT, title TEXT, air_date TEXT, duration_seconds INTEGER,
                has_multi_audio INTEGER NOT NULL, has_subtitle INTEGER NOT NULL,
                is_filler INTEGER, is_recap INTEGER, absolute_number TEXT,
                contiguous_absolute_number INTEGER, overview TEXT,
                tvdb_id TEXT, tmdb_id TEXT, image_url TEXT, monitored INTEGER NOT NULL,
                created_at TEXT NOT NULL, layout_season_number INTEGER,
                layout_episode_number INTEGER, layout_season_name TEXT
            )",
        )
        .execute(&pool)
        .await
        .expect("create episodes table");
        // Inserted out of order, across three titles, one of them not asked for.
        for (id, title_id, season, episode) in [
            ("ep-b2", "title-b", "1", "2"),
            ("ep-a3", "title-a", "2", "1"),
            ("ep-c1", "title-c", "1", "1"),
            ("ep-a1", "title-a", "1", "1"),
            ("ep-b1", "title-b", "1", "1"),
            ("ep-a2", "title-a", "1", "2"),
        ] {
            sqlx::query(
                "INSERT INTO episodes (
                    id, title_id, episode_type, episode_number, season_number,
                    has_multi_audio, has_subtitle, monitored, created_at
                ) VALUES (?, ?, 'standard', ?, ?, 0, 0, 1, '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .bind(title_id)
            .bind(episode)
            .bind(season)
            .execute(&pool)
            .await
            .expect("insert episode");
        }

        let wanted = ["title-b".to_string(), "title-a".to_string()];
        let batched = list_episodes_for_titles_query(SqlTarget::Sqlite(&pool), &wanted)
            .await
            .expect("batched listing");
        let mut per_title = Vec::new();
        for title_id in ["title-a", "title-b"] {
            per_title.extend(
                list_episodes_for_title_query(SqlTarget::Sqlite(&pool), title_id)
                    .await
                    .expect("per-title listing"),
            );
        }
        let ids = |episodes: &[scryer_domain::Episode]| {
            episodes
                .iter()
                .map(|episode| episode.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&batched), ids(&per_title));
        assert_eq!(ids(&batched), ["ep-a1", "ep-a2", "ep-a3", "ep-b1", "ep-b2"]);
        assert!(
            list_episodes_for_titles_query(SqlTarget::Sqlite(&pool), &[])
                .await
                .expect("empty listing")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn title_episode_external_ids_match_the_per_episode_listing() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query("CREATE TABLE episodes (id TEXT PRIMARY KEY, title_id TEXT NOT NULL)")
            .execute(&pool)
            .await
            .expect("create episodes table");
        sqlx::query(
            "CREATE TABLE episode_external_ids (
                id TEXT PRIMARY KEY, title_id TEXT NOT NULL, episode_id TEXT NOT NULL,
                source TEXT NOT NULL, external_id TEXT NOT NULL, provenance TEXT NOT NULL,
                source_scope TEXT NOT NULL DEFAULT ''
            )",
        )
        .execute(&pool)
        .await
        .expect("create episode_external_ids table");
        for (id, title_id) in [
            ("ep-a1", "title-a"),
            ("ep-a2", "title-a"),
            ("ep-b1", "title-b"),
        ] {
            sqlx::query("INSERT INTO episodes (id, title_id) VALUES (?, ?)")
                .bind(id)
                .bind(title_id)
                .execute(&pool)
                .await
                .expect("insert episode");
        }
        // Inserted out of order. The `ep-a2` row names another title on the
        // row itself; the per-episode listing still returns it, so the title
        // listing must too.
        for (id, row_title, episode_id, source, external_id, scope) in [
            ("x1", "title-a", "ep-a2", "tvdb", "900", ""),
            ("x2", "title-a", "ep-a1", "anidb", "71", "b"),
            ("x3", "title-b", "ep-b1", "anidb", "80", ""),
            ("x4", "title-a", "ep-a1", "anidb", "71", "a"),
            ("x5", "title-other", "ep-a2", "anidb", "72", ""),
            ("x6", "title-a", "ep-a1", "anidb", "70", ""),
        ] {
            sqlx::query(
                "INSERT INTO episode_external_ids (
                    id, title_id, episode_id, source, external_id, provenance, source_scope
                ) VALUES (?, ?, ?, ?, ?, 'anibridge', ?)",
            )
            .bind(id)
            .bind(row_title)
            .bind(episode_id)
            .bind(source)
            .bind(external_id)
            .bind(scope)
            .execute(&pool)
            .await
            .expect("insert episode external id");
        }
        let target = || SqlTarget::Sqlite(&pool);
        let key = |ids: &[scryer_application::ScopedExternalId]| {
            ids.iter()
                .map(|id| {
                    format!(
                        "{}/{}/{}/{}",
                        id.scope_id,
                        id.source,
                        id.external_id,
                        id.source_scope.as_deref().unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
        };

        let batched = super::list_episode_external_ids_for_title_query(target(), "title-a")
            .await
            .expect("title listing");
        let mut per_episode = Vec::new();
        for episode_id in ["ep-a1", "ep-a2"] {
            per_episode.extend(
                super::list_episode_external_ids_query(target(), episode_id)
                    .await
                    .expect("episode listing"),
            );
        }
        assert_eq!(key(&batched), key(&per_episode));
        let picked = super::list_scoped_external_ids_query(
            target(),
            super::ExternalIdScope::Episode,
            &["ep-a2".into(), "ep-none".into(), "ep-a1".into()],
        )
        .await
        .expect("listing by episode ids");
        assert_eq!(key(&picked), key(&per_episode));
        assert_eq!(
            key(&batched),
            [
                "ep-a1/anidb/70/",
                "ep-a1/anidb/71/a",
                "ep-a1/anidb/71/b",
                "ep-a2/anidb/72/",
                "ep-a2/tvdb/900/",
            ]
        );
        assert!(
            super::list_episode_external_ids_for_title_query(target(), "title-none")
                .await
                .expect("empty listing")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn absolute_lookup_matches_on_the_titles_own_scale() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query(
            "CREATE TABLE episodes (
                id TEXT PRIMARY KEY, title_id TEXT NOT NULL, collection_id TEXT,
                episode_type TEXT NOT NULL, episode_number TEXT, season_number TEXT,
                episode_label TEXT, title TEXT, air_date TEXT, duration_seconds INTEGER,
                has_multi_audio INTEGER NOT NULL, has_subtitle INTEGER NOT NULL,
                is_filler INTEGER, is_recap INTEGER, absolute_number TEXT,
                contiguous_absolute_number INTEGER, overview TEXT,
                tvdb_id TEXT, tmdb_id TEXT, image_url TEXT, monitored INTEGER NOT NULL,
                created_at TEXT NOT NULL, layout_season_number INTEGER,
                layout_episode_number INTEGER, layout_season_name TEXT
            )",
        )
        .execute(&pool)
        .await
        .expect("create episodes table");
        // `title-c` carries the contiguous scale: a special holds raw 13, so
        // story episode 13 is raw 14 / contiguous 13. `title-r` is raw only.
        for (id, title_id, season, episode, raw, contiguous) in [
            ("c-sp1", "title-c", "0", "1", "13", None),
            ("c-12", "title-c", "1", "12", "12", Some(12_i64)),
            ("c-13", "title-c", "1", "13", "14", Some(13)),
            ("r-13", "title-r", "1", "13", "13", None),
        ] {
            sqlx::query(
                "INSERT INTO episodes (
                    id, title_id, episode_type, episode_number, season_number,
                    absolute_number, contiguous_absolute_number,
                    has_multi_audio, has_subtitle, monitored, created_at
                ) VALUES (?, ?, 'standard', ?, ?, ?, ?, 0, 0, 1, '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .bind(title_id)
            .bind(episode)
            .bind(season)
            .bind(raw)
            .bind(contiguous)
            .execute(&pool)
            .await
            .expect("insert episode");
        }
        let target = || SqlTarget::Sqlite(&pool);

        assert_eq!(
            super::absolute_scale_for_title_query(target(), "title-c")
                .await
                .expect("scale"),
            scryer_domain::AbsoluteScale::Contiguous
        );
        assert_eq!(
            super::absolute_scale_for_title_query(target(), "title-r")
                .await
                .expect("scale"),
            scryer_domain::AbsoluteScale::Raw
        );
        let found = |title_id: &'static str, absolute: &'static str| async move {
            super::find_episode_by_title_and_absolute_number_query(target(), title_id, absolute)
                .await
                .expect("absolute lookup")
                .map(|episode| episode.id)
        };
        assert_eq!(found("title-c", "13").await.as_deref(), Some("c-13"));
        assert_eq!(found("title-c", "14").await, None);
        assert_eq!(found("title-r", "13").await.as_deref(), Some("r-13"));

        let episode =
            super::find_episode_by_title_and_absolute_number_query(target(), "title-c", "13")
                .await
                .expect("absolute lookup")
                .expect("story episode");
        assert_eq!(episode.absolute_number.as_deref(), Some("14"));
        assert_eq!(episode.contiguous_absolute_number, Some(13));
    }

    #[tokio::test]
    async fn batched_ordered_path_lookup_returns_nothing_for_empty_input() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        let batched = list_collections_by_ordered_paths_query(SqlTarget::Sqlite(&pool), &[])
            .await
            .expect("batched lookup");
        assert!(batched.is_empty());
    }

    use super::{
        EpisodeUpdate, EpisodeWrite, Id, ScopedExternalId, ShowRepository, ShowStore,
        StoreDatastore,
    };

    const SCOPED_ID_TABLES: [(&str, &str); 2] = [
        ("collection_external_ids", "collection_id"),
        ("episode_external_ids", "episode_id"),
    ];

    /// Both scoped id tables with the unique indexes of the shipped schema,
    /// plus two rows the replace must never touch: one of another provenance
    /// on the same title, and one another title holds under a key the test
    /// input also names.
    async fn scoped_id_pool() -> sqlx::SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        for (table, scope_column) in SCOPED_ID_TABLES {
            for sql in [
                format!(
                    "CREATE TABLE {table} (
                        id TEXT PRIMARY KEY NOT NULL, title_id TEXT NOT NULL,
                        {scope_column} TEXT NOT NULL, source TEXT NOT NULL,
                        external_id TEXT NOT NULL, provenance TEXT NOT NULL,
                        source_scope TEXT NOT NULL DEFAULT '',
                        created_at TEXT NOT NULL, updated_at TEXT NOT NULL
                    )"
                ),
                format!(
                    "CREATE UNIQUE INDEX idx_{table}_unique ON {table}
                     ({scope_column}, source, external_id, provenance, source_scope)"
                ),
                format!(
                    "CREATE INDEX idx_{table}_title_provenance ON {table} (title_id, provenance)"
                ),
                format!(
                    "INSERT INTO {table} VALUES
                     ('kept-manual', 'title-a', 'scope-1', 'anidb', '100', 'manual', '', 't0', 't0'),
                     ('kept-other', 'title-other', 'scope-shared', 'anidb', '900', 'anibridge', '', 't0', 't0')"
                ),
            ] {
                sqlx::query(sqlx::AssertSqlSafe(sql))
                    .execute(&pool)
                    .await
                    .expect("prepare scoped id table");
            }
        }
        pool
    }

    /// What the replace did before it wrote only the difference: drop the
    /// title's anibridge rows, then insert every id, ignoring repeats.
    async fn replace_scoped_ids_by_delete_then_insert(
        pool: &sqlx::SqlitePool,
        table: &str,
        scope_column: &str,
        title_id: &str,
        scoped_ids: &[ScopedExternalId],
    ) {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE title_id = ? AND provenance = 'anibridge'"
        )))
        .bind(title_id)
        .execute(pool)
        .await
        .expect("delete anibridge rows");
        for scoped_id in scoped_ids {
            let Some((scope_id, source, external_id, source_scope)) =
                super::normalized_scoped_external_id(scoped_id)
            else {
                continue;
            };
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "INSERT OR IGNORE INTO {table}
                 (id, title_id, {scope_column}, source, external_id, provenance, source_scope, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, 'anibridge', ?, 't1', 't1')"
            )))
            .bind(Id::new().0)
            .bind(title_id)
            .bind(scope_id)
            .bind(source)
            .bind(external_id)
            .bind(source_scope)
            .execute(pool)
            .await
            .expect("insert anibridge row");
        }
    }

    /// Every column a reader can tell rows apart by, in a stable order.
    async fn scoped_id_rows(
        pool: &sqlx::SqlitePool,
        table: &str,
        scope_column: &str,
    ) -> Vec<(String, String, String, String, String, String)> {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT title_id, {scope_column}, source, external_id, provenance, source_scope
             FROM {table} ORDER BY 1, 2, 3, 4, 5, 6"
        )))
        .fetch_all(pool)
        .await
        .expect("read scoped id rows")
    }

    /// Row id and creation time per key, to show which rows were rewritten.
    async fn scoped_id_row_identities(
        pool: &sqlx::SqlitePool,
        table: &str,
        scope_column: &str,
    ) -> Vec<(String, String, String, String, String, String)> {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {scope_column}, source, external_id, source_scope, id, created_at
             FROM {table} ORDER BY 1, 2, 3, 4"
        )))
        .fetch_all(pool)
        .await
        .expect("read scoped id row identities")
    }

    async fn sqlite_total_changes(pool: &sqlx::SqlitePool) -> i64 {
        sqlx::query_scalar("SELECT total_changes()")
            .fetch_one(pool)
            .await
            .expect("read total_changes")
    }

    fn scoped(
        scope_id: &str,
        source: &str,
        external_id: &str,
        scope: Option<&str>,
    ) -> ScopedExternalId {
        ScopedExternalId {
            scope_id: scope_id.to_string(),
            source: source.to_string(),
            external_id: external_id.to_string(),
            provenance: "anibridge".to_string(),
            source_scope: scope.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn anibridge_scoped_id_replace_matches_delete_then_insert_and_writes_only_changes() {
        let pool = scoped_id_pool().await;
        let reference = scoped_id_pool().await;
        let store = ShowStore::new(StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        });

        let first = vec![
            scoped("scope-1", "AniDB", "100", None),
            // The same key again, spelled differently, and once more verbatim.
            scoped(" scope-1 ", "anidb", " 100 ", Some("")),
            scoped("scope-1", "AniDB", "100", None),
            scoped("scope-1", "anidb", "100", Some("s1")),
            scoped("scope-2", "mal", "200", Some(" part-a ")),
            // Another title already holds this key.
            scoped("scope-shared", "anidb", "900", None),
            // Skipped: nothing to key the row on.
            scoped("", "anidb", "300", None),
            scoped("scope-3", " ", "300", None),
            scoped("scope-3", "anidb", "", None),
        ];
        let changed = vec![
            scoped("scope-1", "anidb", "100", None),
            scoped("scope-2", "mal", "201", Some("part-a")),
            scoped("scope-4", "anilist", "400", None),
            scoped("scope-4", "anilist", "400", None),
        ];
        // More rows than one statement binds, on the insert and on the delete.
        let wide: Vec<ScopedExternalId> = Vec::from_fn(2_300, |index| {
            scoped(&format!("scope-{index}"), "anidb", &index.to_string(), None)
        });
        let narrow = wide[..3].to_vec();

        let steps: [(&str, &[ScopedExternalId], &[ScopedExternalId]); 7] = [
            ("first", &first, &changed),
            ("unchanged", &first, &changed),
            ("changed", &changed, &first),
            ("swapped back", &first, &changed),
            ("wide", &wide, &wide),
            ("narrow", &narrow, &narrow),
            ("empty", &[], &[]),
        ];
        for (step, collection_ids, episode_ids) in steps {
            let identities_before = [
                scoped_id_row_identities(&pool, "collection_external_ids", "collection_id").await,
                scoped_id_row_identities(&pool, "episode_external_ids", "episode_id").await,
            ];
            let changes_before = sqlite_total_changes(&pool).await;

            store
                .replace_anibridge_scoped_external_ids_for_title(
                    "title-a",
                    collection_ids.to_vec(),
                    episode_ids.to_vec(),
                )
                .await
                .expect("replace scoped ids");

            if step == "unchanged" {
                assert_eq!(
                    sqlite_total_changes(&pool).await,
                    changes_before,
                    "an unchanged mapping must not write a row"
                );
                assert_eq!(
                    [
                        scoped_id_row_identities(&pool, "collection_external_ids", "collection_id")
                            .await,
                        scoped_id_row_identities(&pool, "episode_external_ids", "episode_id").await,
                    ],
                    identities_before,
                    "an unchanged mapping must keep every row as it was"
                );
            }

            for ((table, scope_column), scoped_ids) in SCOPED_ID_TABLES
                .into_iter()
                .zip([collection_ids, episode_ids])
            {
                replace_scoped_ids_by_delete_then_insert(
                    &reference,
                    table,
                    scope_column,
                    "title-a",
                    scoped_ids,
                )
                .await;
                assert_eq!(
                    scoped_id_rows(&pool, table, scope_column).await,
                    scoped_id_rows(&reference, table, scope_column).await,
                    "{table} differs from delete-then-insert after the {step} step"
                );
            }
        }

        // Only the rows the replace does not own are left.
        for (table, scope_column) in SCOPED_ID_TABLES {
            assert_eq!(scoped_id_rows(&pool, table, scope_column).await.len(), 2);
        }
    }

    fn sqlite_show_store(pool: &sqlx::SqlitePool) -> ShowStore {
        ShowStore::new(StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    /// An `episodes` table holding three stored episodes.
    async fn episode_write_pool() -> sqlx::SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query(
            "CREATE TABLE episodes (
                id TEXT PRIMARY KEY, title_id TEXT NOT NULL, collection_id TEXT,
                episode_type TEXT NOT NULL, episode_number TEXT, season_number TEXT,
                episode_label TEXT, title TEXT, air_date TEXT, duration_seconds INTEGER,
                has_multi_audio INTEGER NOT NULL, has_subtitle INTEGER NOT NULL,
                is_filler INTEGER, is_recap INTEGER, absolute_number TEXT,
                contiguous_absolute_number INTEGER, overview TEXT,
                tvdb_id TEXT, tmdb_id TEXT, image_url TEXT, monitored INTEGER NOT NULL,
                created_at TEXT NOT NULL, layout_season_number INTEGER,
                layout_episode_number INTEGER, layout_season_name TEXT
            )",
        )
        .execute(&pool)
        .await
        .expect("create episodes table");
        let store = sqlite_show_store(&pool);
        for number in 1..=3 {
            let mut stored = fixture_episode(&format!("stored-{number}"), number);
            stored.contiguous_absolute_number = Some(number);
            store
                .create_episode(stored)
                .await
                .expect("seed stored episode");
        }
        pool
    }

    fn fixture_episode(id: &str, number: i32) -> scryer_domain::Episode {
        scryer_domain::Episode {
            id: id.to_string(),
            title_id: "title-a".to_string(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(number.to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some(format!("Fixture {number}")),
            title: Some(format!("Fixture {number}")),
            air_date: None,
            duration_seconds: Some(1_440),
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
            layout: None,
            created_at: chrono::DateTime::from_timestamp(1_767_225_600, 0)
                .expect("fixture timestamp"),
        }
    }

    async fn stored_text(pool: &sqlx::SqlitePool, sql: &'static str) -> String {
        sqlx::query_scalar(sql)
            .fetch_one(pool)
            .await
            .expect("read stored text")
    }

    /// An episode whose stored type this version does not know reads as
    /// unknown, and an update to anything else leaves the stored text alone.
    #[tokio::test]
    async fn an_unknown_stored_episode_type_reads_as_unknown_and_survives_an_update() {
        let pool = episode_write_pool().await;
        let store = sqlite_show_store(&pool);
        sqlx::query("UPDATE episodes SET episode_type = 'chapter' WHERE id = 'stored-1'")
            .execute(&pool)
            .await
            .expect("store an unknown type");

        let read = store
            .get_episode_by_id("stored-1")
            .await
            .expect("read episode")
            .expect("episode present");
        assert_eq!(read.episode_type, scryer_domain::EpisodeType::Unknown);

        let retitled = EpisodeUpdate {
            title: Some(Some("Retitled".to_string())),
            ..Default::default()
        };
        store
            .update_episode("stored-1", retitled)
            .await
            .expect("update title");
        let stored = "SELECT episode_type FROM episodes WHERE id = 'stored-1'";
        assert_eq!(stored_text(&pool, stored).await, "chapter");

        // Naming a type still writes it.
        let typed = EpisodeUpdate {
            episode_type: Some(scryer_domain::EpisodeType::Special),
            ..Default::default()
        };
        store
            .update_episode("stored-1", typed)
            .await
            .expect("update type");
        assert_eq!(stored_text(&pool, stored).await, "special");
    }

    #[tokio::test]
    async fn an_unknown_stored_collection_type_reads_as_unknown_and_survives_an_update() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        sqlx::query(
            "CREATE TABLE collections (
                id TEXT PRIMARY KEY, title_id TEXT NOT NULL, collection_type TEXT NOT NULL,
                collection_index TEXT NOT NULL, label TEXT, ordered_path TEXT,
                narrative_order TEXT, first_episode_number TEXT, last_episode_number TEXT,
                monitored INTEGER NOT NULL, created_at TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("create collections table");
        sqlx::query(
            "INSERT INTO collections
                (id, title_id, collection_type, collection_index, monitored, created_at)
             VALUES ('volume-1', 'title-a', 'volume', '0', 1, '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("insert collection");
        let store = sqlite_show_store(&pool);

        let read = store
            .get_collection_by_id("volume-1")
            .await
            .expect("read collection")
            .expect("collection present");
        assert_eq!(read.collection_type, scryer_domain::CollectionType::Unknown);
        assert!(
            store
                .list_primary_collection_summaries(&["title-a".to_string()])
                .await
                .expect("read summaries")
                .is_empty()
        );

        let relabelled = scryer_application::CollectionUpdate {
            label: Some("Relabelled".to_string()),
            ..Default::default()
        };
        store
            .update_collection("volume-1", relabelled)
            .await
            .expect("update label");
        assert_eq!(
            stored_text(&pool, "SELECT collection_type FROM collections").await,
            "volume"
        );
    }

    fn fixture_update(episode_id: &str, update: EpisodeUpdate) -> EpisodeWrite {
        EpisodeWrite::Update {
            episode_id: episode_id.to_string(),
            update,
        }
    }

    async fn create_layout_assignments_table(pool: &sqlx::SqlitePool) {
        sqlx::query(
            "CREATE TABLE title_library_layout_assignments (
                title_id TEXT NOT NULL, numbering TEXT NOT NULL, entry_key TEXT NOT NULL,
                season_number INTEGER NOT NULL, anidb_id INTEGER, anilist_id INTEGER,
                mal_id INTEGER, created_at TEXT NOT NULL,
                PRIMARY KEY (title_id, numbering, entry_key)
            )",
        )
        .execute(pool)
        .await
        .expect("create layout assignments table");
        sqlx::query(
            "CREATE UNIQUE INDEX title_library_layout_assignments_season
                ON title_library_layout_assignments (title_id, numbering, season_number)",
        )
        .execute(pool)
        .await
        .expect("create layout season index");
        // A layout write reads which episodes have files.
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS file_episode_map (
                file_id TEXT NOT NULL, episode_id TEXT NOT NULL,
                PRIMARY KEY (file_id, episode_id)
            )",
        )
        .execute(pool)
        .await
        .expect("create file episode map table");
    }

    fn layout(
        season: i32,
        episode: i32,
        name: Option<&str>,
    ) -> Option<scryer_domain::EpisodeLayout> {
        Some(scryer_domain::EpisodeLayout {
            season_number: season,
            episode_number: episode,
            season_name: name.map(str::to_string),
        })
    }

    async fn stored_layouts(
        store: &ShowStore,
    ) -> Vec<(String, Option<scryer_domain::EpisodeLayout>)> {
        store
            .list_episodes_for_title("title-a")
            .await
            .expect("list episodes")
            .into_iter()
            .map(|episode| (episode.id, episode.layout))
            .collect()
    }

    #[tokio::test]
    async fn episode_layouts_write_read_back_and_clear() {
        let pool = episode_write_pool().await;
        create_layout_assignments_table(&pool).await;
        let store = sqlite_show_store(&pool);

        // Rows written before any layout read back with none.
        assert!(
            stored_layouts(&store)
                .await
                .iter()
                .all(|(_, layout)| layout.is_none())
        );

        let frozen = scryer_domain::LayoutSeasonAssignment {
            entry_key: "anidb:61002".into(),
            season_number: 2,
            anidb_id: Some(61002),
            anilist_id: Some(71002),
            ..Default::default()
        };
        store
            .apply_episode_layouts(
                "title-a",
                "community",
                &[],
                std::slice::from_ref(&frozen),
                &[
                    scryer_application::EpisodeLayoutWrite {
                        episode_id: "stored-1".into(),
                        layout: layout(2, 1, Some("Fixture Saga Part 2")),
                        entry_key: Some("anidb:61002".into()),
                    },
                    scryer_application::EpisodeLayoutWrite {
                        episode_id: "stored-3".into(),
                        layout: layout(2, 3, None),
                        entry_key: Some("anidb:61002".into()),
                    },
                ],
            )
            .await
            .expect("write layouts");

        assert_eq!(
            stored_layouts(&store).await,
            vec![
                (
                    "stored-1".to_string(),
                    layout(2, 1, Some("Fixture Saga Part 2"))
                ),
                ("stored-2".to_string(), None),
                ("stored-3".to_string(), layout(2, 3, None)),
            ]
        );
        assert_eq!(
            store
                .list_layout_season_assignments("title-a", "community")
                .await
                .expect("list assignments"),
            vec![frozen.clone()]
        );

        // A second freeze of the same entry keeps the first number.
        store
            .apply_episode_layouts(
                "title-a",
                "community",
                &[],
                &[scryer_domain::LayoutSeasonAssignment {
                    entry_key: "anidb:61002".into(),
                    season_number: 5,
                    ..Default::default()
                }],
                &[scryer_application::EpisodeLayoutWrite {
                    episode_id: "stored-1".into(),
                    layout: None,
                    entry_key: None,
                }],
            )
            .await
            .expect("clear one layout");
        assert_eq!(
            store
                .list_layout_season_assignments("title-a", "community")
                .await
                .expect("list assignments"),
            vec![frozen]
        );
        assert_eq!(
            stored_layouts(&store).await[0],
            ("stored-1".to_string(), None)
        );
        assert!(
            store
                .list_layout_season_assignments("title-a", "dvd")
                .await
                .expect("list another numbering")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn an_empty_layout_write_touches_nothing() {
        let pool = episode_write_pool().await;
        create_layout_assignments_table(&pool).await;
        let store = sqlite_show_store(&pool);
        let changes_before = sqlite_total_changes(&pool).await;

        store
            .apply_episode_layouts("title-a", "community", &[], &[], &[])
            .await
            .expect("empty write");

        assert_eq!(sqlite_total_changes(&pool).await, changes_before);
    }

    #[tokio::test]
    async fn a_season_number_another_entry_holds_leaves_the_second_entry_unnumbered() {
        let pool = episode_write_pool().await;
        create_layout_assignments_table(&pool).await;
        let store = sqlite_show_store(&pool);
        let first = scryer_domain::LayoutSeasonAssignment {
            entry_key: "anidb:61002".into(),
            season_number: 2,
            ..Default::default()
        };
        store
            .apply_episode_layouts(
                "title-a",
                "community",
                &[],
                std::slice::from_ref(&first),
                &[scryer_application::EpisodeLayoutWrite {
                    episode_id: "stored-1".into(),
                    layout: layout(2, 1, None),
                    entry_key: Some("anidb:61002".into()),
                }],
            )
            .await
            .expect("first freeze");

        // A writer that planned before the first freeze landed offers the
        // same season to another entry.
        store
            .apply_episode_layouts(
                "title-a",
                "community",
                &[],
                &[scryer_domain::LayoutSeasonAssignment {
                    entry_key: "anidb:61003".into(),
                    season_number: 2,
                    ..Default::default()
                }],
                &[scryer_application::EpisodeLayoutWrite {
                    episode_id: "stored-2".into(),
                    layout: layout(2, 1, None),
                    entry_key: Some("anidb:61003".into()),
                }],
            )
            .await
            .expect("conflicting freeze");

        assert_eq!(
            store
                .list_layout_season_assignments("title-a", "community")
                .await
                .expect("list assignments"),
            vec![first]
        );
        assert_eq!(
            stored_layouts(&store).await,
            vec![
                ("stored-1".to_string(), layout(2, 1, None)),
                ("stored-2".to_string(), None),
                ("stored-3".to_string(), None),
            ]
        );
    }

    #[tokio::test]
    async fn a_rekeyed_freeze_keeps_its_season_under_the_new_key() {
        let pool = episode_write_pool().await;
        create_layout_assignments_table(&pool).await;
        let store = sqlite_show_store(&pool);
        let original = scryer_domain::LayoutSeasonAssignment {
            entry_key: "anilist:71002".into(),
            season_number: 2,
            anilist_id: Some(71002),
            ..Default::default()
        };
        store
            .apply_episode_layouts(
                "title-a",
                "community",
                &[],
                std::slice::from_ref(&original),
                &[],
            )
            .await
            .expect("freeze");
        let rekeyed = scryer_domain::LayoutSeasonAssignment {
            entry_key: "anidb:61002".into(),
            anidb_id: Some(61002),
            ..original.clone()
        };
        store
            .apply_episode_layouts(
                "title-a",
                "community",
                &[scryer_domain::LayoutSeasonRekey {
                    previous_entry_key: original.entry_key.clone(),
                    assignment: rekeyed.clone(),
                }],
                &[],
                &[],
            )
            .await
            .expect("rekey");

        assert_eq!(
            store
                .list_layout_season_assignments("title-a", "community")
                .await
                .expect("list assignments"),
            vec![rekeyed]
        );
    }

    #[tokio::test]
    async fn a_layout_season_number_past_i32_is_an_error() {
        let pool = episode_write_pool().await;
        create_layout_assignments_table(&pool).await;
        let store = sqlite_show_store(&pool);
        sqlx::query(
            "INSERT INTO title_library_layout_assignments \
             (title_id, numbering, entry_key, season_number, created_at) \
             VALUES ('title-a', 'community', 'anidb:61002', 4294967296, '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed oversized row");

        assert!(
            store
                .list_layout_season_assignments("title-a", "community")
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn batched_episode_writes_match_one_call_per_write_through_failing_rows() {
        let batched_pool = episode_write_pool().await;
        let per_row_pool = episode_write_pool().await;
        let batched_store = sqlite_show_store(&batched_pool);
        let per_row_store = sqlite_show_store(&per_row_pool);

        // The first chunk holds three writes that fail on their own, so it
        // is replayed write by write; the chunks after it commit whole.
        let mut writes = vec![
            fixture_update(
                "stored-1",
                EpisodeUpdate {
                    title: Some(Some("Refreshed".to_string())),
                    ..Default::default()
                },
            ),
            fixture_update(
                "stored-1",
                EpisodeUpdate {
                    monitored: Some(false),
                    ..Default::default()
                },
            ),
            EpisodeWrite::Create(fixture_episode("created-10", 10)),
            fixture_update(
                "never-stored",
                EpisodeUpdate {
                    monitored: Some(false),
                    ..Default::default()
                },
            ),
            // The id is taken by the create two writes up.
            EpisodeWrite::Create(fixture_episode("created-10", 11)),
            fixture_update(
                "stored-2",
                EpisodeUpdate {
                    contiguous_absolute_number: Some(None),
                    ..Default::default()
                },
            ),
            fixture_update("stored-3", EpisodeUpdate::default()),
            // Reads the episode an earlier write of the same batch created.
            fixture_update(
                "created-10",
                EpisodeUpdate {
                    air_date: Some(Some("2026-02-02".to_string())),
                    ..Default::default()
                },
            ),
        ];
        let failing = [3_usize, 4, 6];
        for number in 100..(100 + 2 * super::EPISODE_WRITE_CHUNK as i32 + 7) {
            writes.push(EpisodeWrite::Create(fixture_episode(
                &format!("created-{number}"),
                number,
            )));
        }

        let batched = batched_store.apply_episode_writes(writes.clone()).await;
        let mut per_row = Vec::with_capacity(writes.len());
        for write in writes.clone() {
            per_row.push(match write {
                EpisodeWrite::Create(episode) => per_row_store.create_episode(episode).await,
                EpisodeWrite::Update { episode_id, update } => {
                    per_row_store.update_episode(&episode_id, update).await
                }
            });
        }

        assert_eq!(batched.len(), writes.len());
        for (index, (batched, per_row)) in batched.iter().zip(&per_row).enumerate() {
            assert_eq!(
                batched.is_err(),
                failing.contains(&index),
                "write {index} outcome"
            );
            match (batched, per_row) {
                (Ok(batched), Ok(per_row)) => assert_eq!(batched, per_row, "write {index}"),
                (Err(batched), Err(per_row)) => assert_eq!(
                    std::mem::discriminant(batched),
                    std::mem::discriminant(per_row),
                    "write {index} error kind"
                ),
                _ => panic!("write {index} succeeded on one path and failed on the other"),
            }
        }
        assert_eq!(
            batched[6]
                .as_ref()
                .expect_err("an empty update is refused")
                .validation_reason(),
            Some(crate::error_reasons::ShowStoreReason::EpisodeUpdateEmpty.code())
        );

        let stored = |pool: sqlx::SqlitePool| async move {
            super::list_episodes_for_title_query(SqlTarget::Sqlite(&pool), "title-a")
                .await
                .expect("list stored episodes")
        };
        let batched_rows = stored(batched_pool).await;
        assert_eq!(batched_rows, stored(per_row_pool).await);
        assert_eq!(batched_rows.len(), writes.len() - failing.len() - 4 + 3);
        let refreshed = batched_rows
            .iter()
            .find(|episode| episode.id == "stored-1")
            .expect("stored-1 kept");
        assert_eq!(refreshed.title.as_deref(), Some("Refreshed"));
        assert!(!refreshed.monitored);
    }

    #[tokio::test]
    async fn stale_series_movie_link_check_matches_the_rows_the_update_would_touch() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        for sql in [
            "CREATE TABLE series_movie_links (
                id TEXT PRIMARY KEY, series_title_id TEXT NOT NULL, source TEXT,
                metadata_active INTEGER NOT NULL, monitored INTEGER NOT NULL,
                monitoring_override INTEGER, updated_at TEXT NOT NULL
            )",
            "CREATE INDEX idx_series_movie_links_title ON series_movie_links(series_title_id)",
            "INSERT INTO series_movie_links VALUES
             ('link-a1', 'title-a', 'anibridge', 1, 1, NULL, 't0'),
             ('link-a2', 'title-a', 'anibridge', 1, 1, NULL, 't0'),
             ('link-a3', 'title-a', 'manual', 1, 1, NULL, 't0'),
             ('link-a4', 'title-a', NULL, 1, 1, NULL, 't0'),
             ('link-b1', 'title-b', 'anibridge', 1, 1, NULL, 't0'),
             ('link-c1', 'title-c', 'manual', 1, 1, NULL, 't0')",
        ] {
            sqlx::query(sql)
                .execute(&pool)
                .await
                .expect("prepare series movie links");
        }
        let store = sqlite_show_store(&pool);
        let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

        // (title, retained links, links the update deactivates)
        let cases: [(&str, Vec<String>, &[&str]); 7] = [
            ("title-a", ids(&["link-a1", "link-a2"]), &[]),
            (
                "title-a",
                ids(&["link-a2", "link-a1", "link-elsewhere"]),
                &[],
            ),
            ("title-c", ids(&[]), &[]),
            ("title-none", ids(&[]), &[]),
            ("title-a", ids(&["link-a1"]), &["link-a2"]),
            ("title-b", ids(&["link-a1"]), &["link-b1"]),
            ("title-a", ids(&[]), &["link-a1", "link-a2"]),
        ];
        for (title_id, retained, deactivated) in cases {
            let active_before: Vec<String> = sqlx::query_scalar(
                "SELECT id FROM series_movie_links WHERE metadata_active = 1 ORDER BY id",
            )
            .fetch_all(&pool)
            .await
            .expect("read active links");
            let changes_before = sqlite_total_changes(&pool).await;
            assert_eq!(
                super::has_stale_series_movie_links_query(
                    SqlTarget::Sqlite(&pool),
                    title_id,
                    &retained
                )
                .await
                .expect("stale link check"),
                !deactivated.is_empty(),
                "{title_id} retaining {retained:?}"
            );

            store
                .delete_stale_series_movie_links(title_id, &retained)
                .await
                .expect("deactivate stale links");

            let active_after: Vec<String> = sqlx::query_scalar(
                "SELECT id FROM series_movie_links WHERE metadata_active = 1 ORDER BY id",
            )
            .fetch_all(&pool)
            .await
            .expect("read active links");
            let expected: Vec<String> = active_before
                .into_iter()
                .filter(|id| !deactivated.contains(&id.as_str()))
                .collect();
            assert_eq!(active_after, expected, "{title_id} retaining {retained:?}");
            assert_eq!(
                sqlite_total_changes(&pool).await - changes_before,
                deactivated.len() as i64,
                "{title_id} retaining {retained:?} wrote only the rows it deactivated"
            );
        }
    }

    #[tokio::test]
    async fn film_file_links_are_found_from_either_side_and_cleared_by_either_id() {
        use scryer_application::{FilmFileLink, FilmFileLinkState};
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open SQLite pool");
        for sql in [
            "CREATE TABLE series_movie_links (
                id TEXT PRIMARY KEY, series_title_id TEXT NOT NULL,
                linked_movie_title_id TEXT, file_link_state TEXT,
                file_link_reason TEXT, file_linked_at TEXT
            )",
            "INSERT INTO series_movie_links (id, series_title_id) VALUES
             ('link-a', 'series-a'), ('link-b', 'series-a'), ('link-c', 'series-c')",
        ] {
            sqlx::query(sql)
                .execute(&pool)
                .await
                .expect("prepare series movie links");
        }
        let store = sqlite_show_store(&pool);
        let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

        assert!(
            store
                .list_film_file_links_for_titles(&ids(&["series-a"]))
                .await
                .expect("list before any pair")
                .is_empty()
        );
        let linked = FilmFileLink {
            series_movie_link_id: "link-a".into(),
            series_title_id: "series-a".into(),
            movie_title_id: "movie-a".into(),
            state: FilmFileLinkState::Linked,
            reason: None,
            linked_at: Some("2026-01-01T00:00:00Z".into()),
        };
        store
            .set_film_file_link(&linked)
            .await
            .expect("record pair");
        let broken = FilmFileLink {
            series_movie_link_id: "link-c".into(),
            series_title_id: "series-c".into(),
            movie_title_id: "movie-c".into(),
            state: FilmFileLinkState::Broken,
            reason: Some("FILM_LINK_CROSS_VOLUME".into()),
            linked_at: None,
        };
        store
            .set_film_file_link(&broken)
            .await
            .expect("record broken pair");
        let missing = FilmFileLink {
            series_movie_link_id: "link-missing".into(),
            ..linked.clone()
        };
        assert!(store.set_film_file_link(&missing).await.is_err());

        // Found from the series side, from the movie side, and once when both
        // sides are asked for.
        for query in [
            ids(&["series-a"]),
            ids(&["movie-a"]),
            ids(&["series-a", "movie-a"]),
        ] {
            assert_eq!(
                store
                    .list_film_file_links_for_titles(&query)
                    .await
                    .expect("list pairs"),
                vec![linked.clone()],
                "{query:?}"
            );
        }
        assert_eq!(
            store
                .list_film_file_links_for_titles(&ids(&["movie-c", "series-a"]))
                .await
                .expect("list both pairs"),
            vec![linked.clone(), broken.clone()]
        );

        store
            .clear_film_file_links(&[], &ids(&["movie-a"]))
            .await
            .expect("clear by movie title");
        assert!(
            store
                .list_film_file_links_for_titles(&ids(&["series-a"]))
                .await
                .expect("list after clear")
                .is_empty()
        );
        store
            .clear_film_file_links(&ids(&["link-c"]), &[])
            .await
            .expect("clear by series movie link");
        let remaining: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM series_movie_links
             WHERE linked_movie_title_id IS NOT NULL OR file_link_state IS NOT NULL",
        )
        .fetch_one(&pool)
        .await
        .expect("count pairs");
        assert_eq!(remaining, 0);
        let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM series_movie_links")
            .fetch_one(&pool)
            .await
            .expect("count links");
        assert_eq!(rows, 3, "clearing a pair keeps the series movie links");
    }
}

#[cfg(test)]
mod bridge_cache_tests;
