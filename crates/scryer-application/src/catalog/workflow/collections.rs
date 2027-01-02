fn anibridge_scoped_external_ids_from_mappings(
    anime_mappings: &[AnimeMapping],
    season_number_to_collection: &HashMap<i32, String>,
    episodes_by_number: &HashMap<(i32, i32), Episode>,
) -> (Vec<ScopedExternalId>, Vec<ScopedExternalId>) {
    let known_episodes_by_season = known_episode_numbers_by_season(episodes_by_number);
    let mut collection_ids = Vec::new();
    let mut episode_ids = Vec::new();
    let mut seen_collections = HashSet::new();
    let mut seen_episodes = HashSet::new();

    for mapping in anime_mappings {
        let external_ids = anime_mapping_external_ids(mapping);
        if external_ids.is_empty() {
            continue;
        }
        let source_scope = non_empty_scope(mapping.mapping_type.as_str());

        if mapping.episode_mappings.is_empty() {
            if let Some(season) = mapping.thetvdb_season
                && let Some(collection_id) = season_number_to_collection.get(&season)
            {
                push_scoped_external_ids(
                    &mut collection_ids,
                    &mut seen_collections,
                    collection_id,
                    &external_ids,
                    source_scope.as_deref(),
                );
            }
            continue;
        }

        let mut covered_by_season = HashMap::<i32, std::collections::BTreeSet<i32>>::new();
        for episode_mapping in &mapping.episode_mappings {
            if episode_mapping.episode_start > episode_mapping.episode_end {
                continue;
            }
            let Some(known_episode_numbers) =
                known_episodes_by_season.get(&episode_mapping.tvdb_season)
            else {
                continue;
            };
            for episode_number in known_episode_numbers
                .range(episode_mapping.episode_start..=episode_mapping.episode_end)
                .copied()
            {
                let Some(episode) =
                    episodes_by_number.get(&(episode_mapping.tvdb_season, episode_number))
                else {
                    continue;
                };
                push_scoped_external_ids(
                    &mut episode_ids,
                    &mut seen_episodes,
                    &episode.id,
                    &external_ids,
                    source_scope.as_deref(),
                );
                covered_by_season
                    .entry(episode_mapping.tvdb_season)
                    .or_default()
                    .insert(episode_number);
            }
        }

        for (season, covered) in covered_by_season {
            let Some(known) = known_episodes_by_season.get(&season) else {
                continue;
            };
            let Some(collection_id) = season_number_to_collection.get(&season) else {
                continue;
            };
            if !known.is_empty() && known.iter().all(|episode| covered.contains(episode)) {
                push_scoped_external_ids(
                    &mut collection_ids,
                    &mut seen_collections,
                    collection_id,
                    &external_ids,
                    source_scope.as_deref(),
                );
            }
        }
    }

    (collection_ids, episode_ids)
}
fn known_episode_numbers_by_season(
    episodes_by_number: &HashMap<(i32, i32), Episode>,
) -> HashMap<i32, std::collections::BTreeSet<i32>> {
    let mut known = HashMap::<i32, std::collections::BTreeSet<i32>>::new();
    for (season, episode_number) in episodes_by_number.keys().copied() {
        known.entry(season).or_default().insert(episode_number);
    }
    known
}

// Every argument is a distinct slice of the hydration pass; bundling them
// would only move the shape into a one-off struct.
#[allow(clippy::too_many_arguments)]
async fn sync_series_movie_links(
    app: &AppUseCase,
    title: &Title,
    anime_movies: &[&AnimeMovie],
    movie_metadata: &HashMap<i64, crate::MovieMetadata>,
    anime_mappings: &[AnimeMapping],
    season_last_aired: &std::collections::BTreeMap<i32, String>,
    episodes_by_number: &HashMap<(i32, i32), Episode>,
    monitor_selection: Option<&MonitorSelection>,
) {
    if anime_movies.is_empty() {
        if let Err(err) = app
            .services
            .catalog
            .shows
            .delete_stale_series_movie_links(&title.id, &[])
            .await
        {
            warn!(
                title_id = %title.id,
                error = %err,
                "failed to prune stale series movie links"
            );
        }
        return;
    }

    let mut mapping_episode_links: HashMap<String, Vec<(i32, i32)>> = HashMap::new();
    for mapping in anime_mappings {
        let identity_keys = anime_mapping_identity_keys(mapping);
        if identity_keys.is_empty() || mapping.episode_mappings.is_empty() {
            continue;
        }
        let mut linked_episodes = Vec::new();
        for episode_mapping in &mapping.episode_mappings {
            for episode_number in episode_mapping.episode_start..=episode_mapping.episode_end {
                linked_episodes.push((episode_mapping.tvdb_season, episode_number));
            }
        }
        for key in identity_keys {
            mapping_episode_links
                .entry(key)
                .or_default()
                .extend(linked_episodes.iter().copied());
        }
    }

    let mut movies_by_position: std::collections::BTreeMap<i32, Vec<&AnimeMovie>> =
        std::collections::BTreeMap::new();
    for movie in anime_movies {
        let after_season = if movie.placement == "specials" {
            0
        } else {
            anime_movie_after_season(movie, season_last_aired)
        };
        movies_by_position
            .entry(after_season)
            .or_default()
            .push(*movie);
    }

    let mut retained_link_ids = Vec::new();
    for (after_season, movies) in &mut movies_by_position {
        movies.sort_by(|left, right| {
            anime_movie_release_sort_key(left)
                .cmp(&anime_movie_release_sort_key(right))
                .then_with(|| left.name.cmp(&right.name))
        });

        for (seq, movie) in movies.iter().enumerate() {
            let narrative_order = format!("{}.{}", after_season, seq + 1);
            let linked_episode_id = anime_movie_identity_keys(movie)
                .iter()
                .filter_map(|key| mapping_episode_links.get(key.as_str()))
                .flatten()
                .find_map(|(season, episode_number)| {
                    episodes_by_number
                        .get(&(*season, *episode_number))
                        .map(|episode| episode.id.clone())
                });
            let mut movie_entity = movie_entity_from_anime_movie(movie);
            if let Some(metadata) = movie
                .movie_tvdb_id
                .and_then(|tvdb_id| movie_metadata.get(&tvdb_id))
            {
                movie_entity.ratings = Some(metadata.ratings.clone());
                movie_entity.credits = Some(metadata.credits.clone());
            }
            let link = series_movie_link_from_anime_movie(
                &title.id,
                movie,
                movie_entity,
                narrative_order,
                *after_season,
                linked_episode_id,
                title_policy_monitors_series_movie(
                    title,
                    movie.continuity_status.as_str(),
                    true,
                    monitor_selection,
                    &monitor_selection_external_ids_from_anime_movie(movie),
                ),
            );

            match app
                .services
                .catalog
                .shows
                .upsert_series_movie_link(link)
                .await
            {
                Ok(saved) => retained_link_ids.push(saved.id),
                Err(err) => {
                    warn!(
                        title_id = %title.id,
                        movie = %movie.name,
                        error = %err,
                        "failed to sync series movie link"
                    );
                }
            }
        }
    }

    if let Err(err) = app
        .services
        .catalog
        .shows
        .delete_stale_series_movie_links(&title.id, &retained_link_ids)
        .await
    {
        warn!(
            title_id = %title.id,
            error = %err,
            "failed to deactivate stale series movie links"
        );
    }

    match app
        .services
        .catalog
        .shows
        .list_series_movie_links_for_title(&title.id)
        .await
    {
        Ok(links) => {
            for link in links.into_iter().filter(|link| {
                link.source.as_deref() == Some("anibridge")
                    && !link.metadata_active
                    && link.monitoring_override != Some(true)
            }) {
                if let Err(err) = app
                    .services
                    .workflow
                    .acquisition_scope_states
                    .delete_acquisition_scope_states_for_series_movie_link(&link.id)
                    .await
                {
                    warn!(
                        title_id = %title.id,
                        series_movie_link_id = %link.id,
                        error = %err,
                        "failed to clear acquisition state for inactive series movie link"
                    );
                }
            }
        }
        Err(err) => warn!(
            title_id = %title.id,
            error = %err,
            "failed to load inactive series movie links after metadata sync"
        ),
    }
}

impl AppUseCase {
    #[cfg(test)]
    pub(crate) async fn create_series_seasons_and_episodes(
        &self,
        title: &Title,
        seasons: &[SeasonMetadata],
        episodes: &[EpisodeMetadata],
        anime_mappings: &[AnimeMapping],
        anime_movies: &[AnimeMovie],
    ) {
        self.create_series_catalog(
            title,
            SeriesCatalogMetadata {
                seasons,
                episodes,
                official_episodes: None,
                created_unmonitored: &HashSet::new(),
                anime_mappings,
                anime_movies,
                movie_metadata: &HashMap::new(),
            },
        )
        .await;
    }

