use super::*;

#[cfg(test)]
mod fixture_reasons {
    crate::reason_codes! {
        /// A reason another crate defines, or one only these tests know.
        pub(super) enum FixtureReason {
            /// A new root names a path that is already configured.
            RootIdRequired => "MEDIA_LIBRARY_ROOT_ID_REQUIRED",
            /// The named series movie link is not stored.
            SeriesMovieLinkNotFound => "MEDIA_SERIES_MOVIE_LINK_NOT_FOUND",
        }
    }
}

pub(super) struct MockLibraryRepo {
    pub(super) libraries: Arc<Mutex<Vec<Library>>>,
    /// How many `list` reads reached the store.
    pub(super) list_reads: AtomicUsize,
    /// How many of the next `list` reads fail as an unreadable store would.
    pub(super) list_failures: AtomicUsize,
    /// How many `get_by_id` reads reached the store.
    pub(super) get_by_id_reads: AtomicUsize,
    /// While set, `get_by_id` fails as an unreadable store would.
    pub(super) get_by_id_fails: std::sync::atomic::AtomicBool,
    /// Stored libraries whose facet cannot be read.
    pub(super) unreadable: Arc<Mutex<Vec<crate::UnreadableLibrary>>>,
    /// Stored titles whose facet cannot be read: library id and root id.
    pub(super) unreadable_titles: Arc<Mutex<Vec<(String, String)>>>,
}

impl MockLibraryRepo {
    pub(super) fn with_libraries(libraries: Vec<Library>) -> Self {
        Self {
            libraries: Arc::new(Mutex::new(libraries)),
            list_reads: AtomicUsize::new(0),
            list_failures: AtomicUsize::new(0),
            get_by_id_reads: AtomicUsize::new(0),
            get_by_id_fails: std::sync::atomic::AtomicBool::new(false),
            unreadable: Arc::default(),
            unreadable_titles: Arc::default(),
        }
    }

    pub(super) fn empty() -> Self {
        Self::with_libraries(Vec::new())
    }
}

/// `app` with the same libraries, and one title of `library_id` under
/// `root_id` whose facet cannot be read.
pub(super) async fn with_unreadable_title(
    app: &AppUseCase,
    library_id: &str,
    root_id: &str,
) -> AppUseCase {
    let libraries = MockLibraryRepo::with_libraries(
        app.services
            .catalog
            .libraries
            .list(None)
            .await
            .expect("list libraries"),
    );
    libraries
        .unreadable_titles
        .lock()
        .await
        .push((library_id.to_string(), root_id.to_string()));
    app.clone()
        .with_test_overrides(|services| services.with_libraries(Arc::new(libraries)))
}

impl Default for MockLibraryRepo {
    fn default() -> Self {
        Self::with_libraries(
            [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
                .into_iter()
                .map(mock_default_library)
                .collect(),
        )
    }
}

pub(super) fn mock_default_library(facet: MediaFacet) -> Library {
    let now = Utc::now();
    let path = match facet {
        MediaFacet::Movie => "/data/movies",
        MediaFacet::Series => "/data/series",
        MediaFacet::Anime => "/data/anime",
    }
    .to_string();
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    Library {
        id: library_id.clone(),
        facet: facet.clone(),
        name: format!("Default {}", facet.as_str()),
        slug: scryer_domain::default_library_slug_for_facet(&facet).to_string(),
        is_default: true,
        roots: vec![scryer_domain::LibraryRoot {
            id: scryer_domain::root_folder_id_for_path(&path),
            library_id,
            path,
            is_default: true,
            created_at: now,
            updated_at: now,
        }],
        created_at: now,
        updated_at: now,
    }
}

pub(super) fn mock_library_roots(
    library_id: &str,
    roots: Vec<LibraryRootDraft>,
) -> Vec<scryer_domain::LibraryRoot> {
    let now = Utc::now();
    roots
        .into_iter()
        .map(|root| scryer_domain::LibraryRoot {
            id: Id::new().0,
            library_id: library_id.to_string(),
            path: root.path,
            is_default: root.is_default,
            created_at: now,
            updated_at: now,
        })
        .collect()
}

#[async_trait]
impl LibraryRepository for MockLibraryRepo {
    async fn list(&self, facet: Option<MediaFacet>) -> AppResult<Vec<Library>> {
        self.list_reads.fetch_add(1, Ordering::SeqCst);
        if self
            .list_failures
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok()
        {
            return Err(AppError::Repository("library store unavailable".into()));
        }
        Ok(self
            .libraries
            .lock()
            .await
            .iter()
            .filter(|library| facet.as_ref().is_none_or(|facet| &library.facet == facet))
            .cloned()
            .collect())
    }