    async fn create_series_catalog(&self, title: &Title, metadata: SeriesCatalogMetadata<'_>) {
        let SeriesCatalogMetadata {
            seasons,
            episodes,
            official_episodes,
            created_unmonitored,
            anime_mappings,
            anime_movies,
            movie_metadata,
        } = metadata;
        let monitor_type = if title.monitored {
            title.options.effective_monitor_type()
        } else {
            MonitorType::None
        };
        // Loaded once per hydration pass: advanced monitoring reads the
        // title's stored selection for every season, episode and movie link.
        let monitor_selection = if monitor_type.uses_selection() {
            match self
                .services
                .catalog
                .titles
                .get_title_monitor_selection(&title.id)
                .await
            {
                Ok(selection) => selection,
                Err(err) => {
                    warn!(
                        title_id = %title.id,
                        error = %err,
                        "failed to load advanced monitor selection; treating it as empty"
                    );
                    None
                }
            }
        } else {
            None
        };
        let monitor_selection = monitor_selection.as_ref();
        tracing::debug!(
            title_id = %title.id,
            monitor_type = monitor_type.code(),
            episode_count = episodes.len(),
            "creating series seasons and episodes"
        );

        // Fetch existing collections so we can reuse them instead of creating
        // duplicates on every metadata refresh cycle.
        let existing_collections = self
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await
            .unwrap_or_default();
        let mut existing_collections_by_id: std::collections::HashMap<String, Collection> =
            existing_collections
                .iter()
                .map(|collection| (collection.id.clone(), collection.clone()))
                .collect();
        let mut existing_collection_map: std::collections::HashMap<
            (CollectionType, String),
            String,
        > = existing_collections
            .iter()
            .map(|c| {
                (
                    (c.collection_type, c.collection_index.clone()),
                    c.id.clone(),
                )
            })
            .collect();
        if !existing_collection_map.contains_key(&(CollectionType::Specials, "0".to_string()))
            && let Some(legacy_specials_id) = existing_collections
                .iter()
                .find(|collection| is_logical_specials_collection(collection))
                .map(|collection| collection.id.clone())
        {
            existing_collection_map.insert(
                (CollectionType::Specials, "0".to_string()),
                legacy_specials_id,
            );
        }
        let existing_episodes = self
            .services
            .catalog
            .shows
            .list_episodes_for_title(&title.id)
            .await
            .unwrap_or_default();
        // Rows carrying a contiguous number, kept aside so the ones the
        // incoming metadata no longer names can be cleared after the sync.
        let existing_contiguous_episode_ids: Vec<String> = existing_episodes
            .iter()
            .filter(|episode| {
                episode.contiguous_absolute_number.is_some() && episode.episode_type.is_known()
            })
            .map(|episode| episode.id.clone())
            .collect();
        let mut existing_episode_lookup: std::collections::HashMap<(String, String), Episode> =
            existing_episodes
                .into_iter()
                .filter_map(|episode| {
                    let season_number = episode.season_number.clone()?;
                    let episode_number = episode.episode_number.clone()?;
                    Some(((season_number, episode_number), episode))
                })
                .collect();
        let mut refreshed_episode_ids: HashSet<String> = HashSet::new();

        // Build a map from season number -> collection_id for episode assignment.
        // Only create one collection per season number, preferring "official" episode_type.
        let mut best_season_by_number: std::collections::HashMap<i32, &SeasonMetadata> =
            std::collections::HashMap::new();
        for season in seasons {
            let existing = best_season_by_number.get(&season.number);
            if existing.is_none() || season.episode_type == "official" {
                best_season_by_number.insert(season.number, season);
            }
        }

        // Read only when a specials season or episode is about to be created,
        // once per pass: a refresh that creates neither costs no settings read.
        let mut monitor_specials: Option<bool> = None;
        let resolves_specials = !monitor_type.uses_selection();

        let inter_season_movies = if crate::facet_definition(&title.facet).has_filler_policies {
            if let Some(per_title) = title.options.inter_season_movies {
                per_title
            } else {
                self.resolve_library_bool_setting(
                    "anime.inter_season_movies",
                    Some(&title.library_id),
                    Some(title.facet.as_str()),
                    true,
                )
                .await
                .unwrap_or(true)
            }
        } else {
            false
        };

        // Regular seasons should auto-monitor on creation even before SMG has
        // episode rows. Specials still require episode data so empty season-0
        // shells do not become monitored unless they are backed by episodes.
        let seasons_with_episodes: std::collections::HashSet<i32> =
            episodes.iter().map(|ep| ep.season_number).collect();

        let derived_anime_movies: Vec<&AnimeMovie> =
            if crate::facet_definition(&title.facet).has_filler_policies && inter_season_movies {
                anime_movies
                    .iter()
                    .filter(|movie| {
                        !movie.name.trim().is_empty()
                            && matches!(movie.association_confidence.as_str(), "medium" | "high")
                    })
                    .collect()
            } else {
                vec![]
            };

        let mut season_number_to_collection: std::collections::HashMap<i32, String> =
            std::collections::HashMap::new();

        for season in best_season_by_number.values() {
            let collection_type = if season.number == 0 {
                CollectionType::Specials
            } else {
                CollectionType::Season
            };
            let collection_index = season.number.to_string();
            if let Some(existing_id) =
                existing_collection_map.get(&(collection_type, collection_index.clone()))
            {
                // Update language-sensitive label if it changed
                if !season.label.is_empty()
                    && let Some(existing) = existing_collections_by_id.get(existing_id)
                    && existing.label.as_deref() != Some(&season.label)
                {
                    let _ = self
                        .services
                        .catalog
                        .shows
                        .update_collection(
                            existing_id,
                            CollectionUpdate {
                                label: Some(season.label.clone()),
                                ..Default::default()
                            },
                        )
                        .await;
                    if let Some(existing) = existing_collections_by_id.get_mut(existing_id) {
                        existing.label = Some(season.label.clone());
                    }
                }
                season_number_to_collection.insert(season.number, existing_id.clone());
                continue;
            }
            // A collection of an unknown type at this number holds the
            // season's place: it is not rewritten, and none is made beside it.
            if let Some(existing_id) =
                existing_collection_map.get(&(CollectionType::Unknown, collection_index.clone()))
            {
                season_number_to_collection.insert(season.number, existing_id.clone());
                continue;
            }

            let season_monitor_specials = if season.number == 0 && resolves_specials {
                self.monitor_specials_once(&mut monitor_specials, title)
                    .await
            } else {
                false
            };
            let season_should_monitor = monitor_type.monitors_season(
                season.number,
                season_monitor_specials,
                monitor_selection,
            );
            let season_monitored = if season.number == 0 {
                seasons_with_episodes.contains(&season.number) && season_should_monitor
            } else {
                season_should_monitor
            };

            let collection = Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type,
                collection_index,
                label: Some(season.label.clone()),
                ordered_path: None,
                narrative_order: Some(season.number.to_string()),
                first_episode_number: None,
                last_episode_number: None,
                monitored: season_monitored,
                created_at: Utc::now(),
            };

            match self
                .services
                .catalog
                .shows
                .create_collection(collection.clone())
                .await
            {
                Ok(created) => {
                    existing_collections_by_id.insert(created.id.clone(), created.clone());
                    season_number_to_collection.insert(season.number, created.id);
                }
                Err(err) => {
                    warn!(
                        title_id = %title.id,
                        season_number = season.number,
                        error = %err,
                        "failed to create season collection"
                    );
                }
            }
        }

        self.store_season_posters(title, &best_season_by_number, &season_number_to_collection)
            .await;

        // Build last-aired date per regular season from the episode data so
        // we can determine where each series movie falls narratively.
        let mut season_last_aired: std::collections::BTreeMap<i32, String> =
            std::collections::BTreeMap::new();
        for ep in official_episodes.unwrap_or(episodes) {
            if ep.season_number > 0 && !ep.aired.is_empty() {
                season_last_aired
                    .entry(ep.season_number)
                    .and_modify(|d| {
                        if ep.aired > *d {
                            *d = ep.aired.clone();
                        }
                    })
                    .or_insert_with(|| ep.aired.clone());
            }
        }

        // Build a lookup from season number → season episode_type for deriving episode type.
        let season_episode_types: std::collections::HashMap<i32, &str> = best_season_by_number
            .iter()
            .map(|(&num, s)| (num, s.episode_type.as_str()))
            .collect();

        let today = Utc::now().format("%Y-%m-%d").to_string();

        let skip_filler = if crate::facet_definition(&title.facet).has_filler_policies {
            let effective = match title.options.filler_policy {
                Some(policy) => policy.code().to_string(),
                None => self
                    .resolve_library_string_setting(
                        "anime.filler_policy",
                        Some(&title.library_id),
                        Some(title.facet.as_str()),
                        "download_all",
                    )
                    .await
                    .unwrap_or_else(|_| "download_all".to_string()),
            };
            effective == "skip_filler"
        } else {
            false
        };
        let skip_recap = if crate::facet_definition(&title.facet).has_filler_policies {
            let effective = match title.options.recap_policy {
                Some(policy) => policy.code().to_string(),
                None => self
                    .resolve_library_string_setting(
                        "anime.recap_policy",
                        Some(&title.library_id),
                        Some(title.facet.as_str()),
                        "download_all",
                    )
                    .await
                    .unwrap_or_else(|_| "download_all".to_string()),
            };
            effective == "skip_recap"
        } else {
            false
        };

        // Episode writes are queued here and applied together after the pass,
        // in the order the pass produced them, instead of one transaction
        // per episode.
        let mut pending_episode_writes: Vec<(EpisodeWrite, HydrationEpisodeWrite)> = Vec::new();
        let mut pending_created_episode_keys: HashSet<(String, String)> = HashSet::new();

        // Under a pilot monitor type, a season someone has opened past its
        // first episode follows the show: an episode discovered later is
        // monitored like the rest of that season.
        // Under first season, any later season with a monitored episode has
        // been opened (by hand or by a rolling lifecycle rule) the same way.
        let opened_pilot_seasons: HashSet<String> =
            if monitor_type.monitors_first_episode_only() {
                existing_episode_lookup
                    .iter()
                    .filter(|((_, number), episode)| episode.monitored && number.trim() != "1")
                    .map(|((season, _), _)| season.clone())
                    .collect()
            } else if monitor_type == MonitorType::FirstSeason {
                existing_episode_lookup
                    .iter()
                    .filter(|(_, episode)| episode.monitored)
                    .map(|((season, _), _)| season.clone())
                    .collect()
            } else {
                HashSet::new()
            };