    async fn list_unreadable(&self) -> AppResult<Vec<crate::UnreadableLibrary>> {
        Ok(self.unreadable.lock().await.clone())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<Library>> {
        self.get_by_id_reads.fetch_add(1, Ordering::SeqCst);
        if self.get_by_id_fails.load(Ordering::SeqCst) {
            return Err(AppError::Repository("library store unavailable".into()));
        }
        Ok(self
            .libraries
            .lock()
            .await
            .iter()
            .find(|library| library.id == id)
            .cloned())
    }

    async fn default_for_facet(&self, facet: MediaFacet) -> AppResult<Option<Library>> {
        Ok(self
            .libraries
            .lock()
            .await
            .iter()
            .find(|library| library.facet == facet && library.is_default)
            .cloned())
    }

    async fn create(
        &self,
        mut library: Library,
        roots: Vec<LibraryRootDraft>,
    ) -> AppResult<Library> {
        library.roots = mock_library_roots(&library.id, roots);
        self.libraries.lock().await.push(library.clone());
        Ok(library)
    }

    /// Replace-on-write of a library's root list, with the real store's
    /// identity semantics.
    ///
    /// Stored roots resolve by id only, as in `update_library_tx`: a draft
    /// naming a stored root's id keeps that id, any other draft is a new root
    /// with a fresh id, and a draft without a known id at a stored root's path
    /// is refused (FR-078). A mock that allocated a fresh id for every
    /// submitted root would make every `update` look like "delete every root,
    /// create new ones", exactly the identity change synthetic root ids exist
    /// to prevent.
    ///
    /// The real store's other guard, refusing to remove a root any title still
    /// references, is not reproduced here, because this double holds no titles.
    /// The application removes those titles itself before it calls `update`.
    async fn update(
        &self,
        library_id: &str,
        name: String,
        slug: String,
        roots: Vec<LibraryRootDraft>,
    ) -> AppResult<Library> {
        let mut libraries = self.libraries.lock().await;
        let library = libraries
            .iter_mut()
            .find(|library| library.id == library_id)
            .ok_or_else(|| AppError::NotFound(format!("library {library_id}")))?;
        let known_ids: HashSet<String> = library.roots.iter().map(|root| root.id.clone()).collect();
        let stored_paths: HashSet<String> = library
            .roots
            .iter()
            .map(|root| scryer_domain::normalize_library_root_path(&root.path))
            .collect();
        for root in &roots {
            let known = root.id.as_ref().is_some_and(|id| known_ids.contains(id));
            if !known
                && stored_paths.contains(&scryer_domain::normalize_library_root_path(&root.path))
            {
                return Err(AppError::validation_refused(
                    fixture_reasons::FixtureReason::RootIdRequired,
                    format!("library root '{}' is already configured", root.path),
                ));
            }
        }
        let now = Utc::now();
        let mut claimed = HashSet::new();
        library.name = name;
        library.slug = slug;
        library.roots = roots
            .into_iter()
            .map(|root| {
                let id = root
                    .id
                    .filter(|id| known_ids.contains(id) && claimed.insert(id.clone()))
                    .unwrap_or_else(|| Id::new().0);
                scryer_domain::LibraryRoot {
                    id,
                    library_id: library_id.to_string(),
                    path: root.path,
                    is_default: root.is_default,
                    created_at: now,
                    updated_at: now,
                }
            })
            .collect();
        library.updated_at = now;
        Ok(library.clone())
    }

    /// The in-place path flip a root change performs (FR-021): the row keeps
    /// its id, its library, and its default flag, and only `path` moves. The
    /// real store's behaviour, which is the whole reason this is its own port
    /// method rather than an `update` with a rewritten root list.
    async fn set_root_path(&self, root_id: &str, path: &str) -> AppResult<Library> {
        let mut libraries = self.libraries.lock().await;
        if libraries.iter().any(|library| {
            library
                .roots
                .iter()
                .any(|root| root.id != root_id && root.path == path)
        }) {
            return Err(AppError::Validation(format!(
                "library root '{path}' is already configured"
            )));
        }
        let now = Utc::now();
        for library in libraries.iter_mut() {
            if let Some(root) = library.roots.iter_mut().find(|root| root.id == root_id) {
                root.path = path.to_string();
                root.updated_at = now;
                library.updated_at = now;
                return Ok(library.clone());
            }
        }
        Err(AppError::NotFound(format!("library root {root_id}")))
    }

    async fn delete_library(&self, library_id: &str) -> AppResult<bool> {
        let mut libraries = self.libraries.lock().await;
        let before = libraries.len();
        libraries.retain(|library| library.id != library_id || library.is_default);
        Ok(libraries.len() != before)
    }

    async fn title_library_id(&self, _title_id: &str) -> AppResult<Option<String>> {
        Ok(Some(scryer_domain::default_library_id_for_facet(
            &MediaFacet::Movie,
        )))
    }

    async fn root_title_counts(&self) -> AppResult<std::collections::HashMap<String, i64>> {
        Ok(std::collections::HashMap::new())
    }

    async fn unreadable_title_counts_by_root(
        &self,
        library_id: &str,
    ) -> AppResult<std::collections::HashMap<String, i64>> {
        let mut counts = std::collections::HashMap::new();
        for (title_library_id, root_id) in self.unreadable_titles.lock().await.iter() {
            if title_library_id == library_id {
                *counts.entry(root_id.clone()).or_insert(0) += 1;
            }
        }
        Ok(counts)
    }
}

#[derive(Default)]
pub(super) struct MockShowRepo {
    /// Every episode update a caller sent, in order.
    pub(super) episode_updates: Mutex<Vec<EpisodeUpdate>>,
    pub(super) fail_monitoring: Mutex<bool>,
    pub(super) fail_episode_monitoring_for: Mutex<HashSet<String>>,
    /// Titles whose series-movie links cannot be read.
    pub(super) fail_series_movie_links_for: Mutex<HashSet<String>>,
    pub(super) series_movie_read_gate:
        Mutex<Option<(Arc<tokio::sync::Barrier>, Arc<tokio::sync::Barrier>)>>,
    /// Stands in for a transient store failure on the anime numbering bridge.
    pub(super) fail_anime_bridge: Mutex<bool>,
    /// Stands in for a transient store failure on a title's collections read.
    pub(super) fail_title_collections: Mutex<bool>,
    pub(super) anime_numbering_bridges: Mutex<HashMap<String, scryer_domain::AnimeNumberingBridge>>,
    /// The order a title's rows are numbered by, when not the official one.
    pub(super) followed_episode_orders:
        Mutex<HashMap<String, scryer_domain::NumberingBridgeSource>>,
    pub(super) collections: Arc<Mutex<Vec<Collection>>>,
    pub(super) episodes: Arc<Mutex<Vec<Episode>>>,
    pub(super) series_movie_links: Arc<Mutex<Vec<scryer_domain::SeriesMovieLink>>>,
    /// Same-film pairs, kept like the store keeps them on the series movie.
    pub(super) film_file_links: Arc<Mutex<Vec<crate::FilmFileLink>>>,
    pub(super) collection_external_ids: Arc<Mutex<Vec<ScopedExternalId>>>,
    pub(super) episode_external_ids: Arc<Mutex<Vec<ScopedExternalId>>>,
    /// The title store this show store shares a database with, when the
    /// fixture wires one. The real store refreshes a title's search names in
    /// the same transaction that writes its numbering bridge, so a fake that
    /// keeps the bridge to itself would hide every cour name from matching.
    pub(super) titles: Option<Arc<super::support_catalog::MockTitleRepo>>,
    /// Store reads a caller made, so a test can hold a caller to a read budget.
    pub(super) title_episode_reads: std::sync::atomic::AtomicUsize,
    pub(super) title_collection_reads: std::sync::atomic::AtomicUsize,
    pub(super) collection_episode_reads: std::sync::atomic::AtomicUsize,
    pub(super) titles_episode_reads: std::sync::atomic::AtomicUsize,
    pub(super) episode_external_id_reads: std::sync::atomic::AtomicUsize,
    pub(super) title_episode_external_id_reads: std::sync::atomic::AtomicUsize,
    pub(super) absolute_scale_reads: std::sync::atomic::AtomicUsize,
    pub(super) anime_bridge_reads: std::sync::atomic::AtomicUsize,
    /// Frozen library layout seasons, by (title id, numbering).
    pub(super) layout_assignments:
        Mutex<HashMap<(String, String), Vec<scryer_domain::LayoutSeasonAssignment>>>,
    /// How many library layout writes reached the store.
    pub(super) layout_writes: std::sync::atomic::AtomicUsize,
}

#[async_trait]
impl ShowRepository for MockShowRepo {
    async fn list_film_file_links_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<crate::FilmFileLink>> {
        let mut links = self
            .film_file_links
            .lock()
            .await
            .iter()
            .filter(|link| {
                title_ids.contains(&link.series_title_id)
                    || title_ids.contains(&link.movie_title_id)
            })
            .cloned()
            .collect::<Vec<_>>();
        links.sort_by(|a, b| a.series_movie_link_id.cmp(&b.series_movie_link_id));
        Ok(links)
    }