        for ep in episodes {
            let season_number_key = ep.season_number.to_string();
            let episode_number_key = ep.episode_number.to_string();
            let collection_id = season_number_to_collection.get(&ep.season_number).cloned();

            // Upstream naming one episode twice makes the second row depend
            // on whether the first was created, so the queue is applied
            // before that row is judged.
            if pending_created_episode_keys
                .contains(&(season_number_key.clone(), episode_number_key.clone()))
            {
                self.apply_hydration_episode_writes(
                    title,
                    &mut pending_episode_writes,
                    &mut existing_episode_lookup,
                )
                .await;
                pending_created_episode_keys.clear();
            }

            let air_date = if ep.aired.is_empty() {
                None
            } else {
                Some(ep.aired.clone())
            };
            // A retained, unmonitored season also governs episodes discovered
            // after a scoped lifecycle deletion or a manual unmonitor.
            let collection_unmonitored = collection_id
                .as_ref()
                .and_then(|id| existing_collections_by_id.get(id))
                .is_some_and(|collection| !collection.monitored);
            let episode_monitored = if collection_unmonitored
                || created_unmonitored.contains(&ep.tvdb_id)
                || (skip_filler && ep.is_filler)
                || (skip_recap && ep.is_recap)
            {
                false
            } else {
                // Only a special about to be created reads the setting; an
                // existing episode keeps its own monitored state.
                let episode_monitor_specials = ep.season_number == 0
                    && resolves_specials
                    && !existing_episode_lookup
                        .contains_key(&(season_number_key.clone(), episode_number_key.clone()))
                    && self
                        .monitor_specials_once(&mut monitor_specials, title)
                        .await;
                monitor_type.monitors_episode(
                    ep.season_number,
                    ep.episode_number,
                    air_date.as_deref(),
                    &today,
                    episode_monitor_specials,
                    monitor_selection,
                ) || (ep.season_number > 0 && opened_pilot_seasons.contains(&season_number_key))
            };

            let anime_media_type = if crate::facet_definition(&title.facet).has_anime_entries {
                anime_mappings
                    .iter()
                    .find(|m| m.thetvdb_season == Some(ep.season_number))
                    .map(|m| m.anime_media_type.as_str())
            } else {
                None
            };

            let episode_type = derive_episode_type(
                ep.season_number,
                season_episode_types.get(&ep.season_number).copied(),
                anime_media_type,
            );

            // An existing episode follows upstream on every refresh: text, ids,
            // air date and numbering are rewritten, clearing included, when
            // they differ. Nothing is renamed or moved on disk.
            if let Some(existing) = existing_episode_lookup
                .get(&(season_number_key.clone(), episode_number_key.clone()))
                .cloned()
            {
                // An episode of an unknown type holds its number, so none is
                // made beside it, and is not rewritten.
                if !existing.episode_type.is_known() {
                    continue;
                }
                refreshed_episode_ids.insert(existing.id.clone());
                let new_title = (!ep.name.trim().is_empty()).then(|| ep.name.clone());
                let new_overview = (!ep.overview.trim().is_empty()).then(|| ep.overview.clone());
                let new_tvdb_id = (ep.tvdb_id > 0).then(|| ep.tvdb_id.to_string());
                // A TMDB-primary series' episodes carry TMDB ids instead.
                let new_tmdb_id = ep.tmdb_id.filter(|id| *id > 0).map(|id| id.to_string());
                let new_absolute_number =
                    (!ep.absolute_number.trim().is_empty()).then(|| ep.absolute_number.clone());
                let new_image_url = normalize_episode_image_url(&ep.image_url);
                let title_changed =
                    new_title.as_deref() != stored_episode_text(existing.title.as_deref());
                let overview_changed =
                    new_overview.as_deref() != stored_episode_text(existing.overview.as_deref());
                let tvdb_id_changed =
                    new_tvdb_id.as_deref() != stored_episode_text(existing.tvdb_id.as_deref());
                let tmdb_id_changed =
                    new_tmdb_id.as_deref() != stored_episode_text(existing.tmdb_id.as_deref());
                let air_date_changed =
                    air_date.as_deref() != stored_episode_text(existing.air_date.as_deref());
                let absolute_changed = new_absolute_number.as_deref()
                    != stored_episode_text(existing.absolute_number.as_deref());
                let image_url_changed = new_image_url.as_deref() != existing.image_url.as_deref();
                // SMG recomputes the contiguous scale as TVDB's absolute order
                // changes, so every hydration refreshes it, clearing included.
                let new_contiguous_absolute_number = ep.contiguous_absolute_number;
                let contiguous_changed =
                    new_contiguous_absolute_number != existing.contiguous_absolute_number;
                // The show's skip policy applies when an episode becomes
                // filler or recap. Only that flip unmonitors it, so an operator
                // who re-monitors a flagged episode keeps that choice.
                let unmonitor_for_skip_policy = existing.monitored
                    && ((skip_filler && ep.is_filler && !existing.is_filler)
                        || (skip_recap && ep.is_recap && !existing.is_recap));
                let update = EpisodeUpdate {
                    // A row that took its number in another order arrives
                    // here before its season existed.
                    collection_id: collection_id.filter(|_| existing.collection_id.is_none()),
                    episode_label: title_changed.then(|| new_title.clone()),
                    title: title_changed.then_some(new_title),
                    air_date: air_date_changed.then(|| air_date.clone()),
                    overview: overview_changed.then_some(new_overview),
                    tvdb_id: tvdb_id_changed.then_some(new_tvdb_id),
                    tmdb_id: tmdb_id_changed.then_some(new_tmdb_id),
                    is_filler: (ep.is_filler != existing.is_filler).then_some(ep.is_filler),
                    is_recap: (ep.is_recap != existing.is_recap).then_some(ep.is_recap),
                    image_url: if image_url_changed {
                        new_image_url.clone()
                    } else {
                        None
                    },
                    clear_image_url: image_url_changed && new_image_url.is_none(),
                    absolute_number: absolute_changed.then_some(new_absolute_number),
                    contiguous_absolute_number: contiguous_changed
                        .then_some(new_contiguous_absolute_number),
                    ..Default::default()
                };
                if update.has_changes() {
                    let still_arrived = crate::overlays::still_arrived(
                        existing.image_url.as_deref(),
                        new_image_url.as_deref(),
                    );
                    pending_episode_writes.push((
                        EpisodeWrite::Update {
                            episode_id: existing.id.clone(),
                            update,
                        },
                        HydrationEpisodeWrite::Refreshed { still_arrived },
                    ));
                }
                if unmonitor_for_skip_policy {
                    pending_episode_writes.push((
                        EpisodeWrite::Update {
                            episode_id: existing.id.clone(),
                            update: EpisodeUpdate {
                                monitored: Some(false),
                                ..Default::default()
                            },
                        },
                        HydrationEpisodeWrite::SkipPolicyUnmonitored,
                    ));
                }
                continue;
            }

            let episode = Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id,
                episode_type,
                episode_number: Some(episode_number_key.clone()),
                season_number: Some(season_number_key.clone()),
                episode_label: Some(ep.name.clone()),
                title: Some(ep.name.clone()),
                air_date,
                duration_seconds: if ep.runtime_minutes > 0 {
                    Some(i64::from(ep.runtime_minutes) * 60)
                } else {
                    None
                },
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: ep.is_filler,
                is_recap: ep.is_recap,
                absolute_number: if ep.absolute_number.is_empty() {
                    None
                } else {
                    Some(ep.absolute_number.clone())
                },
                contiguous_absolute_number: ep.contiguous_absolute_number,
                overview: if ep.overview.trim().is_empty() {
                    None
                } else {
                    Some(ep.overview.clone())
                },
                tvdb_id: if ep.tvdb_id > 0 {
                    Some(ep.tvdb_id.to_string())
                } else {
                    None
                },
                tmdb_id: ep.tmdb_id.filter(|id| *id > 0).map(|id| id.to_string()),
                image_url: normalize_episode_image_url(&ep.image_url),
                monitored: episode_monitored,
                created_at: Utc::now(),
            };

            let key = (season_number_key, episode_number_key);
            pending_created_episode_keys.insert(key.clone());
            pending_episode_writes.push((
                EpisodeWrite::Create(episode),
                HydrationEpisodeWrite::Created {
                    key,
                    episode_number: ep.episode_number,
                },
            ));
        }

        // A row the incoming metadata no longer names (TVDB renumbered its
        // key away) keeps whatever contiguous number it last had, which a
        // renumbered episode may now carry too. Clear only that column; the
        // raw absolute keeps its existing behaviour. An empty response names
        // nothing and must not wipe the scale.
        if !episodes.is_empty() {
            for episode_id in existing_contiguous_episode_ids
                .iter()
                .filter(|episode_id| !refreshed_episode_ids.contains(*episode_id))
            {
                pending_episode_writes.push((
                    EpisodeWrite::Update {
                        episode_id: episode_id.clone(),
                        update: EpisodeUpdate {
                            contiguous_absolute_number: Some(None),
                            ..Default::default()
                        },
                    },
                    HydrationEpisodeWrite::ContiguousCleared,
                ));
            }
        }
        self.apply_hydration_episode_writes(
            title,
            &mut pending_episode_writes,
            &mut existing_episode_lookup,
        )
        .await;

        if crate::facet_definition(&title.facet).has_anime_entries {
            // Upstream's anime mappings and films name official numbers.
            let episode_lookup_by_number: HashMap<(i32, i32), Episode> = match official_episodes {
                Some(official) => {
                    let by_tvdb_id = existing_episode_lookup
                        .values()
                        .filter_map(|episode| {
                            Some((episode.tvdb_id.as_deref()?.parse::<i64>().ok()?, episode))
                        })
                        .collect::<HashMap<_, _>>();
                    official
                        .iter()
                        .filter_map(|ep| {
                            let row = by_tvdb_id.get(&ep.tvdb_id)?;
                            Some(((ep.season_number, ep.episode_number), (*row).clone()))
                        })
                        .collect()
                }
                None => existing_episode_lookup
                    .values()
                    .filter_map(|episode| {
                        let season = episode.season_number.as_deref()?.parse::<i32>().ok()?;
                        let episode_number =
                            episode.episode_number.as_deref()?.parse::<i32>().ok()?;
                        Some(((season, episode_number), episode.clone()))
                    })
                    .collect(),
            };
            // A season another order splits or merges is not the official
            // season the mappings describe, so it takes none of its ids.
            if official_episodes.is_some() {
                let mut moved_seasons = HashSet::new();
                for ((season, _), episode) in &episode_lookup_by_number {
                    if episode.season_number.as_deref() != Some(season.to_string().as_str()) {
                        moved_seasons.insert(*season);
                        if let Some(now_in) = episode
                            .season_number
                            .as_deref()
                            .and_then(|number| number.parse::<i32>().ok())
                        {
                            moved_seasons.insert(now_in);
                        }
                    }
                }
                season_number_to_collection.retain(|season, _| !moved_seasons.contains(season));
            }

            if inter_season_movies {
                sync_series_movie_links(
                    self,
                    title,
                    &derived_anime_movies,
                    movie_metadata,
                    anime_mappings,
                    &season_last_aired,
                    &episode_lookup_by_number,
                    monitor_selection,
                )
                .await;
            }

            let (collection_external_ids, episode_external_ids) =
                anibridge_scoped_external_ids_from_mappings(
                    anime_mappings,
                    &season_number_to_collection,
                    &episode_lookup_by_number,
                );
            if let Err(err) = self
                .services
                .catalog
                .shows
                .replace_anibridge_scoped_external_ids_for_title(
                    &title.id,
                    collection_external_ids,
                    episode_external_ids,
                )
                .await
            {
                warn!(
                    title_id = %title.id,
                    error = %err,
                    "failed to persist scoped anibridge external IDs"
                );
            }
        }
    }
}

/// What a metadata refresh hands the season and episode sync.
struct SeriesCatalogMetadata<'a> {
    seasons: &'a [SeasonMetadata],
    /// Numbered in the order the title's rows follow.
    episodes: &'a [EpisodeMetadata],
    /// The same series in official numbers, which the anime data uses. `None`
    /// when `episodes` are numbered officially themselves.
    official_episodes: Option<&'a [EpisodeMetadata]>,
    /// Episodes, by TVDB id, that start unmonitored when this creates them.
    created_unmonitored: &'a HashSet<i64>,
    anime_mappings: &'a [AnimeMapping],
    anime_movies: &'a [AnimeMovie],
    movie_metadata: &'a HashMap<i64, crate::MovieMetadata>,
}

/// What a queued episode write of a metadata refresh is for, which decides
/// what its outcome leads to.
enum HydrationEpisodeWrite {
    Created {
        key: (String, String),
        episode_number: i32,
    },
    /// `still_arrived`: the write gives the episode its first still.
    Refreshed {
        still_arrived: bool,
    },
    SkipPolicyUnmonitored,
    ContiguousCleared,
}

impl AppUseCase {
    /// Stores the posters the gateway gave for a title's seasons. One read of
    /// the stored addresses, then one write holding only the seasons whose
    /// address differs; a season the gateway gave no poster keeps its own.
    async fn store_season_posters(
        &self,
        title: &Title,
        seasons: &std::collections::HashMap<i32, &SeasonMetadata>,
        season_collections: &std::collections::HashMap<i32, String>,
    ) {
        let incoming: Vec<(&String, &String)> = seasons
            .iter()
            .filter_map(|(number, season)| {
                Some((season_collections.get(number)?, season.poster_url.as_ref()?))
            })
            .collect();
        if incoming.is_empty() {
            return;
        }
        let shows = &self.services.catalog.shows;
        let stored: std::collections::HashMap<String, String> = match shows
            .list_collection_poster_urls(std::slice::from_ref(&title.id))
            .await
        {
            Ok(posters) => posters
                .into_iter()
                .map(|poster| (poster.collection_id, poster.poster_url))
                .collect(),
            Err(error) => {
                warn!(title_id = %title.id, error = %error, "failed to read season posters");
                return;
            }
        };
        let updates = season_poster_updates(&incoming, &stored);
        if updates.is_empty() {
            return;
        }
        if let Err(error) = shows.update_collection_poster_urls(&updates).await {
            warn!(title_id = %title.id, error = %error, "failed to store season posters");
        }
    }
}

/// The seasons whose incoming poster address differs from the stored one.
fn season_poster_updates(
    incoming: &[(&String, &String)],
    stored: &std::collections::HashMap<String, String>,
) -> Vec<crate::CollectionPosterUrlUpdate> {
    incoming
        .iter()
        .filter(|(collection_id, poster_url)| stored.get(*collection_id) != Some(*poster_url))
        .map(|(collection_id, poster_url)| crate::CollectionPosterUrlUpdate {
            collection_id: (*collection_id).clone(),
            poster_url: (*poster_url).clone(),
        })
        .collect()
}