    async fn set_film_file_link(&self, link: &crate::FilmFileLink) -> AppResult<()> {
        if !self
            .series_movie_links
            .lock()
            .await
            .iter()
            .any(|existing| existing.id == link.series_movie_link_id)
        {
            return Err(crate::AppError::not_found_reason(
                fixture_reasons::FixtureReason::SeriesMovieLinkNotFound,
                format!("series movie link {}", link.series_movie_link_id),
            ));
        }
        let mut links = self.film_file_links.lock().await;
        if links.iter().any(|existing| {
            existing.movie_title_id == link.movie_title_id
                && existing.series_movie_link_id != link.series_movie_link_id
        }) {
            return Err(crate::AppError::Repository(
                "UNIQUE constraint failed: series_movie_links.linked_movie_title_id".into(),
            ));
        }
        links.retain(|existing| existing.series_movie_link_id != link.series_movie_link_id);
        links.push(link.clone());
        Ok(())
    }

    async fn clear_film_file_links(
        &self,
        series_movie_link_ids: &[String],
        movie_title_ids: &[String],
    ) -> AppResult<()> {
        self.film_file_links.lock().await.retain(|link| {
            !series_movie_link_ids.contains(&link.series_movie_link_id)
                && !movie_title_ids.contains(&link.movie_title_id)
        });
        Ok(())
    }

    async fn get_anime_numbering_bridge(
        &self,
        title_id: &str,
    ) -> AppResult<Option<scryer_domain::AnimeNumberingBridge>> {
        self.anime_bridge_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if *self.fail_anime_bridge.lock().await {
            return Err(crate::AppError::Repository(
                "anime numbering bridge is unavailable".into(),
            ));
        }
        Ok(self
            .anime_numbering_bridges
            .lock()
            .await
            .get(title_id)
            .cloned())
    }

    async fn get_followed_episode_order(
        &self,
        title_id: &str,
    ) -> AppResult<Option<scryer_domain::NumberingBridgeSource>> {
        Ok(self
            .followed_episode_orders
            .lock()
            .await
            .get(title_id)
            .copied())
    }

    async fn set_followed_episode_order(
        &self,
        title_id: &str,
        order: scryer_domain::NumberingBridgeSource,
    ) -> AppResult<()> {
        self.anime_numbering_bridges.lock().await.remove(title_id);
        self.followed_episode_orders
            .lock()
            .await
            .insert(title_id.to_string(), order);
        Ok(())
    }

    /// This store holds no file links, so it keeps every retired row; the
    /// SQL store's tests cover which ones go.
    async fn apply_episode_order_switch(
        &self,
        title_id: &str,
        switch: &crate::EpisodeOrderSwitch,
    ) -> AppResult<()> {
        for episode in self.episodes.lock().await.iter_mut() {
            if switch.retired_episode_ids.contains(&episode.id)
                || switch.displaced_episode_ids.contains(&episode.id)
            {
                episode.season_number = None;
                episode.episode_number = None;
                episode.absolute_number = None;
                episode.contiguous_absolute_number = None;
            } else if let Some(row) = switch
                .renumbered
                .iter()
                .find(|row| row.episode_id == episode.id)
            {
                episode.season_number = Some(row.season_number.clone());
                episode.episode_number = Some(row.episode_number.clone());
                episode.collection_id = row.collection_id.clone();
                episode.episode_type = row.episode_type.unwrap_or(episode.episode_type);
            }
        }
        self.anime_numbering_bridges.lock().await.remove(title_id);
        let mut followed = self.followed_episode_orders.lock().await;
        match switch.follows {
            Some(order) => followed.insert(title_id.to_string(), order),
            None => followed.remove(title_id),
        };
        Ok(())
    }

    async fn replace_anime_numbering_bridge(
        &self,
        title_id: &str,
        bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    ) -> AppResult<()> {
        self.followed_episode_orders.lock().await.remove(title_id);
        let mut bridges = self.anime_numbering_bridges.lock().await;
        if let Some(bridge) = bridge {
            bridges.insert(title_id.to_string(), bridge.clone());
        } else {
            bridges.remove(title_id);
        }
        drop(bridges);
        // Mirror `refresh_title_search_projection_tx`: the bridge's cour names
        // become names the index holds for the title — and only the index.
        // The real store never writes them onto the title row, so neither
        // does this: a matcher that proves against the row alone must fail
        // here exactly as it fails in production.
        if let Some(titles) = &self.titles {
            let aliases = bridge
                .map(scryer_domain::AnimeNumberingBridge::cour_title_aliases)
                .unwrap_or_default();
            let mut index_only_names = titles.index_only_names.lock().await;
            if aliases.is_empty() {
                index_only_names.remove(title_id);
            } else {
                index_only_names.insert(title_id.to_string(), aliases);
            }
        }
        Ok(())
    }