impl AppUseCase {
    /// Applies the queued episode writes of a metadata refresh and gives each
    /// outcome the handling it had when every write was its own call: a
    /// created episode joins `episode_lookup`, a skip-policy unmonitor runs
    /// the monitoring follow-ups, and a failure is logged for its own row
    /// without stopping the rest.
    async fn apply_hydration_episode_writes(
        &self,
        title: &Title,
        pending: &mut Vec<(EpisodeWrite, HydrationEpisodeWrite)>,
        episode_lookup: &mut std::collections::HashMap<(String, String), Episode>,
    ) {
        if pending.is_empty() {
            return;
        }
        let mut writes = Vec::with_capacity(pending.len());
        let mut purposes = Vec::with_capacity(pending.len());
        for (write, purpose) in pending.drain(..) {
            let episode_id = match &write {
                EpisodeWrite::Create(episode) => episode.id.clone(),
                EpisodeWrite::Update { episode_id, .. } => episode_id.clone(),
            };
            writes.push(write);
            purposes.push((episode_id, purpose));
        }
        let results = self
            .services
            .catalog
            .shows
            .apply_episode_writes(writes)
            .await;
        let mut stills_arrived = false;
        for ((episode_id, purpose), result) in purposes.into_iter().zip(results) {
            match (purpose, result) {
                (HydrationEpisodeWrite::Created { key, .. }, Ok(created)) => {
                    episode_lookup.insert(key, created);
                }
                (HydrationEpisodeWrite::Created { episode_number, .. }, Err(err)) => {
                    warn!(
                        title_id = %title.id,
                        episode_number,
                        error = %err,
                        "failed to create episode"
                    );
                }
                (HydrationEpisodeWrite::Refreshed { .. }, Err(err)) => {
                    warn!(
                        title_id = %title.id,
                        episode_id = %episode_id,
                        error = %err,
                        "failed to refresh episode metadata"
                    );
                }
                (HydrationEpisodeWrite::SkipPolicyUnmonitored, Ok(episode)) => {
                    self.after_episode_monitoring_persisted(&episode, false)
                        .await;
                }
                (HydrationEpisodeWrite::SkipPolicyUnmonitored, Err(err)) => {
                    warn!(
                        title_id = %title.id,
                        episode_id = %episode_id,
                        error = %err,
                        "failed to unmonitor episode under the skip policy"
                    );
                }
                (HydrationEpisodeWrite::ContiguousCleared, Err(err)) => {
                    warn!(
                        title_id = %title.id,
                        episode_id = %episode_id,
                        error = %err,
                        "failed to clear the contiguous absolute number of an episode the metadata no longer names"
                    );
                }
                (HydrationEpisodeWrite::Refreshed { still_arrived }, Ok(_)) => {
                    stills_arrived |= still_arrived;
                }
                (HydrationEpisodeWrite::ContiguousCleared, Ok(_)) => {}
            }
        }
        if stills_arrived {
            // An episode with a file may now have its still to keep.
            self.request_episode_masters_for_titles(std::slice::from_ref(&title.id));
        }
    }
}
impl AppUseCase {
    pub async fn list_primary_collection_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<PrimaryCollectionSummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .catalog
            .shows
            .list_primary_collection_summaries(&title_ids)
            .await
    }
}
impl AppUseCase {
    pub async fn list_title_media_size_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMediaSizeSummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_title_media_size_summaries(&title_ids)
            .await
    }

    pub async fn list_collection_media_size_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<crate::types::CollectionMediaSizeSummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_collection_media_size_summaries(&title_ids)
            .await
    }

    /// The poster addresses of the seasons of the titles the actor may view.
    pub async fn list_collection_poster_urls(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<crate::CollectionPosterUrl>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .catalog
            .shows
            .list_collection_poster_urls(&title_ids)
            .await
    }

    pub async fn list_episode_media_size_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<crate::types::EpisodeMediaSizeSummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_episode_media_size_summaries(&title_ids)
            .await
    }

    /// Byte size of the media file backing a single collection, keyed by the
    /// collection's `ordered_path`. Returns `None` when the actor cannot `View`
    /// the title or when nothing is indexed at that path.
    pub async fn collection_media_size_bytes(
        &self,
        actor: &User,
        title_id: &str,
        ordered_path: &str,
    ) -> AppResult<Option<i64>> {
        let title_ids = [title_id.to_string()];
        let allowed = self
            .filter_title_ids_for_permission(
                actor,
                &title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        if allowed.is_empty() {
            return Ok(None);
        }
        self.services
            .library
            .media_files
            .collection_media_size_bytes(title_id, ordered_path)
            .await
    }
}
impl AppUseCase {
    /// Batch-load media files for many titles, keyed by `title_id`. Titles the
    /// actor cannot `View` are silently dropped (their key is simply absent).
    /// Files of titles in libraries the actor holds no privileged access to are
    /// [redacted](crate::TitleMediaFile::redacted_for_viewer).
    pub async fn list_media_files_for_titles(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<crate::TitleMediaFile>>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        if title_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let privileged_library_ids = self
            .privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let privileged_title_ids = if privileged_library_ids.is_empty() {
            HashSet::new()
        } else {
            self.services
                .catalog
                .titles
                .get_by_ids(&title_ids)
                .await?
                .into_iter()
                .filter(|title| privileged_library_ids.contains(&title.library_id))
                .map(|title| title.id)
                .collect::<HashSet<_>>()
        };
        let mut grouped: HashMap<String, Vec<crate::TitleMediaFile>> = HashMap::new();
        for file in self
            .services
            .library
            .media_files
            .list_media_files_for_titles(&title_ids)
            .await?
        {
            let file = if privileged_title_ids.contains(&file.title_id) {
                file
            } else {
                file.redacted_for_viewer()
            };
            grouped.entry(file.title_id.clone()).or_default().push(file);
        }
        Ok(grouped)
    }
}
impl AppUseCase {
    pub async fn list_title_quality_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleQualitySummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_title_quality_summaries(&title_ids)
            .await
    }

    pub async fn list_title_movie_media_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMovieMediaSummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_title_movie_media_summaries(&title_ids)
            .await
    }
}
impl AppUseCase {
    pub async fn list_title_episode_progress_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleEpisodeProgressSummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_title_episode_progress_summaries(
                &title_ids,
                self.runtime.environment.now().date_naive(),
            )
            .await
    }

    pub async fn list_episode_media_availability(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<crate::types::EpisodeMediaAvailability>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_episode_media_availability(&title_ids)
            .await
    }

    /// Availability for exactly these episodes, keeping only those of titles
    /// the actor may view: the same answers
    /// [`Self::list_episode_media_availability`] gives for them, without
    /// reading the rest of their titles' episodes.
    pub async fn list_episode_media_availability_for_episodes(
        &self,
        actor: &User,
        episode_ids: &[String],
    ) -> AppResult<Vec<crate::types::EpisodeMediaAvailability>> {
        if episode_ids.is_empty() {
            return Ok(Vec::new());
        }
        let availability = self
            .services
            .library
            .media_files
            .list_episode_media_availability_for_episodes(episode_ids)
            .await?;
        let mut title_ids = availability
            .iter()
            .map(|entry| entry.title_id.clone())
            .collect::<Vec<_>>();
        title_ids.sort_unstable();
        title_ids.dedup();
        let viewable = self
            .filter_title_ids_for_permission(
                actor,
                &title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        Ok(availability
            .into_iter()
            .filter(|entry| viewable.contains(&entry.title_id))
            .collect())
    }

    pub async fn list_collection_episode_progress_summaries(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<CollectionEpisodeProgressSummary>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .library
            .media_files
            .list_collection_episode_progress_summaries(
                &title_ids,
                self.runtime.environment.now().date_naive(),
            )
            .await
    }
}
impl AppUseCase {
    pub async fn list_collections(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Vec<Collection>> {
        self.require_title_permission(actor, title_id, scryer_domain::LibraryPermission::View)
            .await?;
        self.services
            .catalog
            .shows
            .list_collections_for_title(title_id)
            .await
    }

    pub async fn list_collections_for_titles(
        &self,
        actor: &User,
        titles: &[Title],
    ) -> AppResult<HashMap<String, Vec<Collection>>> {
        if titles.is_empty() {
            return Ok(HashMap::new());
        }

        let mut library_ids = HashSet::new();
        for title in titles {
            if library_ids.insert(title.library_id.as_str()) {
                self.require_library_permission(
                    actor,
                    &title.library_id,
                    scryer_domain::LibraryPermission::View,
                )
                .await?;
            }
        }

        let title_ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        self.services
            .catalog
            .shows
            .list_collections_for_titles(&title_ids)
            .await
    }

    pub async fn list_series_movie_links(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Vec<scryer_domain::SeriesMovieLink>> {
        self.require_title_permission(actor, title_id, scryer_domain::LibraryPermission::View)
            .await?;
        self.services
            .catalog
            .shows
            .list_series_movie_links_for_title(title_id)
            .await
    }

    /// Every place the film behind `title_id` is tracked twice: as a series
    /// movie of a show and as a movie title, matched by TMDB movie id. A movie
    /// title lists the series movies that name it; a series lists, per series
    /// movie, the movie titles that name the same film. Titles the actor
    /// cannot view are left out.
    pub async fn same_film_pairings_for_title(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Vec<SameFilmPairing>> {
        let Some(title) = self.get_title(actor, title_id).await? else {
            return Ok(Vec::new());
        };
        let mut pairings = Vec::new();

        if let Some(tmdb_id) = movie_tmdb_id(&title) {
            let matches = self
                .services
                .catalog
                .shows
                .list_series_movie_links_by_movie_tmdb_ids(std::slice::from_ref(&tmdb_id))
                .await?;
            let series_ids = matches
                .iter()
                .filter(|found| found.series_title_id != title.id)
                .map(|found| found.series_title_id.clone())
                .collect::<Vec<_>>();
            let visible = self
                .filter_title_ids_for_permission(
                    actor,
                    &series_ids,
                    scryer_domain::LibraryPermission::View,
                )
                .await?
                .into_iter()
                .collect::<HashSet<_>>();
            pairings.extend(
                matches
                    .into_iter()
                    .filter(|found| visible.contains(&found.series_title_id))
                    .map(|found| SameFilmPairing {
                        tmdb_id: found.tmdb_id,
                        series_movie_link_id: found.series_movie_link_id,
                        series_title_id: found.series_title_id,
                        movie_title_id: Some(title.id.clone()),
                    }),
            );
        }

        let links = self
            .services
            .catalog
            .shows
            .list_series_movie_links_for_title(&title.id)
            .await?;
        let link_tmdb_ids = links
            .iter()
            .filter_map(|link| {
                let tmdb_id = link.movie.tmdb_id.as_deref()?.trim();
                (!tmdb_id.is_empty()).then(|| (link.id.clone(), tmdb_id.to_string()))
            })
            .collect::<Vec<_>>();
        if !link_tmdb_ids.is_empty() {
            let mut lookups = link_tmdb_ids
                .iter()
                .map(|(_, tmdb_id)| ("tmdb".to_string(), tmdb_id.clone()))
                .collect::<Vec<_>>();
            lookups.sort();
            lookups.dedup();
            let found = self
                .services
                .catalog
                .titles
                .find_titles_by_external_ids_batch(&lookups)
                .await?;
            let mut movies_by_tmdb_id = HashMap::<String, Vec<String>>::new();
            let mut candidate_ids = Vec::new();
            for ((_, tmdb_id), titles) in lookups.iter().zip(found) {
                for movie in titles {
                    if movie.id == title.id
                        || movie_tmdb_id(&movie).as_deref() != Some(tmdb_id.as_str())
                    {
                        continue;
                    }
                    candidate_ids.push(movie.id.clone());
                    movies_by_tmdb_id
                        .entry(tmdb_id.clone())
                        .or_default()
                        .push(movie.id);
                }
            }
            let visible = self
                .filter_title_ids_for_permission(
                    actor,
                    &candidate_ids,
                    scryer_domain::LibraryPermission::View,
                )
                .await?
                .into_iter()
                .collect::<HashSet<_>>();
            for (link_id, tmdb_id) in link_tmdb_ids {
                for movie_id in movies_by_tmdb_id.get(&tmdb_id).into_iter().flatten() {
                    if visible.contains(movie_id) {
                        pairings.push(SameFilmPairing {
                            tmdb_id: tmdb_id.clone(),
                            series_movie_link_id: link_id.clone(),
                            series_title_id: title.id.clone(),
                            movie_title_id: Some(movie_id.clone()),
                        });
                    }
                }
            }
        }
        Ok(pairings)
    }

    /// The series movies, in libraries the actor can view, that already track
    /// the film with TMDB movie id `tmdb_id`. Used before a movie is added.
    pub async fn series_movies_tracking_tmdb_movie(
        &self,
        actor: &User,
        tmdb_id: &str,
    ) -> AppResult<Vec<SameFilmPairing>> {
        let tmdb_id = tmdb_id.trim();
        if tmdb_id.is_empty() {
            return Ok(Vec::new());
        }
        let matches = self
            .services
            .catalog
            .shows
            .list_series_movie_links_by_movie_tmdb_ids(&[tmdb_id.to_string()])
            .await?;
        let series_ids = matches
            .iter()
            .map(|found| found.series_title_id.clone())
            .collect::<Vec<_>>();
        let visible = self
            .filter_title_ids_for_permission(
                actor,
                &series_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        Ok(matches
            .into_iter()
            .filter(|found| visible.contains(&found.series_title_id))
            .map(|found| SameFilmPairing {
                tmdb_id: found.tmdb_id,
                series_movie_link_id: found.series_movie_link_id,
                series_title_id: found.series_title_id,
                movie_title_id: None,
            })
            .collect())
    }

    pub async fn get_movie_entity(
        &self,
        actor: &User,
        title_id: &str,
        movie_entity_id: &str,
    ) -> AppResult<Option<scryer_domain::MovieEntity>> {
        Ok(self
            .list_series_movie_links(actor, title_id)
            .await?
            .into_iter()
            .find(|link| link.movie.id == movie_entity_id)
            .map(|link| link.movie))
    }

    pub async fn movie_entity_credits(
        &self,
        actor: &User,
        title_id: &str,
        movie_entity_id: &str,
    ) -> AppResult<Vec<crate::TitleCredit>> {
        self.get_movie_entity(actor, title_id, movie_entity_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::MovieEntityNotFound, format!("movie entity {movie_entity_id}")))?;
        self.services
            .catalog
            .shows
            .list_movie_entity_credits(movie_entity_id)
            .await
    }

    /// Batch variant of [`Self::list_series_movie_links`], keyed by
    /// `series_title_id`. Titles the actor cannot `View` are silently dropped.
    pub async fn list_series_movie_links_for_titles(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<scryer_domain::SeriesMovieLink>>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        let mut grouped: HashMap<String, Vec<scryer_domain::SeriesMovieLink>> = HashMap::new();
        for link in self
            .services
            .catalog
            .shows
            .list_series_movie_links_for_titles(&title_ids)
            .await?
        {
            grouped
                .entry(link.series_title_id.clone())
                .or_default()
                .push(link);
        }
        Ok(grouped)
    }
}
impl AppUseCase {
    /// Batch-load collections by id, dropping any whose owning title the actor
    /// cannot `View`. Missing/forbidden ids are simply absent from the result.
    pub async fn get_collections_by_ids(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<Vec<Collection>> {
        let collections = self
            .services
            .catalog
            .shows
            .get_collections_by_ids(ids)
            .await?;
        let title_ids = collections
            .iter()
            .map(|collection| collection.title_id.clone())
            .collect::<Vec<_>>();
        let visible_titles = self
            .get_titles_by_ids(actor, &title_ids)
            .await?
            .into_iter()
            .map(|title| title.id)
            .collect::<HashSet<_>>();
        Ok(collections
            .into_iter()
            .filter(|collection| visible_titles.contains(&collection.title_id))
            .collect())
    }

    /// Batch-load episodes for many collections, keyed by `collection_id`.
    /// Collections whose title the actor cannot `View` are silently dropped.
    pub async fn list_episodes_for_collections(
        &self,
        actor: &User,
        collection_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<Episode>>> {
        let visible_collection_ids = self
            .get_collections_by_ids(actor, collection_ids)
            .await?
            .into_iter()
            .map(|collection| collection.id)
            .collect::<Vec<_>>();
        if visible_collection_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut grouped: HashMap<String, Vec<Episode>> = HashMap::new();
        for episode in self
            .services
            .catalog
            .shows
            .list_episodes_for_collections(&visible_collection_ids)
            .await?
        {
            if let Some(collection_id) = episode.collection_id.clone() {
                grouped.entry(collection_id).or_default().push(episode);
            }
        }
        Ok(grouped)
    }
}
impl AppUseCase {
    pub async fn get_collection(
        &self,
        actor: &User,
        collection_id: &str,
    ) -> AppResult<Option<Collection>> {
        let collection = self
            .services
            .catalog
            .shows
            .get_collection_by_id(collection_id)
            .await?;
        if let Some(collection) = collection.as_ref() {
            self.require_title_permission(
                actor,
                &collection.title_id,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        }
        Ok(collection)
    }
}
impl AppUseCase {
    #[expect(
        clippy::too_many_arguments,
        reason = "collection creation mirrors the editable collection fields at the application boundary"
    )]
    pub async fn create_collection(
        &self,
        actor: &User,
        title_id: String,
        collection_type: String,
        collection_index: String,
        label: Option<String>,
        ordered_path: Option<String>,
        first_episode_number: Option<String>,
        last_episode_number: Option<String>,
    ) -> AppResult<Collection> {
        self.require_title_permission(
            actor,
            &title_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::COLLECTION_CREATE_ENTRY,
                &title_id,
            )
            .await?;
        if collection_type.trim().is_empty() {
            return Err(AppError::validation_refused(crate::CatalogReason::CollectionTypeRequired, "collection type is required"));
        }
        let parsed_type = CollectionType::parse(collection_type.trim().to_lowercase().as_str())
            .ok_or_else(|| {
                AppError::validation_refused(crate::CatalogReason::CollectionTypeUnknown, format!("unknown collection type: {}", collection_type))
            })?;
        if collection_index.trim().is_empty() {
            return Err(AppError::validation_refused(crate::CatalogReason::CollectionIndexRequired, "collection index is required"));
        }
        let collection = Collection {
            id: Id::new().0,
            title_id,
            collection_type: parsed_type,
            collection_index: collection_index.trim().to_string(),
            label: normalize_show_text_opt(label),
            ordered_path: normalize_show_text_opt(ordered_path),
            narrative_order: None,
            first_episode_number: normalize_show_text_opt(first_episode_number),
            last_episode_number: normalize_show_text_opt(last_episode_number),
            monitored: true,
            created_at: Utc::now(),
        };

        let collection = self
            .services
            .catalog
            .shows
            .create_collection(collection)
            .await?;
        Ok(collection)
    }
}
impl AppUseCase {
    #[expect(
        clippy::too_many_arguments,
        reason = "episode creation mirrors the full editable episode form at the application boundary"
    )]
    pub async fn create_episode(
        &self,
        actor: &User,
        title_id: String,
        collection_id: Option<String>,
        episode_type: String,
        episode_number: Option<String>,
        season_number: Option<String>,
        episode_label: Option<String>,
        title: Option<String>,
        air_date: Option<String>,
        duration_seconds: Option<i64>,
        has_multi_audio: bool,
        has_subtitle: bool,
    ) -> AppResult<Episode> {
        self.require_title_permission(
            actor,
            &title_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::EPISODE_CREATE_ENTRY,
                &title_id,
            )
            .await?;
        if episode_type.trim().is_empty() {
            return Err(AppError::validation_refused(crate::CatalogReason::EpisodeTypeRequired, "episode type is required"));
        }

        let parsed_episode_type =
            scryer_domain::EpisodeType::parse(episode_type.trim().to_lowercase().as_str())
                .ok_or_else(|| {
                    AppError::validation_refused(crate::CatalogReason::EpisodeTypeUnknown, format!("unknown episode type: {}", episode_type))
                })?;
        let episode = Episode {
            layout: None,
            id: Id::new().0,
            title_id,
            collection_id,
            episode_type: parsed_episode_type,
            episode_number: normalize_show_text_opt(episode_number),
            season_number: normalize_show_text_opt(season_number),
            episode_label: normalize_show_text_opt(episode_label),
            title: normalize_show_text_opt(title),
            air_date: normalize_show_text_opt(air_date),
            duration_seconds,
            has_multi_audio,
            has_subtitle,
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
        };

        let episode = self.services.catalog.shows.create_episode(episode).await?;
        Ok(episode)
    }
}
impl AppUseCase {
    pub async fn list_episodes(
        &self,
        actor: &User,
        collection_id: &str,
    ) -> AppResult<Vec<Episode>> {
        self.require_collection_permission(
            actor,
            collection_id,
            scryer_domain::LibraryPermission::View,
        )
        .await?;
        self.services
            .catalog
            .shows
            .list_episodes_for_collection(collection_id)
            .await
    }
}
impl AppUseCase {
    pub async fn get_episode(&self, actor: &User, episode_id: &str) -> AppResult<Option<Episode>> {
        let episode = self
            .services
            .catalog
            .shows
            .get_episode_by_id(episode_id)
            .await?;
        if let Some(episode) = episode.as_ref() {
            self.require_title_permission(
                actor,
                &episode.title_id,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        }
        Ok(episode)
    }

    /// Batch variant of [`Self::get_episode`]. Loads episodes by id in one query
    /// and silently drops those whose title the actor cannot `View`.
    pub async fn get_episodes_by_ids(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<Vec<Episode>> {
        let episodes = self.services.catalog.shows.get_episodes_by_ids(ids).await?;
        let title_ids = episodes
            .iter()
            .map(|episode| episode.title_id.clone())
            .collect::<Vec<_>>();
        let visible_titles = self
            .get_titles_by_ids(actor, &title_ids)
            .await?
            .into_iter()
            .map(|title| title.id)
            .collect::<HashSet<_>>();
        Ok(episodes
            .into_iter()
            .filter(|episode| visible_titles.contains(&episode.title_id))
            .collect())
    }
}
impl AppUseCase {
    pub async fn list_calendar_episodes(
        &self,
        actor: &User,
        start_date: &str,
        end_date: &str,
        library_ids: Option<Vec<String>>,
        mut filter: crate::CalendarFilter,
    ) -> AppResult<Vec<CalendarEpisode>> {
        let authorized = self
            .authorized_library_ids(actor, None, scryer_domain::LibraryPermission::View)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let requested_library_ids = library_ids
            .unwrap_or_default()
            .into_iter()
            .map(|library_id| library_id.trim().to_string())
            .filter(|library_id| !library_id.is_empty())
            .collect::<HashSet<_>>();
        let visible_library_ids = if requested_library_ids.is_empty() {
            authorized
        } else {
            authorized
                .intersection(&requested_library_ids)
                .cloned()
                .collect::<HashSet<_>>()
        };
        if visible_library_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut episode_library_ids = visible_library_ids.iter().cloned().collect::<Vec<_>>();
        episode_library_ids.sort_unstable();
        self.prepare_title_catalog_filter(&mut filter.title, &episode_library_ids)
            .await?;
        let episodes = self
            .services
            .catalog
            .shows
            .list_episodes_in_date_range(start_date, end_date, &episode_library_ids, &filter)
            .await?;
        let mut events = episodes
            .into_iter()
            .filter(|episode| {
                crate::facet_definition_by_id(&episode.title_facet)
                    .is_none_or(|definition| definition.has_episodes)
                    && visible_library_ids.contains(&episode.library_id)
                    && calendar_episode_is_visible(
                        episode.season_number.as_deref(),
                        episode.monitored,
                    )
            })
            .collect::<Vec<_>>();

        let libraries = self
            .services
            .catalog
            .libraries
            .list(Some(MediaFacet::Movie))
            .await?
            .into_iter()
            .filter(|library| visible_library_ids.contains(&library.id))
            .map(|library| (library.id.clone(), library))
            .collect::<HashMap<_, _>>();
        if !libraries.is_empty() && filter.keeps_movie_entries() {
            let policies = self.movie_availability_policies().await?;
            let mut movie_library_ids = libraries.keys().cloned().collect::<Vec<_>>();
            movie_library_ids.sort_unstable();
            let now = Utc::now();
            let mut offset = 0;
            // Availability depends on market, threshold, and delay. Filter by
            // the policy's effective date, never by the legacy theatrical column.
            // The store only narrows the candidates to movies holding a date
            // that can land inside the range; the decision below is the rule.
            // Page the input so a calendar read does not hydrate the entire catalog.
            // The title conditions narrow movies the same way they narrow
            // episodes, on top of the release-date pre-filter.
            let filter = crate::TitleCatalogFilter {
                release_date_window: calendar_movie_release_date_window(
                    start_date,
                    end_date,
                    movie_library_ids
                        .iter()
                        .map(|library_id| policies.for_library(library_id).delay_days),
                ),
                ..filter.title
            };
            loop {
                let page = self
                    .services
                    .catalog
                    .titles
                    .list_for_libraries_catalog(
                        Some(MediaFacet::Movie),
                        &movie_library_ids,
                        None,
                        filter.clone(),
                        crate::TitleCatalogSort::default(),
                        256,
                        offset,
                        crate::TitleListProjection {
                            include_external_ids: false,
                            include_canonical_tags: false,
                            ..Default::default()
                        },
                        crate::TitleCatalogAggregates::default(),
                    )
                    .await?;
                let page_len = page.items.len();
                for title in page.items {
                    let decision =
                        crate::acquisition::targets::movie_availability_decision_for_title(
                            &title, &policies, &now,
                        );
                    let Some(date) = decision.effective_date else {
                        continue;
                    };
                    if date.as_str() < start_date || date.as_str() > end_date {
                        continue;
                    }
                    let Some(library) = libraries.get(&title.library_id) else {
                        continue;
                    };
                    events.push(CalendarEpisode {
                        id: format!("movie:{}", title.id),
                        title_id: title.id,
                        library_id: title.library_id,
                        library_name: Some(library.name.clone()),
                        library_slug: Some(library.slug.clone()),
                        title_name: title.name,
                        title_slug: title.slug,
                        title_facet: "movie".into(),
                        season_number: None,
                        episode_number: None,
                        episode_title: None,
                        overview: title.overview,
                        image_url: title.poster_url,
                        title_background_url: None,
                        air_date: Some(date),
                        air_date_estimated: decision.estimated,
                        monitored: title.monitored,
                    });
                }
                if !page.has_more || page_len == 0 {
                    break;
                }
                offset += page_len;
            }
        }
        events.sort_by(|left, right| {
            left.air_date
                .cmp(&right.air_date)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(events)
    }
}

fn calendar_episode_is_visible(season_number: Option<&str>, monitored: bool) -> bool {
    monitored || season_number.and_then(|value| value.trim().parse::<i32>().ok()) != Some(0)
}

/// The stored release dates that can put a movie on the calendar between
/// `start_date` and `end_date`, given the delays of the libraries in view.
///
/// A movie's effective date is one of its stored dates, plus nothing or the
/// theatrical-to-home estimate, plus its library's delay. Reading a stored
/// RFC 3339 timestamp can move its day by one more either way. So a movie
/// inside the range holds a date no earlier than the start less the largest
/// delay, the estimate and that day, and no later than the end less the
/// smallest delay and that day.
///
/// `None` when no bound can be drawn: the range is not two plain dates (the
/// decision compares them as text, which only orders plain dates by day), or
/// no library is in view. A side whose bound would leave four-digit years
/// stays open.
fn calendar_movie_release_date_window(
    start_date: &str,
    end_date: &str,
    delay_days: impl IntoIterator<Item = i32>,
) -> Option<crate::TitleReleaseDateWindow> {
    use chrono::{Datelike, Duration, NaiveDate};

    fn plain_date(value: &str) -> Option<NaiveDate> {
        let date = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
        (date.format("%Y-%m-%d").to_string() == value).then_some(date)
    }
    fn bound(date: NaiveDate, days: i64) -> Option<String> {
        let date = date.checked_add_signed(Duration::try_days(days)?)?;
        (0..=9999)
            .contains(&date.year())
            .then(|| date.format("%Y-%m-%d").to_string())
    }

    let start = plain_date(start_date)?;
    let end = plain_date(end_date)?;
    let (smallest_delay, largest_delay) = delay_days
        .into_iter()
        .map(i64::from)
        .fold(None, |range: Option<(i64, i64)>, delay| match range {
            None => Some((delay, delay)),
            Some((smallest, largest)) => Some((smallest.min(delay), largest.max(delay))),
        })?;
    let reading_slack = 1;
    Some(crate::TitleReleaseDateWindow {
        earliest: bound(
            start,
            -(largest_delay
                + crate::acquisition::targets::THEATRICAL_TO_HOME_ESTIMATE_DAYS
                + reading_slack),
        ),
        latest: bound(end, -smallest_delay + reading_slack),
    })
}

#[cfg(all(test, unit_test_group = "5"))]
mod calendar_episode_visibility_tests {
    use super::{calendar_episode_is_visible, calendar_movie_release_date_window};
    use crate::{
        AppUseCase, MovieAvailabilityOverrides, TitleMetadataUpdate, lib_tests::bootstrap,
    };
    use scryer_domain::{MediaFacet, MovieReleaseDates, NewTitle, Title, User};

    async fn movie(
        app: &AppUseCase,
        user: &User,
        name: &str,
        threshold: Option<&str>,
        dates: Option<MovieReleaseDates>,
        legacy_date: Option<&str>,
    ) -> Title {
        let title = app
            .add_title(
                user,
                NewTitle {
                    name: name.into(),
                    facet: MediaFacet::Movie,
                    monitored: false,
                    min_availability: threshold.map(str::to_string),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        app.services
            .catalog
            .titles
            .update_title_hydrated_metadata(
                &title.id,
                TitleMetadataUpdate {
                    movie_release_dates: dates,
                    digital_release_date: legacy_date.map(str::to_string),
                    metadata_fetched_at: Some("2026-01-01T00:00:00Z".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn calendar_movie_uses_library_policy_and_title_threshold() {
        let (app, user) = bootstrap();
        let dates = MovieReleaseDates {
            market: "GB".into(),
            fetched: true,
            theatrical_dates: vec!["2026-10-01".into()],
            digital_dates: vec!["2026-10-20".into()],
            physical_dates: vec!["2026-10-18".into()],
            ..Default::default()
        };
        let inherited = movie(
            &app,
            &user,
            "Inherited",
            None,
            Some(dates.clone()),
            Some("2026-01-01"),
        )
        .await;
        let explicit = movie(&app, &user, "Explicit", Some("released"), Some(dates), None).await;
        app.write_movie_availability_values(
            &inherited.library_id,
            &MovieAvailabilityOverrides {
                default_availability: Some("in_cinemas".into()),
                release_market: Some("GB".into()),
                delay_days: Some(3),
            },
            false,
            &user.id,
        )
        .await
        .unwrap();

        let events = app
            .list_calendar_episodes(&user, "2026-10-01", "2026-10-31", None, Default::default())
            .await
            .unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].title_id, inherited.id);
        assert_eq!(events[0].air_date.as_deref(), Some("2026-10-04"));
        assert_eq!(events[1].title_id, explicit.id);
        assert_eq!(events[1].air_date.as_deref(), Some("2026-10-21"));
        assert!(
            events
                .iter()
                .all(|event| !event.air_date_estimated && !event.monitored)
        );
        assert!(
            events
                .iter()
                .all(|event| event.season_number.is_none() && event.episode_number.is_none())
        );
        assert!(
            events
                .iter()
                .all(|event| event.library_name.is_some() && event.library_slug.is_some())
        );

        let projection = app
            .get_movie_availability_for_title(&user, &explicit.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(events[1].air_date, projection.effective_date);
        assert!(
            app.list_calendar_episodes(&user, "2026-01-01", "2026-01-31", None, Default::default())
                .await
                .unwrap()
                .is_empty()
        );
        let boundary = app
            .list_calendar_episodes(&user, "2026-10-21", "2026-10-21", None, Default::default())
            .await
            .unwrap();
        assert_eq!(boundary.len(), 1);
        assert_eq!(boundary[0].id, format!("movie:{}", explicit.id));
        assert!(
            app.list_calendar_episodes(
                &user,
                "2026-10-01",
                "2026-10-31",
                Some(vec!["inaccessible-library".into()]),
                Default::default(),
            )
            .await
            .unwrap()
            .is_empty()
        );
        let mut denied = user.clone();
        denied.id = "calendar-viewer-without-grants".into();
        denied.authorization = Default::default();
        assert!(
            app.list_calendar_episodes(&denied, "2026-10-01", "2026-10-31", None, Default::default())
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn calendar_movie_estimates_follow_the_same_fallbacks_as_acquisition() {
        let (app, user) = bootstrap();
        let worldwide = movie(
            &app,
            &user,
            "Worldwide",
            None,
            Some(MovieReleaseDates {
                market: "US".into(),
                fetched: true,
                any_market_digital_dates: vec!["2026-10-08".into()],
                ..Default::default()
            }),
            None,
        )
        .await;
        let theatrical = movie(
            &app,
            &user,
            "Theatrical estimate",
            None,
            Some(MovieReleaseDates {
                market: "US".into(),
                fetched: true,
                theatrical_dates: vec!["2026-07-10".into()],
                ..Default::default()
            }),
            None,
        )
        .await;
        let legacy = movie(
            &app,
            &user,
            "Legacy estimate",
            None,
            None,
            Some("2026-07-10"),
        )
        .await;
        let events = app
            .list_calendar_episodes(&user, "2026-10-08", "2026-10-08", None, Default::default())
            .await
            .unwrap();
        assert_eq!(events.len(), 3);
        for title in [worldwide, theatrical, legacy] {
            let event = events
                .iter()
                .find(|event| event.title_id == title.id)
                .unwrap();
            let projection = app
                .get_movie_availability_for_title(&user, &title.id)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(event.air_date, projection.effective_date);
            assert!(event.air_date_estimated);
        }
    }

    #[tokio::test]
    async fn calendar_movie_does_not_invent_dates_for_unknown_or_announced_titles() {
        let (app, user) = bootstrap();
        for (name, threshold, dates) in [
            (
                "Wrong market",
                None,
                MovieReleaseDates {
                    market: "GB".into(),
                    fetched: true,
                    digital_dates: vec!["2026-10-08".into()],
                    ..Default::default()
                },
            ),
            (
                "Not fetched",
                None,
                MovieReleaseDates {
                    market: "US".into(),
                    ..Default::default()
                },
            ),
            (
                "Unknown",
                None,
                MovieReleaseDates {
                    market: "US".into(),
                    fetched: true,
                    ..Default::default()
                },
            ),
            (
                "Announced",
                Some("announced"),
                MovieReleaseDates {
                    market: "US".into(),
                    fetched: true,
                    digital_dates: vec!["2026-10-08".into()],
                    ..Default::default()
                },
            ),
        ] {
            movie(
                &app,
                &user,
                name,
                threshold,
                Some(dates),
                Some("2026-10-01"),
            )
            .await;
        }
        assert!(
            app.list_calendar_episodes(&user, "2026-01-01", "2027-12-31", None, Default::default())
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn calendar_movie_reads_beyond_the_first_catalog_page() {
        let (app, user) = bootstrap();
        let first = movie(
            &app,
            &user,
            "Paged 000",
            None,
            Some(MovieReleaseDates {
                market: "US".into(),
                fetched: true,
                digital_dates: vec!["2026-10-08".into()],
                ..Default::default()
            }),
            None,
        )
        .await;
        for index in 1..257 {
            let mut title = first.clone();
            title.id = format!("calendar-movie-{index}");
            title.name = format!("Paged {index:03}");
            title.slug = Some(format!("paged-{index}"));
            app.services
                .catalog
                .titles
                .create_or_get_existing(title)
                .await
                .unwrap();
        }
        let events = app
            .list_calendar_episodes(&user, "2026-10-08", "2026-10-08", None, Default::default())
            .await
            .unwrap();
        assert_eq!(events.len(), 257);
        assert!(
            events
                .iter()
                .any(|event| event.title_id == "calendar-movie-256")
        );
    }

    #[tokio::test]
    async fn calendar_movie_enters_the_range_only_through_its_library_delay() {
        let (app, user) = bootstrap();
        let digital_on = |date: &str| MovieReleaseDates {
            market: "US".into(),
            fetched: true,
            digital_dates: vec![date.into()],
            ..Default::default()
        };
        let inside = movie(
            &app,
            &user,
            "Delayed inside",
            None,
            Some(digital_on("2026-09-28")),
            None,
        )
        .await;
        movie(
            &app,
            &user,
            "Delayed outside",
            None,
            Some(digital_on("2026-09-27")),
            None,
        )
        .await;
        app.write_movie_availability_values(
            &inside.library_id,
            &MovieAvailabilityOverrides {
                delay_days: Some(3),
                ..Default::default()
            },
            false,
            &user.id,
        )
        .await
        .unwrap();

        let events = app
            .list_calendar_episodes(&user, "2026-10-01", "2026-10-31", None, Default::default())
            .await
            .unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].title_id, inside.id);
        assert_eq!(events[0].air_date.as_deref(), Some("2026-10-01"));

        let window = calendar_movie_release_date_window("2026-10-01", "2026-10-31", [3]).unwrap();
        assert!(window.earliest.as_deref().unwrap() <= "2026-09-28");
        assert!(window.latest.as_deref().unwrap() >= "2026-09-28");
    }

    #[test]
    fn release_date_window_widens_by_every_delay_the_estimate_and_a_day() {
        let window =
            calendar_movie_release_date_window("2026-10-01", "2026-10-31", [3, -2, 0]).unwrap();
        // 2026-10-01 less (3 + 90 + 1) days; 2026-10-31 plus (2 + 1) days.
        assert_eq!(window.earliest.as_deref(), Some("2026-06-29"));
        assert_eq!(window.latest.as_deref(), Some("2026-11-03"));

        let undelayed = calendar_movie_release_date_window("2026-10-01", "2026-10-01", [0]).unwrap();
        assert_eq!(undelayed.earliest.as_deref(), Some("2026-07-02"));
        assert_eq!(undelayed.latest.as_deref(), Some("2026-10-02"));
    }

    #[test]
    fn release_date_window_is_absent_without_plain_dates_or_libraries() {
        assert_eq!(
            calendar_movie_release_date_window("2026-10-01", "2026-10-31", []),
            None
        );
        for (start, end) in [
            ("2026-10-1", "2026-10-31"),
            ("2026-10-01T00:00:00Z", "2026-10-31"),
            ("2026-10-01", "October"),
            ("2026-02-30", "2026-10-31"),
        ] {
            assert_eq!(
                calendar_movie_release_date_window(start, end, [0]),
                None,
                "{start}..{end}"
            );
        }
    }

    #[test]
    fn release_date_window_leaves_a_side_open_past_four_digit_years() {
        let window = calendar_movie_release_date_window("0000-01-01", "9999-12-31", [0]).unwrap();
        assert_eq!(window.earliest, None);
        assert_eq!(window.latest, None);

        let large_delay =
            calendar_movie_release_date_window("2026-10-01", "2026-10-31", [i32::MAX, i32::MIN])
                .unwrap();
        assert_eq!(large_delay.earliest, None);
        assert_eq!(large_delay.latest, None);
    }

    #[test]
    fn hides_unmonitored_season_zero_episodes() {
        assert!(!calendar_episode_is_visible(Some("0"), false));
        assert!(!calendar_episode_is_visible(Some("00"), false));
    }

    #[test]
    fn keeps_monitored_season_zero_and_regular_episodes() {
        assert!(calendar_episode_is_visible(Some("0"), true));
        assert!(calendar_episode_is_visible(Some("1"), false));
        assert!(calendar_episode_is_visible(None, false));
    }
}

/// A stored empty string and an absent value mean the same thing to an episode
/// refresh, so moving between them is not a change.
fn stored_episode_text(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.trim().is_empty())
}

fn normalize_episode_image_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let parsed = url::Url::parse(trimmed).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    if parsed.host_str().is_none_or(|host| host.trim().is_empty()) {
        return None;
    }

    Some(parsed.to_string())
}
/// Derive the episode type from the season number, season episode_type, and anime media type.
fn derive_episode_type(
    season_number: i32,
    season_episode_type: Option<&str>,
    anime_media_type: Option<&str>,
) -> scryer_domain::EpisodeType {
    use scryer_domain::EpisodeType;
    if season_number == 0 {
        return match anime_media_type {
            Some("OVA") => EpisodeType::Ova,
            Some("ONA") => EpisodeType::Ona,
            _ => EpisodeType::Special,
        };
    }
    match season_episode_type {
        Some("alternate") => EpisodeType::Alternate,
        _ => EpisodeType::Standard,
    }
}

/// One film tracked twice: as the series movie `series_movie_link_id` of the
/// show `series_title_id`, and as the movie title `movie_title_id` (absent
/// while that movie is only being considered for adding).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SameFilmPairing {
    pub tmdb_id: String,
    pub series_movie_link_id: String,
    pub series_title_id: String,
    pub movie_title_id: Option<String>,
}

/// The TMDB movie id of a title that is a film: a TMDB id of kind `movie`,
/// or one without a kind on a Movies title. TMDB numbers movies and shows
/// separately, so a series' TMDB id is never read as a film's.
pub(crate) fn movie_tmdb_id(title: &Title) -> Option<String> {
    title.external_ids.iter().find_map(|id| {
        if !id.source.trim().eq_ignore_ascii_case("tmdb") {
            return None;
        }
        let is_movie = match id.normalized_kind().as_deref() {
            Some(kind) => kind == "movie",
            None => crate::facet_definition(&title.facet).metadata_entity == crate::MetadataEntity::Movie,
        };
        let value = id.value.trim();
        (is_movie && !value.is_empty()).then(|| value.to_string())
    })
}

#[cfg(all(test, unit_test_group = "5"))]
mod season_poster_tests {
    use super::season_poster_updates;
    use std::collections::HashMap;

    #[test]
    fn only_seasons_whose_poster_differs_are_written() {
        let (one, two, three) = ("season-1".to_string(), "season-2".to_string(), "season-3".to_string());
        let (kept, changed, new) = (
            "https://image.example/kept.jpg".to_string(),
            "https://image.example/changed.jpg".to_string(),
            "https://image.example/new.jpg".to_string(),
        );
        let stored = HashMap::from([
            (one.clone(), kept.clone()),
            (two.clone(), "https://image.example/old.jpg".to_string()),
        ]);

        let updates =
            season_poster_updates(&[(&one, &kept), (&two, &changed), (&three, &new)], &stored);

        let written: Vec<(&str, &str)> = updates
            .iter()
            .map(|update| (update.collection_id.as_str(), update.poster_url.as_str()))
            .collect();
        assert_eq!(
            written,
            vec![("season-2", changed.as_str()), ("season-3", new.as_str())]
        );
    }
}