    async fn list_series_movie_links_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_domain::SeriesMovieLink>> {
        if self
            .fail_series_movie_links_for
            .lock()
            .await
            .contains(title_id)
        {
            return Err(AppError::Repository(
                "series-movie links unavailable".into(),
            ));
        }
        let gate = self.series_movie_read_gate.lock().await.take();
        if let Some((entered, release)) = gate {
            tokio::time::timeout(std::time::Duration::from_secs(30), async {
                entered.wait().await;
                release.wait().await;
            })
            .await
            .expect("series-movie read gate must be released");
        }
        let links = self.series_movie_links.lock().await;
        Ok(links
            .iter()
            .filter(|item| item.series_title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_series_movie_links_by_movie_tmdb_ids(
        &self,
        tmdb_ids: &[String],
    ) -> AppResult<Vec<crate::SeriesMovieTmdbMatch>> {
        let links = self.series_movie_links.lock().await;
        Ok(links
            .iter()
            .filter_map(|link| {
                let tmdb_id = link.movie.tmdb_id.as_deref()?.trim();
                tmdb_ids
                    .iter()
                    .any(|wanted| !tmdb_id.is_empty() && wanted.trim() == tmdb_id)
                    .then(|| crate::SeriesMovieTmdbMatch {
                        series_movie_link_id: link.id.clone(),
                        series_title_id: link.series_title_id.clone(),
                        tmdb_id: tmdb_id.to_string(),
                    })
            })
            .collect())
    }

    async fn list_series_movie_external_id_lookup_matches(
        &self,
        library_ids: &[String],
        lookups: &[TitleExternalIdLookup],
    ) -> AppResult<Vec<SeriesMovieExternalIdLookupMatch>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }

        let links = self.series_movie_links.lock().await;
        Ok(lookups
            .iter()
            .filter(|lookup| {
                let external_id = lookup.external_id.trim();
                !external_id.is_empty()
                    && links.iter().any(|link| {
                        let value = match lookup.source.trim().to_ascii_lowercase().as_str() {
                            "imdb" => link.movie.imdb_id.as_deref(),
                            "tvdb" | "tvdb_movie" => link.movie.tvdb_id.as_deref(),
                            "tmdb" | "tmdb_movie" => link.movie.tmdb_id.as_deref(),
                            "mal" | "myanimelist" => link.movie.mal_id.as_deref(),
                            "anidb" => link.movie.anidb_id.as_deref(),
                            _ => None,
                        };
                        value == Some(external_id)
                    })
            })
            .map(|lookup| SeriesMovieExternalIdLookupMatch {
                lookup_index: lookup.lookup_index,
            })
            .collect())
    }

    async fn get_series_movie_link_by_id(
        &self,
        link_id: &str,
    ) -> AppResult<Option<scryer_domain::SeriesMovieLink>> {
        let links = self.series_movie_links.lock().await;
        Ok(links.iter().find(|item| item.id == link_id).cloned())
    }

    async fn find_series_movie_link_by_legacy_collection_id(
        &self,
        collection_id: &str,
    ) -> AppResult<Option<scryer_domain::SeriesMovieLink>> {
        let links = self.series_movie_links.lock().await;
        Ok(links
            .iter()
            .find(|item| item.legacy_collection_id.as_deref() == Some(collection_id))
            .cloned())
    }

    async fn upsert_series_movie_link(
        &self,
        link: scryer_domain::SeriesMovieLink,
    ) -> AppResult<scryer_domain::SeriesMovieLink> {
        let mut links = self.series_movie_links.lock().await;
        if let Some(existing) = links.iter_mut().find(|item| item.id == link.id) {
            *existing = link.clone();
        } else {
            links.push(link.clone());
        }
        Ok(link)
    }

    async fn delete_stale_series_movie_links(
        &self,
        title_id: &str,
        retained_link_ids: &[String],
    ) -> AppResult<()> {
        let retained = retained_link_ids.iter().cloned().collect::<HashSet<_>>();
        self.series_movie_links
            .lock()
            .await
            .retain(|item| item.series_title_id != title_id || retained.contains(&item.id));
        Ok(())
    }

    async fn update_series_movie_link_user_tags(
        &self,
        link_id: &str,
        add: &[String],
        remove: &[String],
    ) -> AppResult<scryer_domain::SeriesMovieLink> {
        let mut links = self.series_movie_links.lock().await;
        let link = links
            .iter_mut()
            .find(|item| item.id == link_id)
            .ok_or_else(|| AppError::NotFound(format!("series movie link {link_id}")))?;
        // Same order as the store: removals first, reserved entries untouched,
        // and the bag assembled before it is assigned because the mock has no
        // transaction to roll a refused write back.
        let mut next_tags = link
            .tags
            .iter()
            .filter(|tag| {
                crate::is_reserved_title_tag(tag) || !remove.iter().any(|removed| removed == *tag)
            })
            .cloned()
            .collect::<Vec<_>>();
        for label in add {
            if !next_tags.iter().any(|tag| tag == label) {
                next_tags.push(label.clone());
            }
        }
        let user_tag_count = next_tags
            .iter()
            .filter(|tag| !crate::is_reserved_title_tag(tag))
            .count();
        if !crate::title_tag_count_allowed(user_tag_count, link.tags.len()) {
            return Err(AppError::Validation(format!(
                "a title can carry at most {} tags; this change would leave it with {user_tag_count}",
                crate::MAX_USER_TAGS_PER_TITLE
            )));
        }
        link.tags = next_tags;
        Ok(link.clone())
    }

    async fn list_collections_for_title(&self, title_id: &str) -> AppResult<Vec<Collection>> {
        self.title_collection_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if *self.fail_title_collections.lock().await {
            return Err(crate::AppError::Repository(
                "title collections are unavailable".into(),
            ));
        }
        let collections = self.collections.lock().await;
        Ok(collections
            .iter()
            .filter(|item| item.title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_collection_external_ids(
        &self,
        collection_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>> {
        let ids = self.collection_external_ids.lock().await;
        Ok(ids
            .iter()
            .filter(|item| item.scope_id == collection_id)
            .cloned()
            .collect())
    }

    async fn list_collections_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<Collection>>> {
        let collections = self.collections.lock().await;
        let wanted = title_ids.iter().cloned().collect::<HashSet<_>>();
        let mut grouped = HashMap::<String, Vec<Collection>>::new();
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
            .find(|item| item.id == collection_id)
            .cloned())
    }

    async fn get_collection_by_ordered_path(
        &self,
        ordered_path: &str,
    ) -> AppResult<Option<Collection>> {
        let collections = self.collections.lock().await;
        Ok(collections
            .iter()
            .find(|item| item.ordered_path.as_deref() == Some(ordered_path))
            .cloned())
    }

    async fn create_collection(&self, collection: Collection) -> AppResult<Collection> {
        self.collections.lock().await.push(collection.clone());
        Ok(collection)
    }

    async fn update_collection(
        &self,
        collection_id: &str,
        update: CollectionUpdate,
    ) -> AppResult<Collection> {
        let mut collections = self.collections.lock().await;
        let item = collections
            .iter_mut()
            .find(|entry| entry.id == collection_id)
            .ok_or_else(|| AppError::NotFound(format!("collection {}", collection_id)))?;

        if let Some(value) = update.collection_type {
            item.collection_type = value;
        }
        if let Some(value) = update.collection_index {
            item.collection_index = value;
        }
        if let Some(value) = update.label {
            item.label = Some(value);
        }
        if let Some(value) = update.ordered_path {
            item.ordered_path = Some(value);
        }
        if let Some(value) = update.first_episode_number {
            item.first_episode_number = Some(value);
        }
        if let Some(value) = update.last_episode_number {
            item.last_episode_number = Some(value);
        }
        if let Some(value) = update.monitored {
            item.monitored = value;
        }

        Ok(item.clone())
    }

    async fn set_collection_episodes_monitored(
        &self,
        collection_id: &str,
        monitored: bool,
        skips: scryer_domain::EpisodeSkipPolicy,
    ) -> AppResult<()> {
        if *self.fail_monitoring.lock().await {
            return Err(AppError::Repository("fixture monitoring failure".into()));
        }
        let mut episodes = self.episodes.lock().await;
        for episode in episodes.iter_mut() {
            if episode.collection_id.as_deref() == Some(collection_id) && !skips.skips(episode) {
                episode.monitored = monitored;
            }
        }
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

    async fn delete_collection(&self, collection_id: &str) -> AppResult<()> {
        let mut collections = self.collections.lock().await;
        let index = collections
            .iter()
            .position(|item| item.id == collection_id)
            .ok_or_else(|| AppError::NotFound(format!("collection {}", collection_id)))?;
        collections.remove(index);

        let mut episodes = self.episodes.lock().await;
        for episode in episodes.iter_mut() {
            if episode.collection_id.as_deref() == Some(collection_id) {
                episode.collection_id = None;
            }
        }
        Ok(())
    }

    async fn delete_collections_for_title(&self, title_id: &str) -> AppResult<()> {
        let mut collections = self.collections.lock().await;
        collections.retain(|item| item.title_id != title_id);

        let mut episodes = self.episodes.lock().await;
        for episode in episodes.iter_mut() {
            if episode.title_id == title_id {
                episode.collection_id = None;
            }
        }
        Ok(())
    }

    async fn list_layout_season_assignments(
        &self,
        title_id: &str,
        numbering: &str,
    ) -> AppResult<Vec<scryer_domain::LayoutSeasonAssignment>> {
        Ok(self
            .layout_assignments
            .lock()
            .await
            .get(&(title_id.to_string(), numbering.to_string()))
            .cloned()
            .unwrap_or_default())
    }

    async fn apply_episode_layouts(
        &self,
        title_id: &str,
        numbering: &str,
        rekeyed: &[scryer_domain::LayoutSeasonRekey],
        new_assignments: &[scryer_domain::LayoutSeasonAssignment],
        layouts: &[crate::EpisodeLayoutWrite],
    ) -> AppResult<()> {
        if rekeyed.is_empty() && new_assignments.is_empty() && layouts.is_empty() {
            return Ok(());
        }
        self.layout_writes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut lost = HashSet::new();
        {
            let mut assignments = self.layout_assignments.lock().await;
            let frozen = assignments
                .entry((title_id.to_string(), numbering.to_string()))
                .or_default();
            for rekey in rekeyed {
                if let Some(row) = frozen
                    .iter_mut()
                    .find(|row| row.entry_key == rekey.previous_entry_key)
                {
                    *row = rekey.assignment.clone();
                }
            }
            for assignment in new_assignments {
                // Like the stores' unique keys: one row per entry and one
                // entry per season number.
                if frozen.iter().any(|existing| {
                    existing.entry_key == assignment.entry_key
                        && existing.season_number == assignment.season_number
                }) {
                    continue;
                }
                if frozen.iter().any(|existing| {
                    existing.entry_key == assignment.entry_key
                        || existing.season_number == assignment.season_number
                }) {
                    lost.insert(assignment.entry_key.clone());
                } else {
                    frozen.push(assignment.clone());
                }
            }
        }
        let mut episodes = self.episodes.lock().await;
        for write in layouts {
            if let Some(episode) = episodes
                .iter_mut()
                .find(|episode| episode.title_id == title_id && episode.id == write.episode_id)
            {
                episode.layout = if write
                    .entry_key
                    .as_ref()
                    .is_some_and(|key| lost.contains(key))
                {
                    None
                } else {
                    write.layout.clone()
                };
            }
        }
        Ok(())
    }

    async fn list_episodes_for_collection(&self, collection_id: &str) -> AppResult<Vec<Episode>> {
        self.collection_episode_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let episodes = self.episodes.lock().await;
        Ok(episodes
            .iter()
            .filter(|item| item.collection_id.as_deref() == Some(collection_id))
            .cloned()
            .collect())
    }

    async fn list_episodes_for_title(&self, title_id: &str) -> AppResult<Vec<Episode>> {
        self.title_episode_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let episodes = self.episodes.lock().await;
        Ok(episodes
            .iter()
            .filter(|item| item.title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_episodes_for_titles(&self, title_ids: &[String]) -> AppResult<Vec<Episode>> {
        self.titles_episode_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let episodes = self.episodes.lock().await;
        Ok(episodes
            .iter()
            .filter(|item| title_ids.contains(&item.title_id))
            .cloned()
            .collect())
    }

    async fn list_episode_external_ids(
        &self,
        episode_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>> {
        self.episode_external_id_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let ids = self.episode_external_ids.lock().await;
        Ok(ids
            .iter()
            .filter(|item| item.scope_id == episode_id)
            .cloned()
            .collect())
    }

    async fn list_episode_external_ids_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>> {
        self.title_episode_external_id_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let episode_ids = self
            .episodes
            .lock()
            .await
            .iter()
            .filter(|episode| episode.title_id == title_id)
            .map(|episode| episode.id.clone())
            .collect::<HashSet<_>>();
        let mut ids = self
            .episode_external_ids
            .lock()
            .await
            .iter()
            .filter(|item| episode_ids.contains(&item.scope_id))
            .cloned()
            .collect::<Vec<_>>();
        // Stable: rows of one episode keep the order the per-episode read
        // returns them in.
        ids.sort_by(|left, right| left.scope_id.cmp(&right.scope_id));
        Ok(ids)
    }

    async fn get_episode_by_id(&self, episode_id: &str) -> AppResult<Option<Episode>> {
        let episodes = self.episodes.lock().await;
        Ok(episodes.iter().find(|item| item.id == episode_id).cloned())
    }

    async fn create_episode(&self, episode: Episode) -> AppResult<Episode> {
        self.episodes.lock().await.push(episode.clone());
        Ok(episode)
    }

    async fn update_episode_image_urls(
        &self,
        updates: &[crate::ports::EpisodeImageUrlUpdate],
    ) -> AppResult<u64> {
        let mut episodes = self.episodes.lock().await;
        let mut changed = 0;
        for update in updates {
            if let Some(episode) = episodes
                .iter_mut()
                .find(|episode| episode.id == update.episode_id)
                && episode.image_url != update.image_url
            {
                episode.image_url = update.image_url.clone();
                changed += 1;
            }
        }
        Ok(changed)
    }

    async fn update_episode(&self, episode_id: &str, update: EpisodeUpdate) -> AppResult<Episode> {
        self.episode_updates.lock().await.push(update.clone());
        if update.monitored.is_some() && *self.fail_monitoring.lock().await {
            return Err(AppError::Repository("fixture monitoring failure".into()));
        }
        let mut episodes = self.episodes.lock().await;
        let item = episodes
            .iter_mut()
            .find(|entry| entry.id == episode_id)
            .ok_or_else(|| AppError::NotFound(format!("episode {}", episode_id)))?;

        if let Some(value) = update.episode_type {
            item.episode_type = value;
        }
        if let Some(value) = update.episode_number {
            item.episode_number = Some(value);
        }
        if let Some(value) = update.season_number {
            item.season_number = Some(value);
        }
        if let Some(value) = update.episode_label {
            item.episode_label = value;
        }
        if let Some(value) = update.title {
            item.title = value;
        }
        if let Some(value) = update.air_date {
            item.air_date = value;
        }
        if let Some(value) = update.duration_seconds {
            item.duration_seconds = Some(value);
        }
        if let Some(value) = update.has_multi_audio {
            item.has_multi_audio = value;
        }
        if let Some(value) = update.has_subtitle {
            item.has_subtitle = value;
        }
        if let Some(value) = update.is_filler {
            item.is_filler = value;
        }
        if let Some(value) = update.is_recap {
            item.is_recap = value;
        }
        if let Some(value) = update.monitored {
            item.monitored = value;
        }
        if let Some(value) = update.collection_id {
            item.collection_id = Some(value);
        }
        if let Some(value) = update.overview {
            item.overview = value;
        }
        if let Some(value) = update.tvdb_id {
            item.tvdb_id = value;
        }
        if let Some(value) = update.tmdb_id {
            item.tmdb_id = value;
        }
        if update.clear_image_url {
            item.image_url = None;
        } else if let Some(value) = update.image_url {
            item.image_url = Some(value);
        }
        // `Some(None)` clears the column, as the SQL store does.
        if let Some(value) = update.absolute_number {
            item.absolute_number = value;
        }
        if let Some(value) = update.contiguous_absolute_number {
            item.contiguous_absolute_number = value;
        }

        Ok(item.clone())
    }

    async fn set_episodes_monitored(
        &self,
        episode_ids: &[String],
        monitored: bool,
    ) -> AppResult<()> {
        let failures = self.fail_episode_monitoring_for.lock().await;
        if episode_ids.iter().any(|id| failures.contains(id)) {
            return Err(AppError::Repository(
                "injected episode monitoring write failure".into(),
            ));
        }
        drop(failures);
        let wanted = episode_ids.iter().cloned().collect::<HashSet<_>>();
        let mut episodes = self.episodes.lock().await;
        for episode in episodes.iter_mut() {
            if wanted.contains(&episode.id) {
                episode.monitored = monitored;
            }
        }
        Ok(())
    }

    async fn delete_episode(&self, episode_id: &str) -> AppResult<()> {
        let mut episodes = self.episodes.lock().await;
        let index = episodes
            .iter()
            .position(|item| item.id == episode_id)
            .ok_or_else(|| AppError::NotFound(format!("episode {}", episode_id)))?;
        episodes.remove(index);
        Ok(())
    }

    async fn delete_episodes_for_title(&self, title_id: &str) -> AppResult<()> {
        let mut episodes = self.episodes.lock().await;
        episodes.retain(|item| item.title_id != title_id);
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
            .find(|ep| {
                ep.title_id == title_id
                    && ep.season_number.as_deref() == Some(season_number)
                    && ep.episode_number.as_deref() == Some(episode_number)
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
        self.absolute_scale_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let episodes = self.episodes.lock().await;
        Ok(scryer_domain::AbsoluteScale::for_catalog(
            episodes
                .iter()
                .filter(|episode| episode.title_id == title_id),
        ))
    }

    async fn list_primary_collection_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PrimaryCollectionSummary>> {
        let collections = self.collections.lock().await;
        let mut out = Vec::new();
        for tid in title_ids {
            if let Some(c) = collections
                .iter()
                .filter(|c| c.title_id == *tid)
                .filter(|c| match c.collection_type {
                    CollectionType::Movie => true,
                    CollectionType::Season | CollectionType::Arc | CollectionType::Specials => {
                        c.collection_index.trim() == "0"
                    }
                    CollectionType::Unknown => false,
                })
                .min_by(|left, right| {
                    let left_key = (
                        left.collection_type != CollectionType::Movie,
                        left.ordered_path
                            .as_deref()
                            .is_none_or(|path| path.trim().is_empty()),
                        left.collection_index.parse::<u32>().unwrap_or(u32::MAX),
                        left.collection_index.clone(),
                    );
                    let right_key = (
                        right.collection_type != CollectionType::Movie,
                        right
                            .ordered_path
                            .as_deref()
                            .is_none_or(|path| path.trim().is_empty()),
                        right.collection_index.parse::<u32>().unwrap_or(u32::MAX),
                        right.collection_index.clone(),
                    );
                    left_key.cmp(&right_key)
                })
            {
                out.push(PrimaryCollectionSummary {
                    title_id: tid.clone(),
                    label: c.label.clone(),
                    ordered_path: c.ordered_path.clone(),
                });
            }
        }
        Ok(out)
    }

    async fn list_episodes_in_date_range(
        &self,
        _start_date: &str,
        _end_date: &str,
        _library_ids: &[String],
        _filter: &crate::CalendarFilter,
    ) -> AppResult<Vec<CalendarEpisode>> {
        Ok(vec![])
    }

    async fn replace_anibridge_scoped_external_ids_for_title(
        &self,
        _title_id: &str,
        collection_ids: Vec<ScopedExternalId>,
        episode_ids: Vec<ScopedExternalId>,
    ) -> AppResult<()> {
        *self.collection_external_ids.lock().await = collection_ids;
        *self.episode_external_ids.lock().await = episode_ids;
        Ok(())
    }
}

/// `drafts` with each stored root of `library` carrying its id, matched by
/// path. Stored roots are identified by id only, so a test that resubmits a
/// root it configured earlier has to send that root's id back.
pub(crate) fn with_stored_root_ids(
    library: &Library,
    drafts: Vec<LibraryRootDraft>,
) -> Vec<LibraryRootDraft> {
    drafts
        .into_iter()
        .map(|mut draft| {
            if draft.id.is_none() {
                let path = scryer_domain::normalize_library_root_path(&draft.path);
                draft.id = library
                    .roots
                    .iter()
                    .find(|root| scryer_domain::normalize_library_root_path(&root.path) == path)
                    .map(|root| root.id.clone());
            }
            draft
        })
        .collect()
}

/// Replace `library_id`'s roots with `drafts`, sending each kept root's id back
/// and acknowledging every stored root the new list drops, the way a client
/// that has confirmed the removal does.
pub(crate) async fn replace_library_roots(
    app: &AppUseCase,
    actor: &User,
    library_id: &str,
    drafts: Vec<LibraryRootDraft>,
) -> AppResult<Library> {
    let library = app
        .services
        .catalog
        .libraries
        .get_by_id(library_id)
        .await?
        .expect("library to replace roots on exists");
    let drafts = with_stored_root_ids(&library, drafts);
    let removed_root_ids = library
        .roots
        .iter()
        .filter(|root| {
            !drafts
                .iter()
                .any(|draft| draft.id.as_deref() == Some(root.id.as_str()))
        })
        .map(|root| root.id.clone())
        .collect();
    app.update_library_with_outcome(
        actor,
        library_id,
        None,
        Some(drafts),
        Some(removed_root_ids),
        None,
    )
    .await
    .map(|updated| updated.library)
}
