use super::*;
use crate::settings::runtime::DefaultLibraryRoots;
use std::assert_matches;

#[cfg(windows)]
fn current_media_source_signature_scheme() -> &'static str {
    "windows_last_write_100ns_v1"
}

#[cfg(unix)]
fn current_media_source_signature_scheme() -> &'static str {
    "unix_mtime_nsec_v1"
}

#[cfg(all(not(unix), not(windows)))]
fn current_media_source_signature_scheme() -> &'static str {
    "system_time_nsec_v1"
}

#[derive(Clone, Default)]
struct NotifyingLibraryScanner {
    library_files: Arc<Mutex<Vec<LibraryFile>>>,
    directory_scan_calls: Arc<AtomicUsize>,
    directory_scan_started: Arc<Notify>,
    block_directory_scans: Arc<AtomicUsize>,
    release_directory_scans: Arc<Notify>,
}

impl NotifyingLibraryScanner {
    async fn set_library_files(&self, files: Vec<LibraryFile>) {
        *self.library_files.lock().await = files;
    }

    fn block_directory_scans(&self) {
        self.block_directory_scans.store(1, Ordering::SeqCst);
    }

    fn release_directory_scans(&self) {
        self.block_directory_scans.store(0, Ordering::SeqCst);
        self.release_directory_scans.notify_waiters();
    }

    async fn wait_for_directory_scan(&self) {
        if self.directory_scan_calls.load(Ordering::SeqCst) > 0 {
            return;
        }
        timeout(TEST_WAIT_DEADLINE, async {
            loop {
                let notified = self.directory_scan_started.notified();
                if self.directory_scan_calls.load(Ordering::SeqCst) > 0 {
                    break;
                }
                notified.await;
            }
        })
        .await
        .expect("timed out waiting for title directory scan");
    }
}

#[async_trait]
impl LibraryScanner for NotifyingLibraryScanner {
    async fn scan_library(&self, _root: &str) -> AppResult<Vec<LibraryFile>> {
        Ok(self.library_files.lock().await.clone())
    }

    async fn scan_directory(&self, _root: &str) -> AppResult<Vec<LibraryFile>> {
        self.directory_scan_calls.fetch_add(1, Ordering::SeqCst);
        self.directory_scan_started.notify_waiters();
        loop {
            let notified = self.release_directory_scans.notified();
            if self.block_directory_scans.load(Ordering::SeqCst) == 0 {
                break;
            }
            notified.await;
        }
        Ok(self.library_files.lock().await.clone())
    }

    async fn scan_library_batched(
        &self,
        _root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let files = self.library_files.lock().await.clone();
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tx.send(Ok(files))
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        Ok(rx)
    }

    async fn scan_directory_batched(
        &self,
        _root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let files = self.scan_directory(_root).await?;
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tx.send(Ok(files))
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        Ok(rx)
    }
}

// Filesystem-backed inventory for discovery integration tests. Unlike the
// fixed-list scanner, each request sees only files in the requested boundary.
struct NestedDiscoveryScanner;

impl NestedDiscoveryScanner {
    fn files(root: &str, recursive: bool) -> AppResult<Vec<LibraryFile>> {
        let mut pending = vec![std::path::PathBuf::from(root)];
        let mut files = Vec::new();
        while let Some(path) = pending.pop() {
            for entry in std::fs::read_dir(path).map_err(|e| AppError::Repository(e.to_string()))? {
                let entry = entry.map_err(|e| AppError::Repository(e.to_string()))?;
                let kind = entry
                    .file_type()
                    .map_err(|e| AppError::Repository(e.to_string()))?;
                if kind.is_dir() && recursive {
                    pending.push(entry.path());
                } else if kind.is_file() && entry.path().extension().is_some_and(|e| e == "mkv") {
                    files.push(build_test_library_file(entry.path().to_str().unwrap()));
                }
            }
        }
        Ok(files)
    }

    async fn batch(root: &str, recursive: bool) -> AppResult<LibraryFileBatchReceiver> {
        let (sender, receiver) = tokio::sync::mpsc::channel(1);
        sender.send(Self::files(root, recursive)).await.unwrap();
        Ok(receiver)
    }
}

#[async_trait]
impl LibraryScanner for NestedDiscoveryScanner {
    async fn scan_library(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        Self::files(root, true)
    }
    async fn scan_library_batched(
        &self,
        root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        Self::batch(root, true).await
    }
    async fn scan_directory_batched(
        &self,
        root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        Self::batch(root, false).await
    }
}

#[derive(Default)]
pub(crate) struct NestedDiscoveryGateway {
    queries: Mutex<Vec<MetadataSearchQuery>>,
    search_gate: Option<(Arc<tokio::sync::Semaphore>, Arc<tokio::sync::Semaphore>)>,
}

impl NestedDiscoveryGateway {
    pub(crate) fn gated(
        started: Arc<tokio::sync::Semaphore>,
        release: Arc<tokio::sync::Semaphore>,
    ) -> Self {
        Self {
            search_gate: Some((started, release)),
            ..Default::default()
        }
    }
}

pub(crate) fn bootstrap_nested_discovery_app(
    gateway: Arc<dyn MetadataGateway>,
) -> (AppUseCase, User) {
    let (app, user, _, _, _) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_repos(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(NestedDiscoveryScanner),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        gateway,
    );
    (app, user)
}

const NESTED_DISCOVERY_TITLES: [(i64, &str); 4] = [
    (701, "Alpha Horizon"),
    (702, "Beta Harbor"),
    (703, "Gamma Valley"),
    (704, "Delta Meadow"),
];

#[async_trait]
impl MetadataGateway for NestedDiscoveryGateway {
    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        language: &str,
        _include_episodes: bool,
        _include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        let ids: Vec<_> = refs.iter().filter_map(|r| r.tvdb_id).collect();
        let bulk = self.get_metadata_bulk(&[], &ids, language).await?;
        let mut result = SeriesTitleBulkResult::default();
        for (index, reference) in refs.iter().enumerate() {
            if let Some(series) = reference.tvdb_id.and_then(|id| bulk.series.get(&id)) {
                result.by_ref_index.insert(index, series.clone());
            } else {
                result.missing_ref_indexes.push(index);
            }
        }
        Ok(result)
    }
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        panic!("scan must batch matching")
    }
    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        self.queries.lock().await.extend_from_slice(queries);
        if let Some((started, release)) = &self.search_gate {
            started.add_permits(1);
            release.acquire().await.unwrap().forget();
        }
        Ok(queries
            .iter()
            .cloned()
            .map(|query| {
                let result = NESTED_DISCOVERY_TITLES.iter().find(|(id, name)| {
                    query.tvdb_id.as_deref() == Some(id.to_string().as_str())
                        || query.query.eq_ignore_ascii_case(name)
                });
                let items = result.map_or_default(|(id, name)| {
                    vec![MetadataSearchItem {
                        is_adult: false,
                        tvdb_id: id.to_string(),
                        name: (*name).into(),
                        year: Some(2024),
                        auto_match_safe: true,
                        auto_match_signals: vec!["identity".into()],
                        smg_id: None,
                        primary_source: None,
                        external_ids: vec![],
                    }]
                });
                (query, items)
            })
            .collect())
    }
    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        _kind: &str,
        language: &str,
        _create_missing: bool,
        _adult_titles: AdultTitles,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        self.search_tvdb_batch(queries, language).await
    }
    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Ok(vec![])
    }
    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Ok(Default::default())
    }
    async fn get_movie(&self, id: i64, _language: &str) -> AppResult<MovieMetadata> {
        let (_, name) = NESTED_DISCOVERY_TITLES
            .iter()
            .find(|(key, _)| *key == id)
            .unwrap();
        Ok(MovieMetadata {
            tvdb_id: Some(id),
            name: (*name).into(),
            year: Some(2024),
            ..Default::default()
        })
    }
    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        super::movie_titles_from_tvdb_bulk(self, refs, language).await
    }
    async fn get_metadata_bulk(
        &self,
        movies: &[i64],
        series: &[i64],
        language: &str,
    ) -> AppResult<BulkMetadataResult> {
        let mut result = BulkMetadataResult::default();
        for id in movies {
            result
                .movies
                .insert(*id, self.get_movie(*id, language).await?);
        }
        for id in series {
            let (_, name) = NESTED_DISCOVERY_TITLES
                .iter()
                .find(|(key, _)| key == id)
                .unwrap();
            result.series.insert(
                *id,
                SeriesMetadata {
                    tvdb_id: *id,
                    name: (*name).into(),
                    sort_name: (*name).into(),
                    slug: name.to_lowercase().replace(' ', "-"),
                    year: Some(2024),
                    seasons: [0, 1]
                        .into_iter()
                        .map(|number| SeasonMetadata {
                            tvdb_id: id * 10 + i64::from(number),
                            tmdb_id: None,
                            number,
                            label: format!("Season {number}"),
                            episode_type: "official".into(),
                            poster_url: None,
                        })
                        .collect(),
                    episodes: [0, 1]
                        .into_iter()
                        .map(|season_number| EpisodeMetadata {
                            tvdb_id: id * 100 + i64::from(season_number),
                            tmdb_id: None,
                            episode_number: 1,
                            name: "Opening".into(),
                            aired: "2024-01-01".into(),
                            runtime_minutes: 45,
                            is_filler: false,
                            is_recap: false,
                            overview: String::new(),
                            absolute_number: String::new(),
                            contiguous_absolute_number: None,
                            season_number,
                            image_url: String::new(),
                        })
                        .collect(),
                    ..Default::default()
                },
            );
        }
        Ok(result)
    }
}

async fn assert_fresh_nested_discovery(facet: MediaFacet) {
    let root = tempfile::tempdir().unwrap();
    let folders = [
        "Alpha Horizon (2024)",
        "Example Network/B/Beta Harbor (2024) {tvdb-702}",
        "ReleaseGroup/G/Gamma Valley (2024)",
        "Mixed/Delta Meadow (2024)",
    ];
    let mut expected_files = Vec::new();
    for (index, (_, name)) in NESTED_DISCOVERY_TITLES.iter().enumerate() {
        let suffix = if facet == MediaFacet::Movie {
            format!("{name}.2024.mkv")
        } else {
            match index {
                0 => format!("Season_1/{name}.S01E01.mkv"),
                1 => format!("Series 1/{name}.S01E01.mkv"),
                2 => format!("Special Episodes/{name}.S00E01.mkv"),
                _ => format!("{name}.S01E01.mkv"),
            }
        };
        let path = root.path().join(folders[index]).join(suffix);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"synthetic media").unwrap();
        expected_files.push(path);
    }
    // "Mixed" holds loose media beside a nested title folder; "Conflict" holds
    // files that disagree on identity. A folder whose name merely differs from
    // its files is not a conflict: that disagreement is left to title matching.
    for relative in [
        "Mixed/Mixed.2024.mkv",
        "Conflict/Conflict.2024.{imdb-tt0000001}.mkv",
        "Conflict/Other.Title.2024.{imdb-tt0000002}.mkv",
    ] {
        let path = root.path().join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"preserved ambiguous media").unwrap();
    }
    std::fs::create_dir_all(root.path().join("Empty")).unwrap();
    let mut baseline_queries = None;
    for custom_templates in [false, true] {
        let settings = Arc::new(StoredSettingsRepo::default());
        let gateway = Arc::new(NestedDiscoveryGateway::default());
        let unmatched = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
        let (app, user, _, _, media) =
            bootstrap_with_scan_unmatched_and_metadata_tracking_and_repos(
                settings,
                Arc::new(NestedDiscoveryScanner),
                unmatched.clone(),
                gateway.clone(),
            );
        update_default_library_roots(
            &app,
            &user,
            facet.clone(),
            vec![build_root_folder_entry(root.path(), true)],
        )
        .await
        .unwrap();
        if custom_templates {
            for (key, value) in [
                (
                    crate::FOLDER_TEMPLATE_KEY,
                    "{title_first_character}/{title_with_article} ({year})",
                ),
                (crate::SEASON_FOLDER_TEMPLATE_KEY, "Cycle {season:02}"),
                (crate::SPECIALS_FOLDER_TEMPLATE_KEY, "{title}"),
            ] {
                app.services
                    .config
                    .settings
                    .upsert_setting_json(
                        SETTINGS_SCOPE_SYSTEM,
                        key,
                        Some(facet.as_str().into()),
                        serde_json::to_string(value).unwrap(),
                        "test",
                        None,
                    )
                    .await
                    .unwrap();
            }
        }
        assert!(
            app.list_titles_unpaged(&user, Some(facet.clone()), None, None)
                .await
                .unwrap()
                .is_empty()
        );
        let mut first_ids = None;
        for pass in 0..2 {
            tokio::time::timeout(TEST_WAIT_DEADLINE, app.scan_library(&user, facet.clone()))
                .await
                .unwrap()
                .unwrap();
            let titles = app
                .list_titles_unpaged(&user, Some(facet.clone()), None, None)
                .await
                .unwrap();
            assert_eq!(
                titles.len(),
                4,
                "facet={facet:?}, custom={custom_templates}, pass={pass}; pending={:?}",
                unmatched.items().await
            );
            let mut ids: Vec<_> = titles.iter().map(|title| title.id.clone()).collect();
            ids.sort();
            if let Some(first) = &first_ids {
                assert_eq!(&ids, first);
            } else {
                first_ids = Some(ids);
            }
            for (index, (_, name)) in NESTED_DISCOVERY_TITLES.iter().enumerate() {
                let title = titles.iter().find(|t| t.name == *name).unwrap();
                assert_eq!(
                    title.folder_path.as_deref(),
                    Some(root.path().join(folders[index]).to_str().unwrap())
                );
                let files = media.list_media_files_for_title(&title.id).await.unwrap();
                assert_eq!(
                    files.len(),
                    1,
                    "{name}: {files:?}; pending={:?}",
                    unmatched.items().await
                );
                assert_eq!(files[0].file_path, expected_files[index].to_str().unwrap());
            }
            let pending = unmatched.items().await;
            assert_eq!(pending.len(), 2, "{pending:?}");
            assert!(
                pending.iter().all(|item| {
                    item.status == PendingImportStatus::Ignored
                        && item
                            .reason_code
                            .is(crate::LibraryScanReason::InvalidTitleBoundary)
                }),
                "{pending:?}"
            );
            for relative in ["Mixed", "Conflict"] {
                assert!(
                    pending
                        .iter()
                        .any(|item| item.item_path == root.path().join(relative).to_string_lossy())
                );
            }
            if pass == 0 {
                let mut queries = gateway.queries.lock().await.clone();
                queries.sort_by_key(|q| (q.query.clone(), q.tvdb_id.clone()));
                assert_eq!(queries.len(), 4, "{queries:?}");
                for query in &queries {
                    assert_eq!(
                        query.type_hint,
                        if facet == MediaFacet::Movie {
                            "movie"
                        } else {
                            "series"
                        }
                    );
                    assert!(
                        query.query.is_empty()
                            || NESTED_DISCOVERY_TITLES
                                .iter()
                                .any(|(_, name)| query.query.eq_ignore_ascii_case(name)),
                        "organizer leaked: {query:?}"
                    );
                    if query.tvdb_id.is_none() {
                        assert_eq!(query.year, Some(2024));
                    } else {
                        assert_eq!(query.tvdb_id.as_deref(), Some("702"));
                    }
                }
                assert!(queries.iter().any(|q| q.tvdb_id.as_deref() == Some("702")));
                if let Some(baseline) = &baseline_queries {
                    assert_eq!(&queries, baseline);
                } else {
                    baseline_queries = Some(queries);
                }
            }
        }
        assert_eq!(
            std::fs::read(root.path().join("Mixed/Mixed.2024.mkv")).unwrap(),
            b"preserved ambiguous media"
        );
    }
}

#[tokio::test]
async fn fresh_nested_movie_scan_matches_and_owns_only_individual_titles() {
    assert_fresh_nested_discovery(MediaFacet::Movie).await;
}

#[tokio::test]
async fn fresh_nested_series_scan_matches_and_owns_only_individual_titles() {
    assert_fresh_nested_discovery(MediaFacet::Series).await;
}

struct HydratingMovieSearchGateway {
    search_item: MetadataSearchItem,
    movie: MovieMetadata,
}

#[async_trait]
impl MetadataGateway for HydratingMovieSearchGateway {
    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        super::movie_titles_from_tvdb_bulk(self, refs, language).await
    }

    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        kind: &str,
        language: &str,
        _create_missing: bool,
        _adult_titles: AdultTitles,
    ) -> AppResult<std::collections::HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        super::movie_title_batch_from_tvdb(self, queries, kind, language).await
    }

    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Ok(vec![self.search_item.clone()])
    }

    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Ok(queries
            .iter()
            .cloned()
            .map(|query| (query, vec![self.search_item.clone()]))
            .collect())
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Ok(Vec::new())
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Ok(MultiMetadataSearchResult::default())
    }

    async fn get_movie(&self, tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        if self.movie.tvdb_id == Some(tvdb_id) {
            Ok(self.movie.clone())
        } else {
            Err(AppError::NotFound(format!("movie {tvdb_id}")))
        }
    }

    async fn get_metadata_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        Ok(BulkMetadataResult {
            movies: movie_tvdb_ids
                .iter()
                .filter(|tvdb_id| Some(**tvdb_id) == self.movie.tvdb_id)
                .map(|tvdb_id| (*tvdb_id, self.movie.clone()))
                .collect(),
            series: HashMap::new(),
        })
    }
}

#[derive(Clone, Default)]
struct CountingRecommendationMetadataGateway {
    movies: HashMap<i64, MovieMetadata>,
    title_recommendation_calls: Arc<AtomicUsize>,
    recommendation_release: Option<Arc<Notify>>,
}

#[async_trait]
impl MetadataGateway for CountingRecommendationMetadataGateway {
    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        super::movie_titles_from_tvdb_bulk(self, refs, language).await
    }

    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        kind: &str,
        language: &str,
        _create_missing: bool,
        _adult_titles: AdultTitles,
    ) -> AppResult<std::collections::HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        super::movie_title_batch_from_tvdb(self, queries, kind, language).await
    }

    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn get_movie(&self, tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        self.movies
            .get(&tvdb_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("movie {tvdb_id}")))
    }

    async fn get_metadata_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        let movies = movie_tvdb_ids
            .iter()
            .filter_map(|tvdb_id| {
                self.movies
                    .get(tvdb_id)
                    .cloned()
                    .map(|movie| (*tvdb_id, movie))
            })
            .collect();
        Ok(BulkMetadataResult {
            movies,
            series: HashMap::new(),
        })
    }

    async fn title_recommendations(
        &self,
        _input: &TitleRecommendationsInput,
    ) -> AppResult<DiscoveryRelatedResult> {
        self.title_recommendation_calls
            .fetch_add(1, Ordering::SeqCst);
        if let Some(release) = &self.recommendation_release {
            release.notified().await;
        }
        Ok(DiscoveryRelatedResult {
            subject_key: "tvdb:movie:1".to_string(),
            query: String::new(),
            generated_at: "2026-01-01T00:00:00Z".to_string(),
            results: Vec::new(),
            groups: Vec::new(),
        })
    }
}

#[derive(Clone, Default)]
struct PerDirectoryBlockingLibraryScanner {
    library_files: Arc<Mutex<Vec<LibraryFile>>>,
    directory_files: Arc<Mutex<std::collections::HashMap<String, Vec<LibraryFile>>>>,
    scanned_directories: Arc<Mutex<Vec<String>>>,
    blocked_directories: Arc<Mutex<std::collections::HashSet<String>>>,
    blocked_scan_calls: Arc<AtomicUsize>,
    blocked_scan_started: Arc<Notify>,
    release_blocked_scans: Arc<Notify>,
}

impl PerDirectoryBlockingLibraryScanner {
    async fn set_library_files(&self, files: Vec<LibraryFile>) {
        *self.library_files.lock().await = files;
    }

    async fn set_directory_files(&self, root: &std::path::Path, files: Vec<LibraryFile>) {
        self.directory_files
            .lock()
            .await
            .insert(root.to_string_lossy().to_string(), files);
    }

    async fn scanned_directories(&self) -> Vec<String> {
        self.scanned_directories.lock().await.clone()
    }

    async fn block_directory(&self, root: &std::path::Path) {
        self.blocked_directories
            .lock()
            .await
            .insert(root.to_string_lossy().to_string());
    }

    async fn release_blocked_directory_scans(&self) {
        self.blocked_directories.lock().await.clear();
        self.release_blocked_scans.notify_waiters();
    }

    async fn release_blocked_directory_scan(&self, root: &std::path::Path) {
        self.blocked_directories
            .lock()
            .await
            .remove::<str>(root.to_string_lossy().as_ref());
        self.release_blocked_scans.notify_waiters();
    }

    async fn wait_for_blocked_directory_scan(&self) {
        if self.blocked_scan_calls.load(Ordering::SeqCst) > 0 {
            return;
        }
        timeout(TEST_WAIT_DEADLINE, async {
            loop {
                let notified = self.blocked_scan_started.notified();
                if self.blocked_scan_calls.load(Ordering::SeqCst) > 0 {
                    break;
                }
                notified.await;
            }
        })
        .await
        .expect("timed out waiting for blocked title directory scan");
    }

    async fn wait_for_blocked_directory_scan_count(&self, expected: usize) {
        if self.blocked_scan_calls.load(Ordering::SeqCst) >= expected {
            return;
        }
        timeout(TEST_WAIT_DEADLINE, async {
            loop {
                let notified = self.blocked_scan_started.notified();
                if self.blocked_scan_calls.load(Ordering::SeqCst) >= expected {
                    break;
                }
                notified.await;
            }
        })
        .await
        .expect("timed out waiting for concurrent blocked title directory scans");
    }
}

#[async_trait]
impl LibraryScanner for PerDirectoryBlockingLibraryScanner {
    async fn scan_library(&self, _root: &str) -> AppResult<Vec<LibraryFile>> {
        Ok(self.library_files.lock().await.clone())
    }

    async fn scan_directory(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        loop {
            let should_block = self.blocked_directories.lock().await.contains(root);
            if !should_block {
                break;
            }
            self.blocked_scan_calls.fetch_add(1, Ordering::SeqCst);
            self.blocked_scan_started.notify_waiters();
            self.release_blocked_scans.notified().await;
        }
        Ok(self
            .directory_files
            .lock()
            .await
            .get(root)
            .cloned()
            .unwrap_or_default())
    }

    // The shallow evidence listing never blocks: it models the real
    // scanner's single readdir, while the recursive walk above can be held.
    async fn scan_directory_children(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        self.scanned_directories.lock().await.push(root.to_string());
        let root_path = std::path::Path::new(root).to_path_buf();
        Ok(self
            .directory_files
            .lock()
            .await
            .get(root)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|file| {
                std::path::Path::new(&file.path)
                    .parent()
                    .is_some_and(|parent| parent == root_path.as_path())
            })
            .collect())
    }

    async fn scan_library_batched(
        &self,
        _root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let files = self.library_files.lock().await.clone();
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tx.send(Ok(files))
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        Ok(rx)
    }

    async fn scan_directory_batched(
        &self,
        root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let files = self.scan_directory(root).await?;
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tx.send(Ok(files))
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        Ok(rx)
    }
}

#[derive(Clone, Default)]
struct BlockingMediaAnalyzer {
    analyze_calls: Arc<AtomicUsize>,
    active_calls: Arc<AtomicUsize>,
    max_active_calls: Arc<AtomicUsize>,
    analyze_started: Arc<Notify>,
    block_analysis: Arc<AtomicUsize>,
    release_analysis: Arc<Notify>,
}

impl BlockingMediaAnalyzer {
    fn block(&self) {
        self.block_analysis.store(1, Ordering::SeqCst);
    }

    fn release(&self) {
        self.block_analysis.store(0, Ordering::SeqCst);
        self.release_analysis.notify_waiters();
    }

    async fn wait_for_analysis(&self) {
        if self.analyze_calls.load(Ordering::SeqCst) > 0 {
            return;
        }
        timeout(TEST_WAIT_DEADLINE, async {
            loop {
                let notified = self.analyze_started.notified();
                if self.analyze_calls.load(Ordering::SeqCst) > 0 {
                    break;
                }
                notified.await;
            }
        })
        .await
        .expect("timed out waiting for media analysis");
    }

    async fn wait_for_active_analysis(&self, expected: usize) {
        if self.active_calls.load(Ordering::SeqCst) >= expected {
            return;
        }
        timeout(TEST_WAIT_DEADLINE, async {
            loop {
                let notified = self.analyze_started.notified();
                if self.active_calls.load(Ordering::SeqCst) >= expected {
                    break;
                }
                notified.await;
            }
        })
        .await
        .expect("timed out waiting for active media analysis");
    }

    fn max_active_calls(&self) -> usize {
        self.max_active_calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl MediaAnalyzer for BlockingMediaAnalyzer {
    async fn analyze_file(&self, _path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.analyze_calls.fetch_add(1, Ordering::SeqCst);
        let active = self.active_calls.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_active_calls.fetch_max(active, Ordering::SeqCst);
        self.analyze_started.notify_waiters();
        loop {
            let notified = self.release_analysis.notified();
            if self.block_analysis.load(Ordering::SeqCst) == 0 {
                break;
            }
            notified.await;
        }
        self.active_calls.fetch_sub(1, Ordering::SeqCst);
        Ok(MediaAnalysisOutcome::Invalid(
            "blocked test analyzer".to_string(),
        ))
    }
}

#[derive(Clone, Default)]
pub(super) struct CountingValidMediaAnalyzer {
    analyze_calls: Arc<AtomicUsize>,
}

impl CountingValidMediaAnalyzer {
    fn analyze_calls(&self) -> usize {
        self.analyze_calls.load(Ordering::SeqCst)
    }
}

fn test_valid_media_analysis() -> MediaFileAnalysis {
    MediaFileAnalysis {
        details: Default::default(),
        video_codec: None,
        video_width: Some(1920),
        video_height: Some(1080),
        video_bitrate_kbps: None,
        video_bit_depth: None,
        video_hdr_format: None,
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: None,
        video_profile: None,
        audio_codec: None,
        audio_profile: None,
        audio_channels: None,
        audio_bitrate_kbps: None,
        audio_languages: Vec::new(),
        audio_streams: Vec::new(),
        subtitle_languages: Vec::new(),
        subtitle_codecs: Vec::new(),
        subtitle_streams: Vec::new(),
        has_multiaudio: false,
        duration_seconds: Some(60),
        num_chapters: None,
        container_format: Some("Matroska".to_string()),
    }
}

#[async_trait]
impl MediaAnalyzer for CountingValidMediaAnalyzer {
    async fn analyze_file(&self, _path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.analyze_calls.fetch_add(1, Ordering::SeqCst);
        Ok(MediaAnalysisOutcome::Valid(Box::new(
            test_valid_media_analysis(),
        )))
    }
}

/// An analyzer that fails for one path and succeeds for every other, so a
/// test can prove one file's analysis failure does not take the rest of the
/// title's files down with it.
#[derive(Clone)]
struct FailingPathMediaAnalyzer {
    failing_path: std::path::PathBuf,
    analyze_calls: Arc<AtomicUsize>,
}

impl FailingPathMediaAnalyzer {
    fn new(failing_path: std::path::PathBuf) -> Self {
        Self {
            failing_path,
            analyze_calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn analyze_calls(&self) -> usize {
        self.analyze_calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl MediaAnalyzer for FailingPathMediaAnalyzer {
    async fn analyze_file(&self, path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.analyze_calls.fetch_add(1, Ordering::SeqCst);
        if path == self.failing_path {
            return Err(AppError::Repository(
                "simulated transient probe failure".to_string(),
            ));
        }
        Ok(MediaAnalysisOutcome::Valid(Box::new(
            test_valid_media_analysis(),
        )))
    }
}

type MetadataSearchBatch = (Vec<MetadataSearchQuery>, String, bool);

#[derive(Clone, Default)]
struct RecordingExactIdMetadataGateway {
    batch_queries: Arc<Mutex<Vec<Vec<MetadataSearchQuery>>>>,
    title_batch_queries: Arc<Mutex<Vec<MetadataSearchBatch>>>,
    /// Answer movie title searches with a TMDB-primary title instead of the
    /// TVDB-backed identity match every other search gets.
    tmdb_primary_movie_matches: bool,
    rich_external_ids: bool,
    detail_calls: Arc<AtomicUsize>,
}

impl RecordingExactIdMetadataGateway {
    fn with_tmdb_primary_movie_matches() -> Self {
        Self {
            tmdb_primary_movie_matches: true,
            ..Default::default()
        }
    }

    /// SMG answers every facet with the full identity set, and every facet keeps
    /// it: a scan-created series or anime title carries the same identity set a
    /// movie does.
    fn with_rich_external_ids(mut self) -> Self {
        self.rich_external_ids = true;
        self
    }

    fn rich_external_ids(&self) -> Vec<ExternalId> {
        if !self.rich_external_ids {
            return vec![];
        }
        vec![
            ExternalId::new("smg".to_string(), "5555".to_string()),
            ExternalId::new("tmdb".to_string(), "6666".to_string()),
            ExternalId::new("imdb".to_string(), "tt0055555".to_string()),
        ]
    }

    async fn batch_queries(&self) -> Vec<Vec<MetadataSearchQuery>> {
        self.batch_queries.lock().await.clone()
    }

    async fn title_batch_queries(&self) -> Vec<(Vec<MetadataSearchQuery>, String, bool)> {
        self.title_batch_queries.lock().await.clone()
    }

    fn detail_calls(&self) -> usize {
        self.detail_calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl MetadataGateway for RecordingExactIdMetadataGateway {
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Ok(Vec::new())
    }

    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        self.batch_queries.lock().await.push(queries.to_vec());
        Ok(queries
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, query)| {
                let tvdb_id = query
                    .tvdb_id
                    .clone()
                    .or_else(|| query.tmdb_id.clone())
                    .unwrap_or_else(|| format!("900{index:03}"));
                (
                    query,
                    vec![MetadataSearchItem {
                        is_adult: false,
                        name: format!("Deliberately Different Identity Title {tvdb_id}"),
                        tvdb_id,
                        smg_id: self.rich_external_ids.then_some(5_555),
                        primary_source: None,
                        external_ids: self.rich_external_ids(),
                        year: Some(1901),
                        auto_match_safe: true,
                        auto_match_signals: vec!["identity".to_string()],
                    }],
                )
            })
            .collect())
    }

    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        kind: &str,
        language: &str,
        create_missing: bool,
        _adult_titles: AdultTitles,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        if kind != "movie" {
            // Series always search through the title surface; this fixture
            // answers them with the same identity matches as its TVDB batch.
            return self.search_tvdb_batch(queries, language).await;
        }
        self.title_batch_queries.lock().await.push((
            queries.to_vec(),
            kind.to_string(),
            create_missing,
        ));
        if !self.tmdb_primary_movie_matches {
            // Recorded as a title batch above; answered with the same identity
            // matches as the TVDB batch.
            return self.search_tvdb_batch(queries, language).await;
        }

        assert_eq!(kind, "movie");
        Ok(queries
            .iter()
            .cloned()
            .map(|query| {
                let tmdb_id = query.tmdb_id.clone().expect("tmdb identity hint");
                (
                    query,
                    vec![MetadataSearchItem {
                        is_adult: false,
                        name: "TMDB Primary Match".to_string(),
                        tvdb_id: if self.rich_external_ids {
                            "444444".to_string()
                        } else {
                            String::new()
                        },
                        smg_id: Some(7_777),
                        primary_source: Some("tmdb".to_string()),
                        external_ids: vec![
                            ExternalId::new("tmdb".to_string(), tmdb_id),
                            ExternalId::new("imdb".to_string(), "tt0077777".to_string()),
                        ],
                        year: Some(2020),
                        auto_match_safe: true,
                        auto_match_signals: vec!["external_id:tmdb".to_string()],
                    }],
                )
            })
            .collect())
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Ok(Vec::new())
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Ok(MultiMetadataSearchResult::default())
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        self.detail_calls.fetch_add(1, Ordering::SeqCst);
        Err(AppError::NotFound(
            "movie metadata unavailable in test".into(),
        ))
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        Ok(BulkMetadataResult::default())
    }
}

#[derive(Clone, Default)]
struct BlockingBulkHydrationMetadataGateway {
    bulk_calls: Arc<AtomicUsize>,
    bulk_started: Arc<Notify>,
    released_through: Arc<AtomicUsize>,
    release_notify: Arc<Notify>,
}

impl BlockingBulkHydrationMetadataGateway {
    async fn wait_for_bulk_calls(&self, expected_calls: usize) {
        if self.bulk_calls.load(Ordering::SeqCst) >= expected_calls {
            return;
        }
        timeout(TEST_WAIT_DEADLINE, async {
            loop {
                let notified = self.bulk_started.notified();
                if self.bulk_calls.load(Ordering::SeqCst) >= expected_calls {
                    break;
                }
                notified.await;
            }
        })
        .await
        .expect("timed out waiting for bulk hydration");
    }

    fn release_through(&self, call_number: usize) {
        self.released_through.store(call_number, Ordering::SeqCst);
        self.release_notify.notify_waiters();
    }

    fn release_all(&self) {
        self.release_through(usize::MAX);
    }
}

#[async_trait]
impl MetadataGateway for BlockingBulkHydrationMetadataGateway {
    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        super::movie_titles_from_tvdb_bulk(self, refs, language).await
    }

    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        kind: &str,
        language: &str,
        _create_missing: bool,
        _adult_titles: AdultTitles,
    ) -> AppResult<std::collections::HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        super::movie_title_batch_from_tvdb(self, queries, kind, language).await
    }

    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Ok(Vec::new())
    }

    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Ok(queries
            .iter()
            .cloned()
            .map(|query| (query, Vec::new()))
            .collect())
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Ok(Vec::new())
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Ok(MultiMetadataSearchResult::default())
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        Err(AppError::NotFound(
            "movie metadata unavailable in test".into(),
        ))
    }

    async fn get_metadata_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        let call_number = self.bulk_calls.fetch_add(1, Ordering::SeqCst) + 1;
        self.bulk_started.notify_waiters();
        while self.released_through.load(Ordering::SeqCst) < call_number {
            self.release_notify.notified().await;
        }
        Ok(BulkMetadataResult {
            movies: movie_tvdb_ids
                .iter()
                .map(|tvdb_id| {
                    (
                        *tvdb_id,
                        make_movie_metadata(*tvdb_id, "Hydrated Test Title"),
                    )
                })
                .collect(),
            series: HashMap::new(),
        })
    }
}

#[tokio::test]
async fn manual_title_create_without_hydration_does_not_fetch_poster() {
    let metadata_gateway = Arc::new(RecordingExactIdMetadataGateway::default());
    let (app, user, _titles) = bootstrap_with_metadata_gateway_and_titles(metadata_gateway.clone());

    let created = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Fixture 1234".to_string(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "1234".to_string())],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");

    assert_eq!(metadata_gateway.detail_calls(), 0);
    assert_eq!(created.title.poster_url, None);
}

#[tokio::test]
async fn movie_full_scan_persists_and_reconciles_unmatched_items() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let first_folder = tempdir.path().join("Unknown One (2020)");
    std::fs::create_dir(&first_folder).expect("create first movie folder");
    let first_path = first_folder.join("Unknown.One.2020.1080p.WEB-DL.mkv");
    std::fs::write(&first_path, b"movie").expect("write first movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        library_scanner.clone(),
        unmatched_items.clone(),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    let first_summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("first movie scan");
    assert_eq!(first_summary.scanned, 1);
    assert_eq!(first_summary.unmatched, 1);

    let first_items = unmatched_items.items().await;
    assert_eq!(first_items.len(), 1);
    assert_eq!(first_items[0].facet, MediaFacet::Movie);
    assert_eq!(first_items[0].item_path, first_folder.to_string_lossy());
    let first_session_id = first_items[0].scan_session_id.clone();

    let second_summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("second movie scan");
    assert_eq!(second_summary.unmatched, 1);

    let second_items = unmatched_items.items().await;
    assert_eq!(second_items.len(), 1);
    assert_ne!(second_items[0].scan_session_id, first_session_id);

    std::fs::remove_dir_all(&first_folder).expect("remove first movie folder");
    let second_folder = tempdir.path().join("Unknown Two (2021)");
    std::fs::create_dir(&second_folder).expect("create second movie folder");
    let second_path = second_folder.join("Unknown.Two.2021.2160p.BluRay.mkv");
    std::fs::write(&second_path, b"movie").expect("write second movie file");
    let third_summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("third movie scan");
    assert_eq!(third_summary.scanned, 1);
    assert_eq!(third_summary.unmatched, 1);

    let third_items = unmatched_items.items().await;
    assert_eq!(third_items.len(), 1);
    assert_eq!(third_items[0].item_path, second_folder.to_string_lossy());
}

#[tokio::test]
async fn library_scan_reconcile_preserves_unseen_descendants_of_current_ignored_boundaries() {
    use crate::library_scan_unmatched::{
        IgnoredLibraryScanItemArgs, LibraryScanReason, build_ignored_library_scan_item,
        reconcile_library_scan_unmatched_items,
    };

    let tempdir = tempfile::tempdir().expect("tempdir");
    let scan_root = tempdir.path().to_string_lossy().to_string();
    for facet in [MediaFacet::Movie, MediaFacet::Series] {
        for reason in [
            LibraryScanReason::InvalidTitleBoundary,
            LibraryScanReason::SkippedUnusableTitleEvidence,
        ] {
            let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
            let (app, _) = bootstrap_with_scan_unmatched_tracking(
                Arc::new(StoredSettingsRepo::default()),
                Arc::new(MutableLibraryScanner::default()),
                unmatched_items.clone(),
            );
            let mut paths = std::collections::HashMap::new();
            for (relative, status) in [
                ("Opaque", PendingImportStatus::Ignored),
                ("Opaque/Previous Title", PendingImportStatus::Pending),
                (
                    "Opaque/Previous Title/Season 01/Episode.mkv",
                    PendingImportStatus::Pending,
                ),
                ("Opaque Other/Removed Title", PendingImportStatus::Pending),
                ("Healthy", PendingImportStatus::Pending),
                ("Healthy/Removed Title", PendingImportStatus::Pending),
                ("Missing", PendingImportStatus::Ignored),
                ("Missing/Removed Title", PendingImportStatus::Pending),
            ] {
                let item_path = tempdir.path().join(relative).to_string_lossy().to_string();
                let mut item = build_ignored_library_scan_item(
                    &facet,
                    "fixture-library",
                    IgnoredLibraryScanItemArgs {
                        title_id: None,
                        session_id: Some("fixture-session"),
                        library_path: &scan_root,
                        item_path: &item_path,
                        display_name: relative,
                        query: relative,
                        year_hint: None,
                        reason_code: reason.into(),
                        error_message: None,
                        size_bytes: None,
                    },
                );
                item.status = status;
                unmatched_items
                    .upsert_library_scan_unmatched_item(&item)
                    .await
                    .expect("seed unmatched item");
                paths.insert(relative, item_path);
            }
            let seen_paths = [paths["Opaque"].clone(), paths["Healthy"].clone()]
                .into_iter()
                .collect();

            reconcile_library_scan_unmatched_items(&app, &facet, &scan_root, &seen_paths)
                .await
                .expect("reconcile partially observed library");

            let remaining: std::collections::HashSet<_> = unmatched_items
                .items()
                .await
                .into_iter()
                .map(|item| item.item_path)
                .collect();
            let expected = [
                "Opaque",
                "Opaque/Previous Title",
                "Opaque/Previous Title/Season 01/Episode.mkv",
                "Healthy",
            ]
            .map(|relative| paths[relative].clone())
            .into_iter()
            .collect();
            assert_eq!(remaining, expected, "facet={facet:?}, reason={reason}");

            let seen_paths = [paths["Healthy"].clone()].into_iter().collect();
            reconcile_library_scan_unmatched_items(&app, &facet, &scan_root, &seen_paths)
                .await
                .expect("reconcile fully observed library");
            let remaining = unmatched_items.items().await;
            assert_eq!(remaining.len(), 1);
            assert_eq!(remaining[0].item_path, paths["Healthy"]);
        }
    }
}

#[tokio::test]
async fn movie_full_scan_keeps_refused_title_boundary_rows_across_reconcile() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let mixed_parent = tempdir
        .path()
        .join("M")
        .join("Mqvx Mixed Placeholder (2003)");
    let mixed_child = mixed_parent.join("Mqvx Nested Placeholder (2004)");
    std::fs::create_dir_all(&mixed_child).expect("create mixed layout");
    let parent_file = mixed_parent.join("Mqvx Mixed Placeholder (2003).mkv");
    let child_file = mixed_child.join("Mqvx Nested Placeholder (2004).mkv");
    std::fs::write(&parent_file, b"parent").expect("write parent movie file");
    std::fs::write(&child_file, b"child").expect("write nested movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            crate::FOLDER_TEMPLATE_KEY,
            Some(MediaFacet::Movie.as_str().to_string()),
            serde_json::to_string("{title_first_character}/{title_with_article} ({year})")
                .expect("serialize template"),
            "test",
            None,
        )
        .await
        .expect("set the nested movie folder template");
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    let refused_rows = |items: &[LibraryScanUnmatchedItem]| {
        items
            .iter()
            .filter(|item| {
                item.item_path == mixed_parent.to_string_lossy()
                    && item
                        .reason_code
                        .is(crate::LibraryScanReason::InvalidTitleBoundary)
            })
            .count()
    };

    for pass in 1..=2 {
        app.scan_library(&user, MediaFacet::Movie)
            .await
            .expect("movie scan");
        let items = unmatched_items.items().await;
        assert_eq!(
            refused_rows(&items),
            1,
            "scan {pass} must keep the refused mixed-layout row; rows: {:?}",
            items
                .iter()
                .map(|item| (item.item_path.clone(), item.reason_code.clone()))
                .collect::<Vec<_>>()
        );
    }

    assert_eq!(std::fs::read(&parent_file).unwrap(), b"parent");
    assert_eq!(std::fs::read(&child_file).unwrap(), b"child");
    assert!(
        app.list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn title_scan_returns_error_when_one_off_hydration_fails() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let (app, user, _) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile movie root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Hydration Missing".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb", "900001")],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create movie title");

    let error = app
        .scan_title_library(&user, &title.id)
        .await
        .expect_err("one-off hydration failure should propagate");

    assert!(
        error
            .to_string()
            .contains("bulk metadata response missing title"),
        "unexpected error: {error}"
    );
}

#[tokio::test]
async fn title_scan_returns_error_when_one_off_walk_fails() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile movie root");
    let title = create_movie_title_with_folder(&app, &user, "Broken Root", tempdir.path()).await;
    {
        let mut store = titles.store.lock().await;
        let stored = store
            .iter_mut()
            .find(|candidate| candidate.id == title.id)
            .expect("stored title");
        stored.root_folder_id = "missing-root".to_string();
    }

    let error = app
        .scan_title_library(&user, &title.id)
        .await
        .expect_err("one-off walk failure should propagate");

    assert!(
        error.to_string().contains("missing-root"),
        "unexpected error: {error}"
    );
}

#[tokio::test]
async fn movie_title_scan_removes_missing_tracked_movie_file() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_folder = tempdir.path().join("Ironclad (1997)");
    std::fs::create_dir_all(&title_folder).expect("create movie folder");
    let movie_path = title_folder.join("Ironclad (1997) - 2160p.mkv");
    std::fs::write(&movie_path, b"movie").expect("write movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) =
        bootstrap_with_scan_unmatched_tracking(settings, library_scanner, unmatched_items);
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    app.create_download_client_config(
        &user,
        NewDownloadClientConfig {
            name: "NZBGet".to_string(),
            client_type: "nzbget".to_string(),
            config_json: "{}".to_string(),
            client_priority: 1,
            is_enabled: true,
            proxy_config_id: None,
        },
    )
    .await
    .expect("create download client config");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Ironclad".into(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                year: Some(1997),
                ..Default::default()
            },
        )
        .await
        .expect("create movie title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_folder.to_string_lossy().as_ref())
        .await
        .expect("set movie folder path");

    let movie_path_string = movie_path.to_string_lossy().to_string();
    app.services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("2160p".to_string()),
            ordered_path: Some(movie_path_string.clone()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: title.monitored,
            created_at: Utc::now(),
        })
        .await
        .expect("seed movie collection");
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: movie_path_string,
            size_bytes: 5,
            quality_label: Some("2160p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed movie media file");

    std::fs::remove_file(&movie_path).expect("remove movie file externally");

    let summary = app
        .scan_title_library(&user, &title.id)
        .await
        .expect("movie title scan should succeed");

    assert_eq!(summary.imported, 0);
    assert_eq!(summary.skipped, 0);
    assert!(
        app.services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files")
            .is_empty()
    );
    assert!(
        app.services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await
            .expect("list collections")
            .is_empty()
    );
}

/// The coverage receipts left for a movie whose tracked file vanished.
async fn movie_lost_file_coverage_after_scan(monitored: bool) -> Vec<String> {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_folder = tempdir.path().join("Quiet Lantern (2026)");
    std::fs::create_dir_all(&title_folder).expect("create movie folder");
    let movie_path = title_folder.join("Quiet Lantern (2026) - 1080p.mkv");
    std::fs::write(&movie_path, b"movie").expect("write movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::new());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile movie root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Quiet Lantern".into(),
                facet: MediaFacet::Movie,
                monitored,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create movie title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_folder.to_string_lossy().as_ref())
        .await
        .expect("set movie folder path");
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: movie_path.to_string_lossy().to_string(),
            size_bytes: 5,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed movie media file");
    let scope_key = format!("title:{}", title.id);
    coverage
        .record_coverage(&scope_key, "movie", "indexer-a", "fp")
        .await
        .expect("seed coverage");

    std::fs::remove_file(&movie_path).expect("remove movie file externally");
    app.scan_title_library(&user, &title.id)
        .await
        .expect("movie title scan should succeed");
    assert!(
        app.services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files")
            .is_empty()
    );

    coverage.indexers_for_scope(&scope_key).await
}

#[tokio::test]
async fn movie_title_scan_reopens_coverage_when_a_monitored_movie_loses_its_file() {
    assert!(movie_lost_file_coverage_after_scan(true).await.is_empty());
}

#[tokio::test]
async fn movie_title_scan_keeps_coverage_when_an_unmonitored_movie_loses_its_file() {
    assert_eq!(
        movie_lost_file_coverage_after_scan(false).await,
        vec!["indexer-a".to_string()]
    );
}

/// Where a tracked link's target sat before it went away.
#[cfg(unix)]
#[derive(Clone, Copy)]
enum DeadLinkTarget {
    /// The target's folder is still there with other entries in it.
    GoneFromPopulatedFolder,
    /// The target's folder is there but empty.
    GoneFromEmptyFolder,
    /// The target's folders are gone and the nearest folder left is empty.
    MissingMountPoint,
    /// A folder on the target's path is itself a link that leads nowhere.
    BehindDeadFolderLink,
}

/// Which volume a tracked file was last seen alive on.
#[cfg(unix)]
#[derive(Clone, Copy)]
enum SeenOn {
    /// The volume the target's folders are on.
    ItsVolume,
    /// Another volume, as a volume mounted over the target's folders that is
    /// no longer mounted.
    AnotherVolume,
    /// It was never seen alive.
    Never,
}

#[cfg(unix)]
async fn seen_on_token(seen: SeenOn, folder: &Path) -> Option<String> {
    match seen {
        SeenOn::ItsVolume => Some(
            crate::disk::Disk::process()
                .follow_with_volume(folder)
                .await
                .1
                .expect("the fixture folder's volume")
                .as_str()
                .to_owned(),
        ),
        SeenOn::AnotherVolume => Some("u:fixture-other-volume".to_owned()),
        SeenOn::Never => None,
    }
}

/// Scan a monitored movie whose tracked file is a link that can no longer be
/// followed. Returns whether its record survived, the coverage left for it,
/// and whether the link is still on disk.
#[cfg(unix)]
async fn movie_dead_link_scan(target: DeadLinkTarget, seen: SeenOn) -> (bool, Vec<String>, bool) {
    let library = tempfile::tempdir().expect("library tempdir");
    let outside = tempfile::tempdir().expect("outside tempdir");
    let title_folder = library.path().join("Example Film Alpha (2026)");
    std::fs::create_dir_all(&title_folder).expect("create movie folder");
    let target_path = match target {
        DeadLinkTarget::GoneFromPopulatedFolder => {
            let folder = outside.path().join("Seeding");
            std::fs::create_dir_all(&folder).expect("create seeding folder");
            std::fs::write(folder.join("Other.Release.mkv"), b"other").expect("write neighbour");
            folder.join("Example.Film.Alpha.2026.1080p.mkv")
        }
        DeadLinkTarget::GoneFromEmptyFolder => {
            let folder = outside.path().join("mount");
            std::fs::create_dir_all(&folder).expect("create mount point");
            folder.join("Example.Film.Alpha.2026.1080p.mkv")
        }
        DeadLinkTarget::MissingMountPoint => outside
            .path()
            .join("volume/Films/Example.Film.Alpha.2026.1080p.mkv"),
        DeadLinkTarget::BehindDeadFolderLink => {
            std::fs::write(outside.path().join("Other.Release.mkv"), b"other")
                .expect("write neighbour");
            std::os::unix::fs::symlink(
                outside.path().join("absent volume"),
                outside.path().join("mount"),
            )
            .expect("link mount point");
            outside
                .path()
                .join("mount/Films/Example.Film.Alpha.2026.1080p.mkv")
        }
    };
    let seen_on = seen_on_token(seen, outside.path()).await;
    let link_path = title_folder.join("Example Film Alpha (2026) - 1080p.mkv");
    std::os::unix::fs::symlink(&target_path, &link_path).expect("link movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            library.path().to_string_lossy().as_ref(),
        )
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::new());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile movie root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Example Film Alpha".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create movie title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_folder.to_string_lossy().as_ref())
        .await
        .expect("set movie folder path");
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: link_path.to_string_lossy().to_string(),
            size_bytes: 5,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed movie media file");
    if let Some(volume) = seen_on {
        app.services
            .library
            .media_files
            .record_media_file_link_volumes(&[(file_id, volume)])
            .await
            .expect("seed the volume the file was seen on");
    }
    let scope_key = format!("title:{}", title.id);
    coverage
        .record_coverage(&scope_key, "movie", "indexer-a", "fp")
        .await
        .expect("seed coverage");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("movie title scan should succeed");

    let kept = !app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
        .is_empty();
    let link_stays = std::fs::symlink_metadata(&link_path)
        .is_ok_and(|metadata| metadata.file_type().is_symlink());
    (
        kept,
        coverage.indexers_for_scope(&scope_key).await,
        link_stays,
    )
}

#[cfg(unix)]
#[tokio::test]
async fn movie_title_scan_retires_a_dead_link_whose_target_left_a_populated_folder() {
    assert_eq!(
        movie_dead_link_scan(DeadLinkTarget::GoneFromPopulatedFolder, SeenOn::ItsVolume).await,
        (false, Vec::new(), true)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn movie_title_scan_retires_a_dead_link_whose_target_left_an_empty_folder_on_its_volume() {
    assert_eq!(
        movie_dead_link_scan(DeadLinkTarget::GoneFromEmptyFolder, SeenOn::ItsVolume).await,
        (false, Vec::new(), true)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn movie_title_scan_keeps_a_dead_link_whose_volume_is_not_mounted() {
    for target in [
        DeadLinkTarget::GoneFromPopulatedFolder,
        DeadLinkTarget::GoneFromEmptyFolder,
        DeadLinkTarget::MissingMountPoint,
    ] {
        assert_eq!(
            movie_dead_link_scan(target, SeenOn::AnotherVolume).await,
            (true, vec!["indexer-a".to_string()], true)
        );
    }
}

#[cfg(unix)]
#[tokio::test]
async fn movie_title_scan_keeps_a_dead_link_never_seen_alive() {
    assert_eq!(
        movie_dead_link_scan(DeadLinkTarget::GoneFromPopulatedFolder, SeenOn::Never).await,
        (true, vec!["indexer-a".to_string()], true)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn movie_title_scan_keeps_a_dead_link_behind_a_dead_folder_link() {
    assert_eq!(
        movie_dead_link_scan(DeadLinkTarget::BehindDeadFolderLink, SeenOn::ItsVolume).await,
        (true, vec!["indexer-a".to_string()], true)
    );
}

/// A volume mounted again under another number leaves every recorded token
/// stale. A dead link there is judged by the number the volume carries now,
/// read from one live file of the same title recorded on the old number, and
/// every record on the old number takes the new one.
#[cfg(unix)]
#[tokio::test]
async fn movie_title_scan_judges_a_dead_link_on_a_renumbered_volume_by_its_new_number() {
    // Either file may be judged first.
    for live_first in [false, true] {
        renumbered_volume_scan(live_first).await;
    }
}

#[cfg(unix)]
async fn renumbered_volume_scan(live_first: bool) {
    let library = tempfile::tempdir().expect("library tempdir");
    let outside = tempfile::tempdir().expect("outside tempdir");
    let title_folder = library.path().join("Example Film Alpha (2026)");
    std::fs::create_dir_all(&title_folder).expect("create movie folder");
    let seeding = outside.path().join("Seeding");
    std::fs::create_dir_all(&seeding).expect("create seeding folder");
    std::fs::write(seeding.join("Example.Film.Alpha.2026.2160p.mkv"), b"uhd").unwrap();
    let dead = title_folder.join("Example Film Alpha (2026) - 1080p.mkv");
    std::os::unix::fs::symlink(seeding.join("Example.Film.Alpha.2026.1080p.mkv"), &dead).unwrap();
    let live = title_folder.join("Example Film Alpha (2026) - 2160p.mkv");
    std::os::unix::fs::symlink(seeding.join("Example.Film.Alpha.2026.2160p.mkv"), &live).unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            library.path().to_string_lossy().as_ref(),
        )
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile movie root");
    let title =
        create_movie_title_with_folder(&app, &user, "Example Film Alpha", &title_folder).await;
    let mut files = vec![(&dead, "1080p"), (&live, "2160p")];
    if live_first {
        files.reverse();
    }
    let mut ids = Vec::new();
    for (path, quality) in files {
        ids.push(
            app.services
                .library
                .media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: path.to_string_lossy().to_string(),
                    size_bytes: 3,
                    quality_label: Some(quality.to_string()),
                    ..Default::default()
                })
                .await
                .expect("seed movie media file"),
        );
    }
    let old_number = "u:fixture-old-number".to_owned();
    app.services
        .library
        .media_files
        .record_media_file_link_volumes(
            &ids.iter()
                .map(|id| (id.clone(), old_number.clone()))
                .collect::<Vec<_>>(),
        )
        .await
        .unwrap();
    if live_first {
        ids.reverse();
    }

    app.scan_title_library(&user, &title.id)
        .await
        .expect("movie title scan should succeed");

    let left: Vec<String> = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
        .into_iter()
        .map(|file| file.id)
        .collect();
    assert_eq!(left, vec![ids[1].clone()], "the dead link is retired");
    assert!(
        std::fs::symlink_metadata(&dead)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    let now = seen_on_token(SeenOn::ItsVolume, outside.path()).await;
    let recorded = app
        .services
        .library
        .media_files
        .media_file_link_volumes(std::slice::from_ref(&ids[1]))
        .await
        .unwrap();
    assert_eq!(recorded.get(&ids[1]).cloned(), now);
}

/// A scan records the volume a tracked file is on when it sees it alive.
#[cfg(unix)]
#[tokio::test]
async fn movie_title_scan_records_the_volume_a_tracked_file_is_seen_on() {
    let library = tempfile::tempdir().expect("library tempdir");
    let title_folder = library.path().join("Example Film Alpha (2026)");
    std::fs::create_dir_all(&title_folder).expect("create movie folder");
    let file = title_folder.join("Example Film Alpha (2026) - 1080p.mkv");
    std::fs::write(&file, b"film").expect("write movie file");
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            library.path().to_string_lossy().as_ref(),
        )
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile movie root");
    let title =
        create_movie_title_with_folder(&app, &user, "Example Film Alpha", &title_folder).await;
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file.to_string_lossy().to_string(),
            size_bytes: 4,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed movie media file");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("movie title scan should succeed");

    let recorded = app
        .services
        .library
        .media_files
        .media_file_link_volumes(std::slice::from_ref(&file_id))
        .await
        .expect("read volumes");
    assert_eq!(
        recorded.get(&file_id).cloned(),
        seen_on_token(SeenOn::ItsVolume, library.path()).await
    );
}

/// Scan a series whose real title folder holds a linked season folder that
/// can no longer be followed, with a tracked episode file inside it. The
/// season's target sits in an empty folder (an unmounted volume) or in a
/// folder with entries. Returns whether the record survived.
#[cfg(unix)]
async fn series_dead_season_link_scan(target_tree_populated: bool, seen: SeenOn) -> bool {
    let library = tempfile::tempdir().expect("library tempdir");
    let outside = tempfile::tempdir().expect("outside tempdir");
    let show = library.path().join("Fixture Show");
    std::fs::create_dir_all(show.join("Season 01")).expect("create season");
    std::fs::write(show.join("Season 01/Fixture.Show.S01E01.mkv"), b"one").expect("write");
    let mount = outside.path().join("mount");
    std::fs::create_dir_all(&mount).expect("create mount point");
    if target_tree_populated {
        std::fs::write(mount.join("Other.Release.mkv"), b"other").expect("write neighbour");
    }
    std::os::unix::fs::symlink(mount.join("Fixture Show/Season 02"), show.join("Season 02"))
        .expect("link season");
    let tracked = show.join("Season 02/Fixture.Show.S02E01.mkv");
    let seen_on = seen_on_token(seen, outside.path()).await;

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            library.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[show
            .join("Season 01/Fixture.Show.S01E01.mkv")
            .as_path()]))
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Fixture Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, show.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: tracked.to_string_lossy().to_string(),
            size_bytes: 3,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed episode file");
    if let Some(volume) = seen_on {
        app.services
            .library
            .media_files
            .record_media_file_link_volumes(&[(file_id, volume)])
            .await
            .expect("seed the volume the file was seen on");
    }

    app.scan_title_library(&user, &title.id)
        .await
        .expect("series title scan should succeed");

    let kept = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
        .iter()
        .any(|file| file.file_path == tracked.to_string_lossy());
    assert!(
        std::fs::symlink_metadata(show.join("Season 02"))
            .unwrap()
            .file_type()
            .is_symlink(),
        "the season link stays as it is"
    );
    kept
}

#[cfg(unix)]
#[tokio::test]
async fn series_title_scan_keeps_records_under_a_linked_season_of_an_unavailable_tree() {
    assert!(series_dead_season_link_scan(false, SeenOn::AnotherVolume).await);
    assert!(series_dead_season_link_scan(true, SeenOn::AnotherVolume).await);
    assert!(series_dead_season_link_scan(true, SeenOn::Never).await);
}

#[cfg(unix)]
#[tokio::test]
async fn series_title_scan_retires_a_record_under_a_linked_season_gone_from_its_volume() {
    assert!(!series_dead_season_link_scan(true, SeenOn::ItsVolume).await);
    assert!(!series_dead_season_link_scan(false, SeenOn::ItsVolume).await);
}

#[tokio::test]
async fn movie_title_scan_multiple_files_picks_initial_primary_and_marks_rest_additional() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Primary Choice (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    // Both files sit inside the built-in default (1080p) profile's tiers so
    // the pick exercises relative scoring rather than quality gating.
    let small_path = title_dir.join("Primary.Choice.2026.720p.WEB-DL.mkv");
    let large_path = title_dir.join("Primary.Choice.2026.1080p.WEB-DL.mkv");
    std::fs::write(&small_path, vec![0_u8; 128]).expect("write smaller movie file");
    std::fs::write(&large_path, vec![0_u8; 512]).expect("write larger movie file");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[small_path.as_path(), large_path.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Primary Choice", title_dir.as_path()).await;

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 2);
    assert_eq!(
        files.iter().filter(|file| file.role.is_primary()).count(),
        1
    );
    assert_eq!(
        media_file_role_for_path(&files, large_path.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        media_file_role_for_path(&files, small_path.as_path()),
        MediaFileRole::Additional
    );
}

/// A transcode kept beside its original (`<name>.enc.mkv`) is a media file
/// like any other: a scan records each file once, and a second scan adds no
/// row and leaves none behind.
#[tokio::test]
async fn movie_title_scan_records_a_kept_transcode_once_beside_its_original() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Kept Encode (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let original = title_dir.join("Kept.Encode.2026.1080p.WEB-DL.mkv");
    let transcode = title_dir.join("Kept.Encode.2026.1080p.WEB-DL.enc.mkv");
    std::fs::write(&original, vec![0_u8; 512]).expect("write original");
    std::fs::write(&transcode, vec![0_u8; 256]).expect("write transcode");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[original.as_path(), transcode.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Kept Encode", title_dir.as_path()).await;

    let list = || async {
        let mut files = app
            .services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files");
        files.sort_by(|a, b| a.file_path.cmp(&b.file_path));
        files
    };
    app.scan_title_library(&user, &title.id)
        .await
        .expect("first scan");
    let first = list().await;
    let mut paths: Vec<_> = first
        .iter()
        .map(|file| PathBuf::from(&file.file_path))
        .collect();
    paths.sort();
    let mut expected = vec![original.clone(), transcode.clone()];
    expected.sort();
    assert_eq!(
        paths, expected,
        "both files recorded, the transcode as a media file"
    );

    app.scan_title_library(&user, &title.id)
        .await
        .expect("second scan");
    let second = list().await;
    assert_eq!(
        second
            .iter()
            .map(|file| (&file.id, &file.file_path))
            .collect::<Vec<_>>(),
        first
            .iter()
            .map(|file| (&file.id, &file.file_path))
            .collect::<Vec<_>>(),
        "no duplicate and no orphan"
    );
}

#[tokio::test]
async fn movie_title_scan_backfills_stale_mtime_signature_then_skips_current_signature() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Signature Backfill (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let movie_path = title_dir.join("Signature.Backfill.2026.1080p.WEB-DL.mkv");
    std::fs::write(&movie_path, b"stable media bytes").expect("write movie file");

    let (base_app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let analyzer = Arc::new(CountingValidMediaAnalyzer::default());
    let app = base_app.with_test_overrides(|builder| builder.with_media_analyzer(analyzer.clone()));
    let title =
        create_movie_title_with_folder(&app, &user, "Signature Backfill", title_dir.as_path())
            .await;
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: movie_path.to_string_lossy().to_string(),
            size_bytes: 18,
            role: MediaFileRole::Primary,
            source_signature_scheme: Some(current_media_source_signature_scheme().to_string()),
            source_signature_value: Some("stale".to_string()),
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed legacy media file");
    app.services
        .library
        .media_files
        .update_media_file_analysis(&file_id, test_valid_media_analysis())
        .await
        .expect("mark seeded file analyzed");

    app.scan_title_library_with_discovered_files(
        &user,
        title.clone(),
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("scan stale signature file");
    assert_eq!(
        analyzer.analyze_calls(),
        1,
        "stale source signature should force one MediaInfo re-analysis"
    );
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after backfill");
    let file = files
        .iter()
        .find(|file| file.file_path == movie_path.to_string_lossy())
        .expect("media file exists after backfill");
    assert_eq!(
        file.source_signature_scheme.as_deref(),
        Some(current_media_source_signature_scheme())
    );
    assert!(
        file.source_signature_value
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty()),
        "backfilled signature value should be stored"
    );

    app.scan_title_library_with_discovered_files(
        &user,
        title,
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("scan current signature file");
    assert_eq!(
        analyzer.analyze_calls(),
        1,
        "current mtime source signature should skip MediaInfo"
    );
}

#[tokio::test]
async fn movie_title_scan_backfills_missing_source_signature_without_media_info() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Signature Missing (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let movie_path = title_dir.join("Signature.Missing.2026.1080p.WEB-DL.mkv");
    std::fs::write(&movie_path, b"stable media bytes").expect("write movie file");

    let (base_app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let analyzer = Arc::new(CountingValidMediaAnalyzer::default());
    let app = base_app.with_test_overrides(|builder| builder.with_media_analyzer(analyzer.clone()));
    let title =
        create_movie_title_with_folder(&app, &user, "Signature Missing", title_dir.as_path()).await;
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: movie_path.to_string_lossy().to_string(),
            size_bytes: 18,
            role: MediaFileRole::Primary,
            source_signature_scheme: None,
            source_signature_value: None,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed media file without source signature");
    app.services
        .library
        .media_files
        .update_media_file_analysis(&file_id, test_valid_media_analysis())
        .await
        .expect("mark seeded file analyzed");

    app.scan_title_library_with_discovered_files(
        &user,
        title.clone(),
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("scan missing signature file");

    assert_eq!(
        analyzer.analyze_calls(),
        0,
        "missing source signature should be backfilled without rerunning MediaInfo"
    );
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after backfill");
    let file = files
        .iter()
        .find(|file| file.file_path == movie_path.to_string_lossy())
        .expect("media file exists after backfill");
    assert_eq!(
        file.source_signature_scheme.as_deref(),
        Some(current_media_source_signature_scheme())
    );
    assert!(
        file.source_signature_value
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty()),
        "backfilled signature value should be stored"
    );
}

/// An analyzer that reports the same analysis for every file.
struct FixedMediaAnalyzer(MediaFileAnalysis);

#[async_trait]
impl MediaAnalyzer for FixedMediaAnalyzer {
    async fn analyze_file(&self, _path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        Ok(MediaAnalysisOutcome::Valid(Box::new(self.0.clone())))
    }
}

/// Rescans one seeded movie file whose size on disk differs from its row,
/// with the analyzer reporting `rescanned`, and returns the row afterwards.
async fn rescan_resized_movie_file(
    name: &str,
    seeded_size_bytes: i64,
    seeded: MediaFileAnalysis,
    rescanned: MediaFileAnalysis,
) -> TitleMediaFile {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join(format!("{name} (2026)"));
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let movie_path = title_dir.join(format!("{name}.2026.1080p.BluRay.mkv"));
    std::fs::write(&movie_path, b"smaller media bytes").expect("write movie file");

    let (base_app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let app = base_app.with_test_overrides(|builder| {
        builder.with_media_analyzer(Arc::new(FixedMediaAnalyzer(rescanned)))
    });
    let title = create_movie_title_with_folder(&app, &user, name, title_dir.as_path()).await;
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: movie_path.to_string_lossy().to_string(),
            size_bytes: seeded_size_bytes,
            role: MediaFileRole::Primary,
            source_signature_scheme: Some(current_media_source_signature_scheme().to_string()),
            source_signature_value: Some("before-encode".to_string()),
            quality_label: Some("1080p".to_string()),
            release_group: Some("SYNTH".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed media file");
    app.services
        .library
        .media_files
        .update_media_file_analysis(&file_id, seeded)
        .await
        .expect("mark seeded file analyzed");

    app.scan_title_library_with_discovered_files(
        &user,
        title,
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("rescan resized file");
    app.services
        .library
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("read rescanned file")
        .expect("rescanned file exists")
}

#[tokio::test]
async fn a_file_reencoded_in_place_keeps_the_row_it_replaced_as_its_source() {
    let with_codec = |codec, duration| MediaFileAnalysis {
        video_codec: Some(codec),
        duration_seconds: Some(duration),
        ..test_valid_media_analysis()
    };

    let encoded = rescan_resized_movie_file(
        "Encoded In Place",
        4_000,
        with_codec(VideoCodec::H264, 5_400),
        with_codec(VideoCodec::H265, 5_401),
    )
    .await;
    assert_eq!(encoded.size_bytes, 19);
    assert_eq!(
        encoded.video_codec,
        Some(VideoCodec::H265),
        "the new analysis is published"
    );
    let source = encoded
        .source
        .as_deref()
        .expect("the old row is the source");
    assert_eq!(source.kind, crate::MediaFileSourceKind::ExternalEncode);
    assert_eq!(source.size_bytes, 4_000);
    assert_eq!(source.release_group.as_deref(), Some("SYNTH"));
    assert_eq!(
        source
            .analysis
            .as_ref()
            .and_then(|analysis| analysis.video_codec),
        Some(VideoCodec::H264)
    );

    // A different cut of the film is a replacement, not an encode.
    let replaced = rescan_resized_movie_file(
        "Replaced In Place",
        4_000,
        with_codec(VideoCodec::H264, 5_400),
        with_codec(VideoCodec::H265, 7_200),
    )
    .await;
    assert!(replaced.source.is_none());

    // Same codec at a new size is a replacement too.
    let same_codec = rescan_resized_movie_file(
        "Same Codec In Place",
        4_000,
        with_codec(VideoCodec::H264, 5_400),
        with_codec(VideoCodec::H264, 5_400),
    )
    .await;
    assert!(same_codec.source.is_none());
}

#[tokio::test]
async fn a_better_replacement_in_place_is_judged_as_itself() {
    let picture = |codec, width, height, bitrate| MediaFileAnalysis {
        video_codec: Some(codec),
        video_width: Some(width),
        video_height: Some(height),
        video_bitrate_kbps: bitrate,
        duration_seconds: Some(5_400),
        ..test_valid_media_analysis()
    };

    // A smaller re-encode at a lower bitrate is an encode.
    let smaller = rescan_resized_movie_file(
        "Smaller Encode",
        4_000,
        picture(VideoCodec::H264, 1920, 1080, Some(8_000)),
        picture(VideoCodec::H265, 1920, 1080, Some(3_000)),
    )
    .await;
    assert_eq!(
        smaller.source.as_deref().map(|source| source.size_bytes),
        Some(4_000)
    );

    // A larger picture is a different release.
    let sharper = rescan_resized_movie_file(
        "Sharper Release",
        4_000,
        picture(VideoCodec::H264, 1920, 1080, Some(8_000)),
        picture(VideoCodec::H265, 3840, 2160, Some(6_000)),
    )
    .await;
    assert!(sharper.source.is_none());

    // A higher video bitrate is a different release.
    let richer = rescan_resized_movie_file(
        "Richer Release",
        4_000,
        picture(VideoCodec::H264, 1920, 1080, Some(8_000)),
        picture(VideoCodec::H265, 1920, 1080, Some(12_000)),
    )
    .await;
    assert!(richer.source.is_none());

    // With a bitrate unknown, a file that grew is a different release. The
    // file on disk is 19 bytes, larger than the 10 the row held.
    let grown = rescan_resized_movie_file(
        "Grown Release",
        10,
        picture(VideoCodec::H264, 1920, 1080, None),
        picture(VideoCodec::H265, 1920, 1080, Some(3_000)),
    )
    .await;
    assert_eq!(grown.size_bytes, 19);
    assert!(grown.source.is_none());

    // With a bitrate unknown, a file that shrank is still an encode.
    let shrunk = rescan_resized_movie_file(
        "Shrunk Encode",
        4_000,
        picture(VideoCodec::H264, 1920, 1080, None),
        picture(VideoCodec::H265, 1920, 1080, None),
    )
    .await;
    assert!(shrunk.source.is_some());
}

/// Asserts the movie still has no Primary file: the missing search keys on a
/// Primary file, so such a movie stays missing.
fn assert_movie_has_no_primary(files: &[TitleMediaFile], context: &str) {
    assert!(
        files.iter().all(|file| file.role.is_additional()),
        "{context}: an Additional-only movie stays Additional-only and missing"
    );
}

/// Every scan mode keeps an Additional-only movie Additional, including the
/// one-off title scan and the scoped one-off scan that a recycle-bin restore
/// and a pending-import attach run over the files they bring in.
#[tokio::test]
async fn movie_scans_never_promote_an_additional_only_movie() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Additional Only (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let additional_path = title_dir.join("Additional.Only.2026.1080p.WEB-DL.mkv");
    std::fs::write(&additional_path, vec![0_u8; 256]).expect("write additional movie file");
    let restored_cut_path = title_dir.join("Additional.Only.2026.Directors.Cut.1080p.BluRay.mkv");
    std::fs::write(&restored_cut_path, vec![0_u8; 512]).expect("write restored cut");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[additional_path.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Additional Only", title_dir.as_path()).await;
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: additional_path.to_string_lossy().to_string(),
            size_bytes: 256,
            role: MediaFileRole::Additional,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed additional file");

    app.scan_library(&user, MediaFacet::Movie)
        .await
        .expect("scan movie library");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after library scan");
    assert_eq!(
        media_file_role_for_path(&files, additional_path.as_path()),
        MediaFileRole::Additional
    );

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after title scan");
    assert_movie_has_no_primary(&files, "one-off title scan");

    // A pending-import attach or restore that brings the stored file back in.
    app.scan_title_library_with_discovered_files(
        &user,
        title.clone(),
        build_test_library_files(&[additional_path.as_path()]),
    )
    .await
    .expect("scoped scan of the stored file");
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after scoped scan");
    assert_movie_has_no_primary(&files, "scoped scan of the stored file");

    // A restore of a different file, itself an alternate cut.
    app.scan_title_library_with_discovered_files(
        &user,
        title.clone(),
        build_test_library_files(&[restored_cut_path.as_path()]),
    )
    .await
    .expect("scoped scan of a restored file");
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after restore scan");
    assert_eq!(files.len(), 2);
    assert_movie_has_no_primary(&files, "scoped scan of a restored file");
}

/// Scans a new movie folder holding `names` (each file `size` bytes, in
/// order) and returns each file's role, in the same order.
async fn movie_title_scan_roles_for_new_folder(
    title_name: &str,
    names: &[(&str, usize)],
) -> Vec<MediaFileRole> {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join(format!("{title_name} (2026)"));
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let paths = names
        .iter()
        .map(|(name, size)| {
            let path = title_dir.join(name);
            std::fs::write(&path, vec![0_u8; *size]).expect("write movie file");
            path
        })
        .collect::<Vec<_>>();
    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&paths.iter().map(PathBuf::as_path).collect::<Vec<_>>()),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title = create_movie_title_with_folder(&app, &user, title_name, title_dir.as_path()).await;

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), paths.len());
    paths
        .iter()
        .map(|path| media_file_role_for_path(&files, path))
        .collect()
}

/// An alternate cut found on disk is never the folder's elected Primary, even
/// when it outranks the plain file on quality and size.
#[tokio::test]
async fn movie_title_scan_records_an_alternate_cut_additional_whatever_its_quality() {
    assert_eq!(
        movie_title_scan_roles_for_new_folder(
            "Harbor Echo",
            &[
                ("Harbor.Echo.2026.720p.WEB-DL.mkv", 128),
                ("Harbor.Echo.2026.Directors.Cut.1080p.BluRay.mkv", 1024),
            ],
        )
        .await,
        vec![MediaFileRole::Primary, MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn movie_title_scan_records_an_alternate_ending_additional_beside_the_ordinary_file() {
    assert_eq!(
        movie_title_scan_roles_for_new_folder(
            "Harbor Echo",
            &[
                ("Harbor.Echo.2026.Alternate.Ending.1080p.BluRay.mkv", 1024),
                ("Harbor.Echo.2026.720p.WEB-DL.mkv", 128),
            ],
        )
        .await,
        vec![MediaFileRole::Additional, MediaFileRole::Primary]
    );
}

#[tokio::test]
async fn movie_title_scan_elects_nobody_when_every_file_is_an_alternate_cut() {
    assert_eq!(
        movie_title_scan_roles_for_new_folder(
            "Harbor Echo",
            &[("Harbor.Echo.2026.Extended.Cut.1080p.BluRay.mkv", 512)],
        )
        .await,
        vec![MediaFileRole::Additional]
    );
}

/// Theatrical, IMAX and open-matte releases are ordinary releases of the
/// film, so the folder's election treats them like any other file.
#[tokio::test]
async fn movie_title_scan_elects_theatrical_and_framing_editions_normally() {
    for name in [
        "Harbor.Echo.2026.Theatrical.1080p.BluRay.mkv",
        "Harbor.Echo.2026.IMAX.1080p.BluRay.mkv",
        "Harbor.Echo.2026.Open.Matte.1080p.BluRay.mkv",
    ] {
        assert_eq!(
            movie_title_scan_roles_for_new_folder("Harbor Echo", &[(name, 512)]).await,
            vec![MediaFileRole::Primary],
            "{name}"
        );
    }
}

/// Scans a new "Harbor Echo" folder holding `names` while the movie has a
/// wanted row, and returns that row's status afterwards.
async fn movie_wanted_status_after_scanning(names: &[&str]) -> AcquisitionScopeStatus {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Harbor Echo (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let paths = names
        .iter()
        .map(|name| {
            let path = title_dir.join(name);
            std::fs::write(&path, vec![0_u8; 256]).expect("write movie file");
            path
        })
        .collect::<Vec<_>>();
    let (mut app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&paths.iter().map(PathBuf::as_path).collect::<Vec<_>>()),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    app.services.workflow.acquisition_scope_states = wanted_items.clone();
    let title =
        create_movie_title_with_folder(&app, &user, "Harbor Echo", title_dir.as_path()).await;
    let now = chrono::Utc::now().to_rfc3339();
    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: now.clone(),
            updated_at: now,
        })
        .await
        .expect("seed wanted row");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    wanted_items
        .get_acquisition_scope_state_for_title(&title.id, None)
        .await
        .expect("read wanted row")
        .expect("wanted row kept")
        .status
}

/// A movie whose only file is an alternate cut is still missing its Primary,
/// so the scan leaves its wanted row open for the release parked for it.
#[tokio::test]
async fn movie_scan_leaves_the_wanted_row_open_when_only_an_alternate_cut_is_found() {
    assert_eq!(
        movie_wanted_status_after_scanning(&["Harbor.Echo.2026.Extended.Cut.1080p.BluRay.mkv"])
            .await,
        AcquisitionScopeStatus::Wanted
    );
}

#[tokio::test]
async fn movie_scan_completes_the_wanted_row_when_a_primary_is_found() {
    for names in [
        &["Harbor.Echo.2026.1080p.WEB-DL.mkv"][..],
        &[
            "Harbor.Echo.2026.Extended.Cut.1080p.BluRay.mkv",
            "Harbor.Echo.2026.1080p.WEB-DL.mkv",
        ][..],
        &[
            "Harbor.Echo.2026.1080p.WEB-DL.mkv",
            "Harbor.Echo.2026.Extended.Cut.1080p.BluRay.mkv",
        ][..],
    ] {
        assert_eq!(
            movie_wanted_status_after_scanning(names).await,
            AcquisitionScopeStatus::Completed,
            "{names:?}"
        );
    }
}

#[tokio::test]
async fn movie_title_scan_reads_an_edition_word_in_the_title_as_title() {
    assert_eq!(
        movie_title_scan_roles_for_new_folder(
            "The Extended Redux",
            &[("The.Extended.Redux.2026.1080p.WEB-DL.mkv", 256)],
        )
        .await,
        vec![MediaFileRole::Primary]
    );
}

/// Stored roles are the operator's: an alternate cut already recorded Primary
/// stays Primary, and a plain file already recorded Additional stays so.
#[tokio::test]
async fn movie_title_scan_leaves_stored_roles_of_alternate_cuts_alone() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Stored Cut (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let cut_path = title_dir.join("Stored.Cut.2026.Directors.Cut.1080p.BluRay.mkv");
    let plain_path = title_dir.join("Stored.Cut.2026.1080p.BluRay.mkv");
    std::fs::write(&cut_path, vec![0_u8; 256]).expect("write cut");
    std::fs::write(&plain_path, vec![0_u8; 256]).expect("write plain file");
    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[cut_path.as_path(), plain_path.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Stored Cut", title_dir.as_path()).await;
    for (path, role) in [
        (&cut_path, MediaFileRole::Primary),
        (&plain_path, MediaFileRole::Additional),
    ] {
        app.services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 256,
                role,
                quality_label: Some("1080p".to_string()),
                ..Default::default()
            })
            .await
            .expect("seed stored file");
    }

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(
        media_file_role_for_path(&files, cut_path.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        media_file_role_for_path(&files, plain_path.as_path()),
        MediaFileRole::Additional
    );
}

#[tokio::test]
async fn series_title_scan_imports_episode_file_as_primary() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Fresh Show (2026)");
    std::fs::create_dir(&title_dir).expect("create series folder");
    let episode_path = title_dir.join("Fresh Show - 1x01 - Pilot WEBDL-1080p.mkv");
    std::fs::write(&episode_path, vec![0_u8; 128]).expect("write episode file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[episode_path.as_path()]))
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items,
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Fresh Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    app.services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: Some("2026-01-01".to_string()),
            duration_seconds: Some(420),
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
            created_at: Utc::now(),
        })
        .await
        .expect("create episode");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan series title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 1);
    assert_eq!(
        media_file_role_for_path(&files, episode_path.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        files[0].release_listing_json, None,
        "a scanned file has no grab behind it"
    );
}

#[tokio::test]
async fn series_title_scan_reopens_coverage_only_for_monitored_episodes_whose_files_were_lost() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Lost Reel (2026)");
    std::fs::create_dir(&title_dir).expect("create series folder");
    let episode_paths = [
        title_dir.join("Lost Reel - 1x01 - First WEBDL-1080p.mkv"),
        title_dir.join("Lost Reel - 1x02 - Second WEBDL-1080p.mkv"),
        title_dir.join("Lost Reel - 1x03 - Third WEBDL-1080p.mkv"),
    ];
    for path in &episode_paths {
        std::fs::write(path, vec![0_u8; 128]).expect("write episode file");
    }

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(
            &episode_paths
                .iter()
                .map(PathBuf::as_path)
                .collect::<Vec<_>>(),
        ))
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner.clone(),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::new());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Lost Reel".into(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("3".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    // Episode 1 is monitored and loses its file, episode 2 is unmonitored and
    // loses its file, episode 3 is monitored and keeps its file.
    let mut episode_ids = Vec::new();
    for (number, monitored) in [(1, true), (2, false), (3, true)] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(number.to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some(format!("S01E0{number}")),
                title: None,
                air_date: Some("2026-01-01".to_string()),
                duration_seconds: Some(420),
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
                monitored,
                created_at: Utc::now(),
            })
            .await
            .expect("create episode");
        episode_ids.push(episode.id);
    }

    app.scan_title_library(&user, &title.id)
        .await
        .expect("initial series scan");
    assert_eq!(
        app.services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files")
            .len(),
        3
    );
    let scope_keys = episode_ids
        .iter()
        .map(|episode_id| format!("episode:{episode_id}"))
        .collect::<Vec<_>>();
    for scope_key in &scope_keys {
        coverage
            .record_coverage(scope_key, "series", "indexer-a", "fp")
            .await
            .expect("seed coverage");
    }

    std::fs::remove_file(&episode_paths[0]).expect("remove first episode externally");
    std::fs::remove_file(&episode_paths[1]).expect("remove second episode externally");
    library_scanner
        .set_library_files(build_test_library_files(&[episode_paths[2].as_path()]))
        .await;
    app.scan_title_library(&user, &title.id)
        .await
        .expect("rescan series title");

    assert_eq!(
        app.services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files")
            .len(),
        1,
        "the two lost files are retired"
    );
    assert!(
        coverage.indexers_for_scope(&scope_keys[0]).await.is_empty(),
        "a monitored episode that lost its file is searchable again"
    );
    assert_eq!(
        coverage.indexers_for_scope(&scope_keys[1]).await,
        vec!["indexer-a".to_string()],
        "an unmonitored episode keeps its receipts"
    );
    assert_eq!(
        coverage.indexers_for_scope(&scope_keys[2]).await,
        vec!["indexer-a".to_string()],
        "an episode whose file is still there keeps its receipts"
    );
}

#[tokio::test]
async fn series_title_scan_isolates_one_files_analysis_failure_from_the_rest_of_the_title() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Fresh Show (2026)");
    std::fs::create_dir(&title_dir).expect("create series folder");
    let failing_path = title_dir.join("Fresh Show - 1x01 - Pilot WEBDL-1080p.mkv");
    let healthy_path = title_dir.join("Fresh Show - 1x02 - Second WEBDL-1080p.mkv");
    std::fs::write(&failing_path, vec![0_u8; 128]).expect("write first episode file");
    std::fs::write(&healthy_path, vec![0_u8; 128]).expect("write second episode file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[
            failing_path.as_path(),
            healthy_path.as_path(),
        ]))
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (base_app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items,
        Arc::new(EmptySearchMetadataGateway),
    );
    let analyzer = FailingPathMediaAnalyzer::new(failing_path.clone());
    let app = base_app
        .with_test_overrides(|builder| builder.with_media_analyzer(Arc::new(analyzer.clone())));
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Fresh Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    for (number, label, name) in [("1", "S01E01", "Pilot"), ("2", "S01E02", "Second")] {
        app.services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(number.to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some(label.to_string()),
                title: Some(name.to_string()),
                air_date: Some("2026-01-01".to_string()),
                duration_seconds: Some(420),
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
                created_at: Utc::now(),
            })
            .await
            .expect("create episode");
    }

    // The walk must succeed even though one file's analysis failed.
    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan series title");

    assert_eq!(analyzer.analyze_calls(), 2);
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(
        files.len(),
        2,
        "both files stay catalogued when one file's analysis fails"
    );
    let failed = files
        .iter()
        .find(|file| file.file_path == failing_path.to_string_lossy())
        .expect("failed file is catalogued");
    assert_eq!(failed.scan_status, crate::MediaFileScanStatus::ScanFailed);
    let healthy = files
        .iter()
        .find(|file| file.file_path == healthy_path.to_string_lossy())
        .expect("healthy file is catalogued");
    assert_ne!(healthy.scan_status, crate::MediaFileScanStatus::ScanFailed);
}

#[tokio::test]
async fn series_library_scan_marks_duplicate_episode_files_as_additional() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Fresh Show (2026)");
    std::fs::create_dir(&title_dir).expect("create series folder");
    let small_episode_path = title_dir.join("Fresh Show - 1x01 - Pilot WEBDL-720p.mkv");
    let large_episode_path = title_dir.join("Fresh Show - 1x01 - Pilot WEBDL-1080p.mkv");
    std::fs::write(&small_episode_path, vec![0_u8; 128]).expect("write smaller episode file");
    std::fs::write(&large_episode_path, vec![0_u8; 512]).expect("write larger episode file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[
            small_episode_path.as_path(),
            large_episode_path.as_path(),
        ]))
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items,
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Fresh Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    app.services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: Some("2026-01-01".to_string()),
            duration_seconds: Some(420),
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
            created_at: Utc::now(),
        })
        .await
        .expect("create episode");

    app.scan_library(&user, MediaFacet::Series)
        .await
        .expect("scan series library");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 2);
    assert_eq!(
        files.iter().filter(|file| file.role.is_primary()).count(),
        1
    );
    assert_eq!(
        media_file_role_for_path(&files, large_episode_path.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        media_file_role_for_path(&files, small_episode_path.as_path()),
        MediaFileRole::Additional
    );
}

/// Neither a library scan nor a one-off title scan makes an episode's stored
/// Additional file Primary.
#[tokio::test]
async fn series_scans_never_promote_an_additional_only_episode_file() {
    assert_eq!(
        series_scan_roles_of_an_additional_only_episode(false).await,
        (MediaFileRole::Additional, MediaFileRole::Additional)
    );
}

/// The linked episode of a series movie keeps its Additional file too.
#[tokio::test]
async fn series_title_scan_leaves_a_series_movie_episode_additional_only() {
    assert_eq!(
        series_scan_roles_of_an_additional_only_episode(true).await,
        (MediaFileRole::Additional, MediaFileRole::Additional)
    );
}

/// A series with one regular episode (1x01) and a series movie, "Lantern
/// Vale Feature" (2026), linked to its special S00E01, whose folder holds
/// the given files. Nothing has been scanned yet.
struct LanternValeSeries {
    _tempdir: tempfile::TempDir,
    app: AppUseCase,
    user: User,
    title: Title,
    library_scanner: Arc<MutableLibraryScanner>,
    paths: Vec<PathBuf>,
    /// The special the series movie is linked to, then the regular episode.
    episode_ids: Vec<String>,
}

impl LanternValeSeries {
    async fn roles(&self) -> Vec<MediaFileRole> {
        let files = self
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title.id)
            .await
            .expect("list media files");
        self.paths
            .iter()
            .map(|path| media_file_role_for_path(&files, path))
            .collect()
    }

    /// Whether any file is Primary for `episode_id`.
    async fn episode_has_primary(&self, episode_id: &str) -> bool {
        self.app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title.id)
            .await
            .expect("list media files")
            .iter()
            .any(|file| file.episode_id.as_deref() == Some(episode_id) && file.role.is_primary())
    }

    /// Takes the file at `index` out of the folder and the catalog, as a
    /// file that vanished or was deleted without any promotion running.
    async fn remove_file(&mut self, index: usize) {
        let path = self.paths.remove(index);
        let file_id = self
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title.id)
            .await
            .expect("list media files")
            .into_iter()
            .find(|file| file.file_path == path.to_string_lossy())
            .expect("file to remove")
            .id;
        self.app
            .services
            .library
            .media_files
            .delete_media_file(&file_id)
            .await
            .expect("remove catalog row");
        std::fs::remove_file(&path).expect("remove file from disk");
        self.publish_files().await;
    }

    /// Writes a new file named `name` into the series folder, where the next
    /// scan finds it.
    async fn add_file(&mut self, name: &str, size: usize) {
        let path = self.paths[0].parent().expect("series folder").join(name);
        std::fs::write(&path, vec![0_u8; size]).expect("write file");
        self.paths.push(path);
        self.publish_files().await;
    }

    async fn publish_files(&self) {
        self.library_scanner
            .set_library_files(build_test_library_files(
                &self.paths.iter().map(PathBuf::as_path).collect::<Vec<_>>(),
            ))
            .await;
    }
}

async fn lantern_vale_series(names: &[(&str, usize)]) -> LanternValeSeries {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Lantern Vale (2026)");
    std::fs::create_dir(&title_dir).expect("create series folder");
    let paths = names
        .iter()
        .map(|(name, size)| {
            let path = title_dir.join(name);
            std::fs::write(&path, vec![0_u8; *size]).expect("write file");
            path
        })
        .collect::<Vec<_>>();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(
            &paths.iter().map(PathBuf::as_path).collect::<Vec<_>>(),
        ))
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner.clone(),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Lantern Vale".into(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let mut episode_ids = Vec::new();
    for (collection_type, season, name) in [
        (CollectionType::Specials, "0", "Feature"),
        (CollectionType::Season, "1", "Pilot"),
    ] {
        let collection = app
            .services
            .catalog
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type,
                collection_index: season.to_string(),
                label: Some(format!("Season {season}")),
                ordered_path: None,
                narrative_order: Some(season.to_string()),
                first_episode_number: Some("1".to_string()),
                last_episode_number: Some("1".to_string()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create collection");
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(collection.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some("1".to_string()),
                season_number: Some(season.to_string()),
                episode_label: Some(format!("S0{season}E01")),
                title: Some(name.to_string()),
                air_date: Some("2026-01-01".to_string()),
                duration_seconds: Some(420),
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
                created_at: Utc::now(),
            })
            .await
            .expect("create episode");
        episode_ids.push(episode.id);
    }
    let mut link =
        test_series_movie_link(&title.id, "Lantern Vale Feature", Some(2026), None, None);
    link.linked_episode_id = Some(episode_ids[0].clone());
    app.services
        .catalog
        .shows
        .upsert_series_movie_link(link)
        .await
        .expect("record series movie link");

    LanternValeSeries {
        _tempdir: tempdir,
        app,
        user,
        title,
        library_scanner,
        paths,
        episode_ids,
    }
}

/// Scans new files into the Lantern Vale series and returns each file's
/// role, in the order given.
async fn series_title_scan_roles_for_new_files(names: &[(&str, usize)]) -> Vec<MediaFileRole> {
    let series = lantern_vale_series(names).await;
    series
        .app
        .scan_title_library(&series.user, &series.title.id)
        .await
        .expect("scan series title");
    series.roles().await
}

/// Scans `name` into the Lantern Vale series while the series movie's linked
/// episode has a wanted row, and returns that row's status afterwards.
async fn series_movie_episode_wanted_status_after_scanning(name: &str) -> AcquisitionScopeStatus {
    let mut series = lantern_vale_series(&[(name, 256)]).await;
    let wanted_items = track_series_movie_episode_wanted_row(&mut series).await;
    series
        .app
        .scan_title_library(&series.user, &series.title.id)
        .await
        .expect("scan series title");
    series_movie_episode_wanted_status(&series, &wanted_items).await
}

/// Gives the series movie's linked episode a Wanted row that scans update.
async fn track_series_movie_episode_wanted_row(
    series: &mut LanternValeSeries,
) -> Arc<TrackingAcquisitionScopeStateRepo> {
    let wanted_items = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    series.app.services.workflow.acquisition_scope_states = wanted_items.clone();
    let episode_id = series.episode_ids[0].clone();
    let now = chrono::Utc::now().to_rfc3339();
    wanted_items
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: series.title.id.clone(),
            title_name: Some(series.title.name.clone()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(episode_id.clone()),
            collection_id: None,
            series_movie_link_id: None,
            season_number: Some("0".to_string()),
            episode_number: Some("1".to_string()),
            media_type: "episode".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: now.clone(),
            updated_at: now,
        })
        .await
        .expect("seed wanted row");
    wanted_items
}

async fn series_movie_episode_wanted_status(
    series: &LanternValeSeries,
    wanted_items: &TrackingAcquisitionScopeStateRepo,
) -> AcquisitionScopeStatus {
    wanted_items
        .get_acquisition_scope_state_for_title(&series.title.id, Some(&series.episode_ids[0]))
        .await
        .expect("read wanted row")
        .expect("wanted row kept")
        .status
}

/// The series movie's elected file is deleted and the losing file stays. A
/// later scan finds only the loser, which keeps its title role Primary but is
/// not promoted, so the episode has no Primary and must stay wanted for the
/// release parked for it.
#[tokio::test]
async fn series_title_scan_keeps_a_series_movie_episode_wanted_when_only_its_losing_file_remains() {
    let mut series =
        lantern_vale_series(&[(SERIES_MOVIE_FILES[0], 1024), (SERIES_MOVIE_FILES[1], 256)]).await;
    series
        .app
        .scan_title_library(&series.user, &series.title.id)
        .await
        .expect("first scan");
    assert_eq!(
        series.roles().await,
        vec![MediaFileRole::Primary, MediaFileRole::Additional],
        "the first scan elects the larger file"
    );
    series.remove_file(0).await;
    let wanted_items = track_series_movie_episode_wanted_row(&mut series).await;

    series
        .app
        .scan_title_library(&series.user, &series.title.id)
        .await
        .expect("rescan");

    assert!(
        !series.episode_has_primary(&series.episode_ids[0]).await,
        "the losing file is not promoted"
    );
    assert_eq!(
        series_movie_episode_wanted_status(&series, &wanted_items).await,
        AcquisitionScopeStatus::Wanted
    );
}

#[tokio::test]
async fn series_title_scan_leaves_a_series_movie_episode_wanted_when_only_an_alternate_cut_is_found()
 {
    assert_eq!(
        series_movie_episode_wanted_status_after_scanning(
            "Lantern Vale Feature (2026) Extended Cut Bluray-1080p.mkv"
        )
        .await,
        AcquisitionScopeStatus::Wanted
    );
    assert_eq!(
        series_movie_episode_wanted_status_after_scanning(
            "Lantern Vale Feature (2026) Bluray-1080p.mkv"
        )
        .await,
        AcquisitionScopeStatus::Completed
    );
}

/// Two files for one episode: the scan elects the larger, which then goes
/// away without a promotion, and the episode is scanned again in a library
/// scan (`full_scan`) or a one-off title scan. Returns the remaining file's
/// role for the episode and whether the episode has a Primary afterwards.
async fn episode_role_after_elected_file_goes(
    names: [&str; 2],
    episode_index: usize,
    full_scan: bool,
) -> (MediaFileRole, bool) {
    let mut series = lantern_vale_series(&[(names[0], 1024), (names[1], 256)]).await;
    series
        .app
        .scan_title_library(&series.user, &series.title.id)
        .await
        .expect("first scan");
    assert_eq!(
        series.roles().await,
        vec![MediaFileRole::Primary, MediaFileRole::Additional],
        "the first scan elects the larger file"
    );

    series.remove_file(0).await;
    if full_scan {
        series
            .app
            .scan_library(&series.user, MediaFacet::Series)
            .await
            .expect("library scan");
    } else {
        series
            .app
            .scan_title_library(&series.user, &series.title.id)
            .await
            .expect("title scan");
    }

    let episode_id = series.episode_ids[episode_index].clone();
    (
        series.roles().await[0],
        series.episode_has_primary(&episode_id).await,
    )
}

const SERIES_MOVIE_FILES: [&str; 2] = [
    "Lantern Vale Feature (2026) Bluray-1080p.mkv",
    "Lantern Vale Feature (2026) WEBDL-720p.mkv",
];
const REGULAR_EPISODE_FILES: [&str; 2] = [
    "Lantern Vale - 1x01 - Pilot Bluray-1080p.mkv",
    "Lantern Vale - 1x01 - Pilot WEBDL-720p.mkv",
];

/// The losing file of a series movie's election keeps its title role
/// Primary, but no later scan of any mode makes it the episode's Primary.
#[tokio::test]
async fn scans_never_promote_a_series_movie_episodes_losing_file() {
    for full_scan in [true, false] {
        assert_eq!(
            episode_role_after_elected_file_goes(SERIES_MOVIE_FILES, 0, full_scan).await,
            (MediaFileRole::Additional, false),
            "full scan: {full_scan}"
        );
    }
}

/// The operator keeps the smaller file as the series movie's Primary, so the
/// larger one is title-Primary but Additional for the episode. The catalog then
/// moves the series movie to another special, and a scan links both stored
/// files to it afresh. A fresh link starts Additional and is no proof the file
/// never lost: the larger file must not be elected and reverse the pick.
#[tokio::test]
async fn scans_never_elect_a_relinked_losing_file_of_a_series_movie() {
    for full_scan in [true, false] {
        let series =
            lantern_vale_series(&[(SERIES_MOVIE_FILES[0], 1024), (SERIES_MOVIE_FILES[1], 256)])
                .await;
        series
            .app
            .scan_title_library(&series.user, &series.title.id)
            .await
            .expect("first scan");
        let file_id_for = |files: &[TitleMediaFile], name: &str| {
            files
                .iter()
                .find(|file| file.file_path.ends_with(name))
                .expect("scanned file")
                .id
                .clone()
        };
        let files = series
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&series.title.id)
            .await
            .expect("list media files");
        let larger = file_id_for(&files, SERIES_MOVIE_FILES[0]);
        let smaller = file_id_for(&files, SERIES_MOVIE_FILES[1]);
        series
            .app
            .services
            .library
            .media_files
            .set_media_file_roles_for_episode(
                &series.title.id,
                &series.episode_ids[0],
                &smaller,
                std::slice::from_ref(&larger),
            )
            .await
            .expect("operator picks the smaller file");

        let shows = &series.app.services.catalog.shows;
        let special = shows
            .get_episode_by_id(&series.episode_ids[0])
            .await
            .expect("read special")
            .expect("special exists");
        let renumbered = shows
            .create_episode(Episode {
                id: Id::new().0,
                episode_number: Some("2".to_string()),
                episode_label: Some("S00E02".to_string()),
                ..special
            })
            .await
            .expect("create renumbered special");
        let mut link = shows
            .list_series_movie_links_for_title(&series.title.id)
            .await
            .expect("list series movie links")
            .remove(0);
        link.linked_episode_id = Some(renumbered.id.clone());
        shows
            .upsert_series_movie_link(link)
            .await
            .expect("move the series movie link");

        if full_scan {
            series
                .app
                .scan_library(&series.user, MediaFacet::Series)
                .await
                .expect("library scan");
        } else {
            series
                .app
                .scan_title_library(&series.user, &series.title.id)
                .await
                .expect("title scan");
        }

        let scoped = series
            .app
            .services
            .library
            .media_files
            .list_live_media_files_for_episode_ids(
                &series.title.id,
                std::slice::from_ref(&renumbered.id),
            )
            .await
            .expect("list renumbered special files");
        let larger_row = scoped
            .iter()
            .find(|file| file.media_file.id == larger)
            .expect("the larger file is linked to the renumbered special");
        assert!(
            !larger_row.primary_episode_ids.contains(&renumbered.id),
            "full scan: {full_scan}: the relinked losing file was elected"
        );
    }
}

/// The first scan stores the series movie's only file while the series movie
/// has no linked episode, so the file gets no episode link. Once the series
/// movie is linked to a special, the next scan links the file afresh. It was
/// never through an election, so it becomes the special's Primary and the
/// special's wanted row completes; otherwise auto-search would grab a second
/// copy of a movie already on disk.
#[tokio::test]
async fn scans_elect_a_series_movie_file_stored_before_its_episode_was_linked() {
    for full_scan in [true, false] {
        let mut series = lantern_vale_series(&[(SERIES_MOVIE_FILES[0], 1024)]).await;
        let shows = series.app.services.catalog.shows.clone();
        let mut link = shows
            .list_series_movie_links_for_title(&series.title.id)
            .await
            .expect("list series movie links")
            .remove(0);
        link.linked_episode_id = None;
        shows
            .upsert_series_movie_link(link.clone())
            .await
            .expect("unlink the series movie");
        series
            .app
            .scan_title_library(&series.user, &series.title.id)
            .await
            .expect("first scan");
        assert!(
            !series.episode_has_primary(&series.episode_ids[0]).await,
            "the first scan has no episode to link the file to"
        );

        link.linked_episode_id = Some(series.episode_ids[0].clone());
        shows
            .upsert_series_movie_link(link)
            .await
            .expect("link the series movie to the special");
        let wanted_items = track_series_movie_episode_wanted_row(&mut series).await;
        if full_scan {
            series
                .app
                .scan_library(&series.user, MediaFacet::Series)
                .await
                .expect("library scan");
        } else {
            series
                .app
                .scan_title_library(&series.user, &series.title.id)
                .await
                .expect("title scan");
        }

        assert!(
            series.episode_has_primary(&series.episode_ids[0]).await,
            "full scan: {full_scan}: the file is the special's Primary"
        );
        assert_eq!(
            series_movie_episode_wanted_status(&series, &wanted_items).await,
            AcquisitionScopeStatus::Completed,
            "full scan: {full_scan}"
        );
    }
}

/// A regular episode's losing file is not promoted by a later scan of any
/// mode either: the episode is left without a Primary until the operator
/// picks one or a new file arrives.
#[tokio::test]
async fn scans_never_promote_a_regular_episodes_losing_file() {
    for full_scan in [true, false] {
        assert_eq!(
            episode_role_after_elected_file_goes(REGULAR_EPISODE_FILES, 1, full_scan).await,
            (MediaFileRole::Additional, false),
            "full scan: {full_scan}"
        );
    }
}

/// An episode left without a Primary still gets one by a first election: a
/// new file the scan finds becomes Primary, even when it is smaller, and the
/// stored file stays Additional.
#[tokio::test]
async fn scans_elect_a_new_file_for_an_episode_left_without_a_primary() {
    for full_scan in [true, false] {
        let mut series = lantern_vale_series(&[
            (REGULAR_EPISODE_FILES[0], 1024),
            (REGULAR_EPISODE_FILES[1], 256),
        ])
        .await;
        series
            .app
            .scan_title_library(&series.user, &series.title.id)
            .await
            .expect("first scan");
        series.remove_file(0).await;
        series
            .app
            .scan_title_library(&series.user, &series.title.id)
            .await
            .expect("scan after the elected file goes");
        let episode_id = series.episode_ids[1].clone();
        assert!(
            !series.episode_has_primary(&episode_id).await,
            "the stored losing file is not promoted"
        );

        series
            .add_file("Lantern Vale - 1x01 - Pilot HDTV-480p.mkv", 128)
            .await;
        if full_scan {
            series
                .app
                .scan_library(&series.user, MediaFacet::Series)
                .await
                .expect("library scan");
        } else {
            series
                .app
                .scan_title_library(&series.user, &series.title.id)
                .await
                .expect("title scan");
        }

        assert_eq!(
            series.roles().await,
            vec![MediaFileRole::Additional, MediaFileRole::Primary],
            "full scan: {full_scan}"
        );
        assert!(
            series.episode_has_primary(&episode_id).await,
            "full scan: {full_scan}"
        );
    }
}

#[tokio::test]
async fn series_title_scan_records_a_series_movie_alternate_cut_additional() {
    assert_eq!(
        series_title_scan_roles_for_new_files(&[
            ("Lantern Vale Feature (2026) WEBDL-720p.mkv", 128),
            (
                "Lantern Vale Feature (2026) Directors Cut Bluray-1080p.mkv",
                1024
            ),
        ])
        .await,
        vec![MediaFileRole::Primary, MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn series_title_scan_elects_nobody_for_a_series_movie_with_only_an_alternate_cut() {
    assert_eq!(
        series_title_scan_roles_for_new_files(&[(
            "Lantern Vale Feature (2026) Extended Cut Bluray-1080p.mkv",
            512
        )])
        .await,
        vec![MediaFileRole::Additional]
    );
}

/// Editions mean nothing for ordinary episodes: an episode file named as a
/// director's cut is imported Primary like any other.
#[tokio::test]
async fn series_title_scan_ignores_editions_on_ordinary_episodes() {
    assert_eq!(
        series_title_scan_roles_for_new_files(&[(
            "Lantern Vale - 1x01 - Pilot Directors Cut WEBDL-1080p.mkv",
            256
        )])
        .await,
        vec![MediaFileRole::Primary]
    );
}

/// The role of an episode's only file, stored Additional, after a library
/// scan and then after a one-off title scan. `series_movie_episode` links a
/// series movie to that episode.
async fn series_scan_roles_of_an_additional_only_episode(
    series_movie_episode: bool,
) -> (MediaFileRole, MediaFileRole) {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Additional Show (2026)");
    std::fs::create_dir(&title_dir).expect("create series folder");
    let episode_path = title_dir.join("Additional Show - 1x01 - Pilot WEBDL-1080p.mkv");
    std::fs::write(&episode_path, vec![0_u8; 256]).expect("write additional episode file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[episode_path.as_path()]))
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items,
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Additional Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    let episode = app
        .services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: Some("2026-01-01".to_string()),
            duration_seconds: Some(420),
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
            created_at: Utc::now(),
        })
        .await
        .expect("create episode");
    if series_movie_episode {
        let mut link =
            test_series_movie_link(&title.id, "Additional Show Feature", Some(2026), None, None);
        link.linked_episode_id = Some(episode.id.clone());
        app.services
            .catalog
            .shows
            .upsert_series_movie_link(link)
            .await
            .expect("record series movie link");
    }
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: episode_path.to_string_lossy().to_string(),
            size_bytes: 256,
            role: MediaFileRole::Additional,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed additional episode file");
    app.services
        .library
        .media_files
        .link_file_to_episode(&file_id, &episode.id)
        .await
        .expect("link additional file to episode");

    app.scan_library(&user, MediaFacet::Series)
        .await
        .expect("scan series library");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after library scan");
    let after_library_scan = media_file_role_for_path(&files, episode_path.as_path());

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan series title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after title scan");
    (
        after_library_scan,
        media_file_role_for_path(&files, episode_path.as_path()),
    )
}

#[tokio::test]
async fn movie_title_scan_preserves_existing_primary_even_when_other_file_scores_better() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Stable Primary (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let primary_path = title_dir.join("Stable.Primary.2026.720p.WEB-DL.mkv");
    let additional_path = title_dir.join("Stable.Primary.2026.2160p.BluRay.mkv");
    std::fs::write(&primary_path, vec![0_u8; 128]).expect("write primary movie file");
    std::fs::write(&additional_path, vec![0_u8; 1024]).expect("write additional movie file");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[primary_path.as_path(), additional_path.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Stable Primary", title_dir.as_path()).await;
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: primary_path.to_string_lossy().to_string(),
            size_bytes: 128,
            role: MediaFileRole::Primary,
            quality_label: Some("720p".to_string()),
            acquisition_score: Some(1),
            ..Default::default()
        })
        .await
        .expect("seed primary file");
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: additional_path.to_string_lossy().to_string(),
            size_bytes: 1024,
            role: MediaFileRole::Additional,
            quality_label: Some("2160p".to_string()),
            acquisition_score: Some(100_000),
            ..Default::default()
        })
        .await
        .expect("seed additional file");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(
        media_file_role_for_path(&files, primary_path.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        media_file_role_for_path(&files, additional_path.as_path()),
        MediaFileRole::Additional
    );
}

#[tokio::test]
async fn movie_title_scan_preserves_user_selected_primary() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("User Primary (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let old_path = title_dir.join("User.Primary.2026.720p.WEB-DL.mkv");
    let selected_path = title_dir.join("User.Primary.2026.1080p.WEB-DL.mkv");
    std::fs::write(&old_path, vec![0_u8; 128]).expect("write old primary movie file");
    std::fs::write(&selected_path, vec![0_u8; 256]).expect("write selected movie file");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[old_path.as_path(), selected_path.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "User Primary", title_dir.as_path()).await;
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: old_path.to_string_lossy().to_string(),
            size_bytes: 128,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed old primary");
    let selected_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: selected_path.to_string_lossy().to_string(),
            size_bytes: 256,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("seed selected file");
    app.set_primary_movie_file(&user, &title.id, &selected_id, None)
        .await
        .expect("select primary file");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(
        media_file_role_for_path(&files, selected_path.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        media_file_role_for_path(&files, old_path.as_path()),
        MediaFileRole::Additional
    );
}

/// Seeds two files that both claim the primary role and scans the title.
/// `first` is inserted before `second` so age would pick `first` under the
/// old oldest-wins repair; callers assert which one the ladder keeps.
async fn scan_movie_title_with_two_primaries(
    first: &str,
    first_size: usize,
    second: &str,
    second_size: usize,
) -> (std::path::PathBuf, std::path::PathBuf, Vec<TitleMediaFile>) {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Primary Repair (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let first_path = title_dir.join(first);
    let second_path = title_dir.join(second);
    std::fs::write(&first_path, vec![0_u8; first_size]).expect("write first primary movie file");
    std::fs::write(&second_path, vec![0_u8; second_size]).expect("write second primary movie file");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[first_path.as_path(), second_path.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Primary Repair", title_dir.as_path()).await;
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: first_path.to_string_lossy().to_string(),
            size_bytes: first_size as i64,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed first primary");
    sleep(Duration::from_millis(2)).await;
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: second_path.to_string_lossy().to_string(),
            size_bytes: second_size as i64,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed second primary");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    (first_path, second_path, files)
}

/// Two primaries are repaired on the gate's ladder, not on age: the newer
/// 1080p file outranks the older 720p file in the built-in profile and keeps
/// the role. Oldest-wins used to demote a freshly imported upgrade behind the
/// file it replaced, after which every gate read the scope through the worse
/// file and admitted the same upgrade again on every sync.
#[tokio::test]
async fn movie_title_scan_repairs_multiple_primaries_by_keeping_the_best_ranked_file() {
    let (older_720p, newer_1080p, files) = scan_movie_title_with_two_primaries(
        "Primary.Repair.2026.720p.WEB-DL.mkv",
        128,
        "Primary.Repair.2026.1080p.WEB-DL.mkv",
        1024,
    )
    .await;
    assert_eq!(
        media_file_role_for_path(&files, newer_1080p.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        media_file_role_for_path(&files, older_720p.as_path()),
        MediaFileRole::Additional
    );
}

/// The ladder is the profile's, so a resolution the profile does not allow
/// ranks below every allowed one: a 2160p file loses the role to a 1080p file
/// under the built-in 1080p profile however large or new it is.
#[tokio::test]
async fn movie_title_scan_primary_repair_ranks_on_the_profile_ladder_not_resolution() {
    let (older_1080p, newer_2160p, files) = scan_movie_title_with_two_primaries(
        "Primary.Repair.2026.1080p.WEB-DL.mkv",
        128,
        "Primary.Repair.2026.2160p.WEB-DL.mkv",
        1024,
    )
    .await;
    assert_eq!(
        media_file_role_for_path(&files, older_1080p.as_path()),
        MediaFileRole::Primary
    );
    assert_eq!(
        media_file_role_for_path(&files, newer_2160p.as_path()),
        MediaFileRole::Additional
    );
}

#[tokio::test]
async fn movie_title_scan_cleans_out_of_canonical_folder_pollution() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let canonical_dir = tempdir.path().join("Polluted Movie (2026)");
    let duplicate_dir = tempdir.path().join("Polluted Movie Copy (2026)");
    std::fs::create_dir(&canonical_dir).expect("create canonical movie folder");
    std::fs::create_dir(&duplicate_dir).expect("create duplicate movie folder");
    let canonical_path = canonical_dir.join("Polluted.Movie.2026.1080p.WEB-DL.mkv");
    let duplicate_path = duplicate_dir.join("Polluted.Movie.2026.720p.WEB-DL.mkv");
    std::fs::write(&canonical_path, vec![0_u8; 256]).expect("write canonical movie file");
    std::fs::write(&duplicate_path, vec![0_u8; 128]).expect("write duplicate movie file");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[canonical_path.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Polluted Movie", canonical_dir.as_path())
            .await;
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: canonical_path.to_string_lossy().to_string(),
            size_bytes: 256,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed canonical media file");
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: duplicate_path.to_string_lossy().to_string(),
            size_bytes: 128,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed duplicate media file");
    for (path, id) in [
        (&canonical_path, "canonical"),
        (&duplicate_path, "duplicate"),
    ] {
        app.services
            .catalog
            .shows
            .create_collection(Collection {
                id: format!("collection-{id}"),
                title_id: title.id.clone(),
                collection_type: CollectionType::Movie,
                collection_index: id.to_string(),
                label: None,
                ordered_path: Some(path.to_string_lossy().to_string()),
                narrative_order: None,
                first_episode_number: None,
                last_episode_number: None,
                monitored: title.monitored,
                created_at: Utc::now(),
            })
            .await
            .expect("seed movie collection");
    }

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan movie title");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file_path, canonical_path.to_string_lossy());
    assert_eq!(files[0].role, MediaFileRole::Primary);

    let collections = app
        .services
        .catalog
        .shows
        .list_collections_for_title(&title.id)
        .await
        .expect("list collections");
    assert_eq!(collections.len(), 1);
    assert_eq!(
        collections[0].ordered_path.as_deref(),
        Some(canonical_path.to_string_lossy().as_ref())
    );
}

#[tokio::test]
async fn movie_full_scan_records_duplicate_same_title_sibling_folder_as_ownership_conflict() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let first_dir = tempdir.path().join("Duplicate Title (2026)");
    let second_dir = tempdir.path().join("Duplicate Title (2026) 720p");
    std::fs::create_dir(&first_dir).expect("create first movie folder");
    std::fs::create_dir(&second_dir).expect("create second movie folder");
    let first_path = first_dir.join("Duplicate.Title.2026.1080p.WEB-DL.mkv");
    let second_path = second_dir.join("Duplicate.Title.2026.720p.WEB-DL.mkv");
    std::fs::write(&first_path, vec![0_u8; 256]).expect("write first movie file");
    std::fs::write(&second_path, vec![0_u8; 128]).expect("write second movie file");

    let (app, user, unmatched_items) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[first_path.as_path(), second_path.as_path()]),
        Arc::new(FixedBatchSearchMetadataGateway {
            results: vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "112233".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Duplicate Title".to_string(),
                year: Some(2026),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        }),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Duplicate Title", first_dir.as_path()).await;

    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("scan movie library");

    assert_eq!(summary.unmatched, 1);
    let unmatched = unmatched_items.items().await;
    assert_eq!(unmatched.len(), 1);
    assert_eq!(
        unmatched[0].reason_code,
        crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder.into()
    );
    assert_eq!(unmatched[0].title_id.as_ref(), Some(&title.id));
    assert_eq!(unmatched[0].item_path, second_path.to_string_lossy());
    let titles = app
        .list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
        .await
        .expect("list movie titles");
    assert_eq!(titles.len(), 1);
    assert_eq!(titles[0].id, title.id);
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file_path, first_path.to_string_lossy());
    assert!(first_path.exists());
    assert!(second_path.exists());
}

/// A series title recording `CASE SPLIT FIXTURE` while its library lists
/// `Case Split Fixture`, with the episode stored the way the catalog holds it.
#[cfg(not(windows))]
struct CaseSplitSeriesFixture {
    _tempdir: tempfile::TempDir,
    app: AppUseCase,
    user: User,
    title_id: String,
    unmatched_items: Arc<TrackingLibraryScanUnmatchedItemRepo>,
    owned_folder: PathBuf,
    candidate_folder: PathBuf,
    episode_path: PathBuf,
    stored_episode_path: String,
    /// Whether the two spellings are two directories. On a case-insensitive
    /// volume the owned spelling aliases the candidate folder.
    volume_is_case_sensitive: bool,
}

#[cfg(not(windows))]
async fn case_split_series_fixture() -> CaseSplitSeriesFixture {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let owned_folder = tempdir.path().join("CASE SPLIT FIXTURE");
    let candidate_folder = tempdir.path().join("Case Split Fixture");
    std::fs::create_dir(&candidate_folder).expect("create case-distinct series folder");
    // The owned folder has to be on disk for this to be a conflict rather
    // than stale ownership.
    let volume_is_case_sensitive = std::fs::create_dir(&owned_folder).is_ok();
    let episode_path = candidate_folder.join("Case Split Fixture - S01E01.mkv");
    std::fs::write(&episode_path, vec![0_u8; 128]).expect("write episode file");
    // A case-sensitive volume holds the file only in the losing folder. A
    // case-insensitive one stores it under the recorded spelling, as a
    // catalog built before the root was respelled does.
    let stored_episode_path = if volume_is_case_sensitive {
        episode_path.to_string_lossy().to_string()
    } else {
        owned_folder
            .join("Case Split Fixture - S01E01.mkv")
            .to_string_lossy()
            .to_string()
    };

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Case Split Fixture".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, owned_folder.to_string_lossy().as_ref())
        .await
        .expect("set owned series folder");
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: stored_episode_path.clone(),
            size_bytes: 128,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed catalog row");

    CaseSplitSeriesFixture {
        app,
        user,
        title_id: title.id,
        unmatched_items,
        owned_folder,
        candidate_folder,
        episode_path,
        stored_episode_path,
        volume_is_case_sensitive,
        _tempdir: tempdir,
    }
}

#[cfg(not(windows))]
impl CaseSplitSeriesFixture {
    /// The conflict an earlier scan recorded against the candidate spelling.
    async fn seed_earlier_conflict(&self) {
        let title = self
            .app
            .services
            .catalog
            .titles
            .get_by_id(&self.title_id)
            .await
            .expect("load title")
            .expect("title exists");
        let candidate = self.candidate_folder.to_string_lossy().to_string();
        let root = self
            .candidate_folder
            .parent()
            .expect("candidate parent")
            .to_string_lossy()
            .to_string();
        let item = crate::library_scan_unmatched::build_title_bound_unmatched_scan_item(
            &MediaFacet::Series,
            &title.library_id,
            &title.id,
            None,
            &root,
            &candidate,
            "Case Split Fixture",
            "Case Split Fixture",
            None,
            crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder,
            None,
        );
        crate::library_scan_unmatched::persist_library_scan_unmatched_item(&self.app, &item)
            .await
            .expect("seed earlier conflict");
    }

    async fn recorded_folder(&self) -> Option<String> {
        self.app
            .services
            .catalog
            .titles
            .get_by_id(&self.title_id)
            .await
            .expect("load title")
            .expect("title exists")
            .folder_path
    }

    async fn media_file_paths(&self) -> Vec<String> {
        self.app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title_id)
            .await
            .expect("list media files")
            .into_iter()
            .map(|file| file.file_path)
            .collect()
    }
}

#[cfg(not(windows))]
#[tokio::test]
async fn series_full_scan_records_case_distinct_folder_as_ownership_conflict() {
    let fixture = case_split_series_fixture().await;
    fixture.seed_earlier_conflict().await;

    let summary = fixture
        .app
        .scan_library(&fixture.user, MediaFacet::Series)
        .await
        .expect("scan series library");

    if !fixture.volume_is_case_sensitive {
        // One directory under two spellings: the title's own folder. The scan
        // walks it under the recorded spelling, keeps the stored row as the
        // only one, and clears the conflict an earlier scan recorded.
        assert_eq!(summary.matched, 1);
        assert!(fixture.unmatched_items.items().await.is_empty());
        assert_eq!(
            fixture.recorded_folder().await.as_deref(),
            Some(fixture.owned_folder.to_string_lossy().as_ref())
        );
        assert_eq!(
            fixture.media_file_paths().await,
            vec![fixture.stored_episode_path.clone()]
        );
        assert!(fixture.episode_path.exists());
        return;
    }

    assert_eq!(summary.unmatched, 1);
    let unmatched = fixture.unmatched_items.items().await;
    assert_eq!(unmatched.len(), 1);
    assert_eq!(
        unmatched[0].reason_code,
        crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder.into()
    );
    assert_eq!(unmatched[0].title_id.as_ref(), Some(&fixture.title_id));
    assert_eq!(
        unmatched[0].item_path,
        fixture.candidate_folder.to_string_lossy()
    );
    assert!(fixture.episode_path.exists());
    assert!(fixture.media_file_paths().await.is_empty());
}

/// The background refresh reaches the same folder by name, because its
/// folder index keys the recorded spelling. It must accept the title's own
/// folder too, and not abort the run or file the stored episode again.
#[cfg(not(windows))]
#[tokio::test]
async fn series_background_refresh_accepts_the_recorded_folder_under_another_case() {
    let fixture = case_split_series_fixture().await;
    if fixture.volume_is_case_sensitive {
        // Two directories: the full-scan test covers that conflict.
        return;
    }

    fixture
        .app
        .background_library_refresh_with_tracking(
            &fixture.user,
            MediaFacet::Series,
            "series-refresh-case-split-fixture",
        )
        .await
        .expect("refresh completes");

    assert!(fixture.unmatched_items.items().await.is_empty());
    assert_eq!(
        fixture.recorded_folder().await.as_deref(),
        Some(fixture.owned_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.media_file_paths().await,
        vec![fixture.stored_episode_path.clone()]
    );
}

#[tokio::test]
async fn movie_full_scan_repoints_stale_folder_ownership_to_the_scanned_folder() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let previous_root = tempfile::tempdir().expect("previous root");
    // The previous root still holds other movies, so the missing owned
    // folder is a relocation rather than an unmounted drive.
    std::fs::create_dir(previous_root.path().join("Remaining Feature (2020)"))
        .expect("create remaining movie folder");
    let stale_folder = previous_root.path().join("Relocated Feature (2024)");
    let movie_dir = tempdir.path().join("Relocated Feature (2024)");
    std::fs::create_dir(&movie_dir).expect("create relocated movie folder");
    let movie_path = movie_dir.join("Relocated.Feature.2024.1080p.WEB-DL.mkv");
    std::fs::write(&movie_path, vec![0_u8; 256]).expect("write movie file");

    let (app, user, unmatched_items) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[movie_path.as_path()]),
        Arc::new(FixedBatchSearchMetadataGateway {
            results: vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "445566".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Relocated Feature".to_string(),
                year: Some(2024),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        }),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Relocated Feature", stale_folder.as_path())
            .await;

    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("scan movie library");

    assert_eq!(summary.unmatched, 0);
    assert!(unmatched_items.items().await.is_empty());
    let healed = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    assert_eq!(
        healed.folder_path.as_deref(),
        Some(movie_dir.to_string_lossy().as_ref())
    );
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file_path, movie_path.to_string_lossy());
}

#[tokio::test]
async fn movie_full_scan_keeps_ownership_when_the_owned_root_is_unmounted() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    // Nothing exists under the previous root: the signature of a vanished
    // mount, not of a relocation.
    let stale_folder = tempdir
        .path()
        .join("unmounted-root")
        .join("Unmounted Feature (2024)");
    let movie_dir = tempdir.path().join("Unmounted Feature (2024)");
    std::fs::create_dir(&movie_dir).expect("create movie folder");
    let movie_path = movie_dir.join("Unmounted.Feature.2024.1080p.WEB-DL.mkv");
    std::fs::write(&movie_path, vec![0_u8; 256]).expect("write movie file");

    let (app, user, unmatched_items) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(&[movie_path.as_path()]),
        Arc::new(FixedBatchSearchMetadataGateway {
            results: vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "556677".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Unmounted Feature".to_string(),
                year: Some(2024),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        }),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Unmounted Feature", stale_folder.as_path())
            .await;
    app.services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: movie_path.to_string_lossy().to_string(),
            size_bytes: 256,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed catalog row in the scanned folder");

    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("scan movie library");

    assert_eq!(summary.unmatched, 1);
    let unmatched = unmatched_items.items().await;
    assert_eq!(unmatched.len(), 1);
    assert_eq!(
        unmatched[0].reason_code,
        crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder.into()
    );
    assert_eq!(unmatched[0].title_id.as_ref(), Some(&title.id));
    let unchanged = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    assert_eq!(
        unchanged.folder_path.as_deref(),
        Some(stale_folder.to_string_lossy().as_ref())
    );
    // The owned folder was never confirmed on disk, so nothing is unlinked.
    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file_path, movie_path.to_string_lossy());
}

#[tokio::test]
async fn series_full_scan_repoints_stale_folder_ownership_to_the_scanned_folder() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let previous_root = tempfile::tempdir().expect("previous root");
    std::fs::create_dir(previous_root.path().join("Remaining Serial"))
        .expect("create remaining series folder");
    let stale_folder = previous_root.path().join("Relocated Serial");
    let candidate_folder = tempdir.path().join("Relocated Serial");
    std::fs::create_dir(&candidate_folder).expect("create relocated series folder");
    let episode_path = candidate_folder.join("Relocated Serial - S01E01.mkv");
    std::fs::write(&episode_path, vec![0_u8; 128]).expect("write episode file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Relocated Serial".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, stale_folder.to_string_lossy().as_ref())
        .await
        .expect("set stale series folder");

    let summary = app
        .scan_library(&user, MediaFacet::Series)
        .await
        .expect("scan series library");

    assert_eq!(summary.unmatched, 0);
    assert!(unmatched_items.items().await.is_empty());
    let healed = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    assert_eq!(
        healed.folder_path.as_deref(),
        Some(candidate_folder.to_string_lossy().as_ref())
    );
    assert!(episode_path.exists());
}

#[tokio::test]
async fn movie_full_scan_external_id_nfo_without_gateway_match_persists_unmatched_item() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_folder = tempdir.path().join("Broken Movie (2020)");
    std::fs::create_dir(&movie_folder).expect("create movie folder");
    let movie_path = movie_folder.join("Broken.Movie.2020.mkv");
    let nfo_path = movie_folder.join("movie.nfo");
    std::fs::write(&movie_path, b"movie").expect("write movie file");
    std::fs::write(
        &nfo_path,
        r#"<movie><title>Broken Movie</title><tvdbid>123456</tvdbid></movie>"#,
    )
    .expect("write nfo");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![LibraryFile {
            path: movie_path.to_string_lossy().to_string(),
            display_name: "Broken.Movie.2020".to_string(),
            nfo_path: Some(nfo_path.to_string_lossy().to_string()),
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        }])
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, _titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");
    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("movie scan should continue");

    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.unmatched, 1);
    assert!(
        app.list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
            .await
            .expect("list titles")
            .is_empty()
    );

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    // The NFO carries a tvdb id, so the only lookup is the id-anchored one and
    // an empty answer means that id did not resolve — reported with its own
    // reason rather than the generic "nothing matched the name".
    assert_eq!(items[0].reason_code.code(), "metadata_id_lookup_unresolved");
    assert_eq!(items[0].error_message, None);
    assert_eq!(items[0].item_path, movie_path.to_string_lossy());
}

#[tokio::test]
async fn movie_full_scan_title_create_failure_from_search_persists_unmatched_item() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_folder = tempdir.path().join("Matched Movie (2020)");
    std::fs::create_dir(&movie_folder).expect("create movie folder");
    let movie_path = movie_folder.join("Matched.Movie.2020.mkv");
    std::fs::write(&movie_path, b"movie").expect("write movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )])
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(FixedBatchSearchMetadataGateway {
            results: vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "123456".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Matched Movie".to_string(),
                year: Some(2020),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        }),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");
    titles
        .fail_create_or_get_existing("forced movie title creation failure from search")
        .await;

    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("movie scan should continue");

    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.unmatched, 1);
    assert!(
        app.list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
            .await
            .expect("list titles")
            .is_empty()
    );

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].reason_code.code(),
        "title_create_from_search_failed"
    );
    assert_eq!(
        items[0].error_message.as_deref(),
        Some("repository: forced movie title creation failure from search")
    );
    assert_eq!(items[0].item_path, movie_path.to_string_lossy());
}

#[tokio::test]
async fn movie_full_scan_creates_no_title_for_a_folder_it_cannot_claim() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_folder = tempdir.path().join("Emberfall (2020)");
    std::fs::create_dir(&movie_folder).expect("create movie folder");
    let movie_path = movie_folder.join("Emberfall.2020.mkv");
    std::fs::write(&movie_path, b"movie").expect("write movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )])
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(FixedBatchSearchMetadataGateway {
            results: vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "123456".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Emberfall".to_string(),
                year: Some(2020),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        }),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");
    titles.refuse_folder_checks.store(true, Ordering::SeqCst);

    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("movie scan should continue");

    assert_eq!(summary.unmatched, 1);
    assert!(
        app.list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
            .await
            .expect("list titles")
            .is_empty(),
        "no title is created for a folder the catalog refuses"
    );
    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].reason_code.code(),
        "title_create_from_search_failed"
    );
    assert_eq!(items[0].item_path, movie_path.to_string_lossy());
    assert_eq!(std::fs::read(&movie_path).unwrap(), b"movie");
}

/// Answers every title search, of any kind, with one fixed match.
struct FixedSeriesSearchMetadataGateway(FixedBatchSearchMetadataGateway);

#[async_trait]
impl MetadataGateway for FixedSeriesSearchMetadataGateway {
    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        _kind: &str,
        language: &str,
        _create_missing: bool,
        _adult_titles: AdultTitles,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        self.0.search_tvdb_batch(queries, language).await
    }

    async fn search_tvdb(
        &self,
        query: &str,
        type_hint: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        self.0.search_tvdb(query, type_hint, year).await
    }

    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        self.0.search_tvdb_batch(queries, language).await
    }

    async fn search_tvdb_rich(
        &self,
        query: &str,
        type_hint: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        self.0
            .search_tvdb_rich(query, type_hint, limit, language, year)
            .await
    }

    async fn search_tvdb_multi(
        &self,
        query: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        self.0.search_tvdb_multi(query, limit, language).await
    }

    async fn get_movie(&self, tvdb_id: i64, language: &str) -> AppResult<MovieMetadata> {
        self.0.get_movie(tvdb_id, language).await
    }

    async fn get_metadata_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        language: &str,
    ) -> AppResult<BulkMetadataResult> {
        self.0
            .get_metadata_bulk(movie_tvdb_ids, series_tvdb_ids, language)
            .await
    }
}

#[tokio::test]
async fn series_full_scan_creates_no_title_for_a_folder_it_cannot_claim() {
    for refuse in [false, true] {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let series_folder = tempdir.path().join("Emberfall (2020)");
        std::fs::create_dir(&series_folder).expect("create series folder");
        let episode_path = series_folder.join("Emberfall - S01E01.mkv");
        std::fs::write(&episode_path, b"episode").expect("write episode file");

        let settings = Arc::new(StoredSettingsRepo::default());
        settings
            .set_value(
                SETTINGS_SCOPE_MEDIA,
                "series.path",
                tempdir.path().to_string_lossy().as_ref(),
            )
            .await;
        let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
        let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
            settings,
            Arc::new(MutableLibraryScanner::default()),
            unmatched_items.clone(),
            Arc::new(FixedSeriesSearchMetadataGateway(
                FixedBatchSearchMetadataGateway {
                    results: vec![MetadataSearchItem {
                        is_adult: false,
                        tvdb_id: "123456".to_string(),
                        smg_id: None,
                        primary_source: None,
                        external_ids: vec![],
                        name: "Emberfall".to_string(),
                        year: Some(2020),
                        auto_match_safe: true,
                        auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
                    }],
                },
            )),
        );
        app.reconcile_default_library_roots()
            .await
            .expect("reconcile series root");
        titles.refuse_folder_checks.store(refuse, Ordering::SeqCst);

        app.scan_library(&user, MediaFacet::Series)
            .await
            .expect("series scan should continue");

        let created = app
            .list_titles_unpaged(&user, Some(MediaFacet::Series), None, None)
            .await
            .expect("list titles");
        if !refuse {
            assert_eq!(created.len(), 1, "the scan creates the series it matched");
            continue;
        }
        assert!(
            created.is_empty(),
            "no title is created for a folder the catalog refuses"
        );
        let items = unmatched_items.items().await;
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].reason_code.code(),
            "title_create_from_search_failed"
        );
        assert_eq!(items[0].item_path, series_folder.to_string_lossy());
        assert_eq!(std::fs::read(&episode_path).unwrap(), b"episode");
    }
}

#[tokio::test]
async fn series_full_scan_persists_unmatched_folders() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir(tempdir.path().join("Unknown Show (2020)"))
        .expect("create unknown show folder");
    std::fs::write(
        tempdir.path().join("Unknown Show (2020)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy series root");

    let summary = app
        .scan_library(&user, MediaFacet::Series)
        .await
        .expect("series scan");
    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.unmatched, 1);

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].facet, MediaFacet::Series);
    assert_eq!(items[0].display_name, "Unknown Show (2020)");
    assert_eq!(
        items[0].scan_root,
        tempdir.path().to_string_lossy().to_string()
    );
    assert_eq!(
        items[0].item_path,
        tempdir
            .path()
            .join("Unknown Show (2020)")
            .to_string_lossy()
            .to_string()
    );
}

#[tokio::test]
async fn movie_full_scan_scans_all_configured_roots_in_one_session() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root_one = tempdir.path().join("movies-a");
    let root_two = tempdir.path().join("movies-b");
    std::fs::create_dir_all(&root_one).expect("create movie root one");
    std::fs::create_dir_all(&root_two).expect("create movie root two");
    let movie_one = root_one.join("Unknown One (2020)");
    let movie_two = root_two.join("Unknown Two (2021)");
    std::fs::create_dir(&movie_one).expect("create movie one folder");
    std::fs::create_dir(&movie_two).expect("create movie two folder");
    std::fs::write(movie_one.join("Unknown.One.2020.mkv"), b"movie-one").expect("seed movie one");
    std::fs::write(movie_two.join("Unknown.Two.2021.mkv"), b"movie-two").expect("seed movie two");

    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&root_one, true),
            build_root_folder_entry(&root_two, false),
        ],
    )
    .await
    .expect("store movie roots");

    let session_id = "movie-multi-root-full-scan";
    let summary = app
        .scan_library_with_tracking(
            &user,
            MediaFacet::Movie,
            Some(session_id.to_string()),
            LibraryScanMode::Full,
        )
        .await
        .expect("movie full scan");

    assert_eq!(summary.scanned, 2);
    assert_eq!(summary.unmatched, 2);

    let projected =
        crate::library_scan_coordinator::load_projected_library_scan_session(&app, session_id)
            .await
            .expect("projected session")
            .expect("session snapshot");
    assert_eq!(projected.found_titles, 2);
    assert_eq!(projected.status, LibraryScanStatus::Completed);

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 2);
    assert!(
        items
            .iter()
            .any(|item| item.scan_root == root_one.to_string_lossy())
    );
    assert!(
        items
            .iter()
            .any(|item| item.scan_root == root_two.to_string_lossy())
    );
}

#[tokio::test]
async fn series_full_scan_scans_all_configured_roots_in_one_session() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root_one = tempdir.path().join("series-a");
    let root_two = tempdir.path().join("series-b");
    std::fs::create_dir_all(root_one.join("Unknown Show One (2020)"))
        .expect("create first show folder");
    std::fs::create_dir_all(root_two.join("Unknown Show Two (2021)"))
        .expect("create second show folder");

    std::fs::write(
        root_one.join("Unknown Show One (2020)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();
    std::fs::write(
        root_two.join("Unknown Show Two (2021)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();
    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![
            build_root_folder_entry(&root_one, true),
            build_root_folder_entry(&root_two, false),
        ],
    )
    .await
    .expect("store series roots");

    let summary = app
        .scan_library(&user, MediaFacet::Series)
        .await
        .expect("series full scan");

    assert_eq!(summary.scanned, 2);
    assert_eq!(summary.unmatched, 2);

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 2);
    assert!(
        items
            .iter()
            .any(|item| item.scan_root == root_one.to_string_lossy())
    );
    assert!(
        items
            .iter()
            .any(|item| item.scan_root == root_two.to_string_lossy())
    );
}

#[tokio::test]
async fn series_full_scan_batches_sonarr_identity_hints_at_gateway_cap() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let mut scan_hints = LibraryScanHintSet::new();

    for index in 0..22 {
        let folder = series_root.join(format!("Arr Show {index:02} (1999)"));
        std::fs::create_dir_all(&folder).expect("create hinted show folder");
        std::fs::write(folder.join("S01E01.mkv"), b"episode").unwrap();
        let folder_path = folder.to_string_lossy().to_string();
        scan_hints.push(LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportSonarr,
            facet: LibraryScanHintFacet::Series,
            path_key: crate::library_scan_folder_leaf_key(&folder_path)
                .expect("folder leaf path key"),
            full_path_key: crate::library_scan_folder_full_path_key(&folder_path),
            ids: vec![
                ExternalIdHint::normalized(
                    ExternalIdProvider::Tvdb,
                    &(900_000 + index).to_string(),
                )
                .expect("normalized tvdb id"),
            ],
        });
    }

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway = Arc::new(RecordingExactIdMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![build_root_folder_entry(&series_root, true)],
    )
    .await
    .expect("store series root");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted series scan");

    let projected =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    assert_eq!(
        projected.summary.as_ref().map(|summary| summary.matched),
        Some(22)
    );
    assert_eq!(metadata_gateway.detail_calls(), 0);

    // The match batcher flushes on size or on a wall-clock interval
    // (LIBRARY_SCAN_MATCH_FLUSH_INTERVAL). Under full-suite load the 22
    // candidates can arrive spread wider than that interval and travel in more
    // than one gateway call; that split is a scheduling artifact, not a
    // batching regression. Assert on the union of all batches: every hinted
    // folder fires exactly one id-anchored exact lookup and nothing else.
    let batches = metadata_gateway.batch_queries().await;
    let queries: Vec<_> = batches.iter().flatten().collect();
    assert_eq!(queries.len(), 22, "{batches:?}");
    for query in &queries {
        assert_eq!(query.query, "");
        assert_eq!(query.type_hint, "series");
        assert_eq!(query.year, None);
        assert!(query.tvdb_id.is_some());
        assert_eq!(query.imdb_id, None);
        assert_eq!(query.tmdb_id, None);
    }
    let distinct_tvdb_ids: std::collections::HashSet<_> = queries
        .iter()
        .filter_map(|query| query.tvdb_id.clone())
        .collect();
    assert_eq!(distinct_tvdb_ids.len(), 22);
}

#[tokio::test]
async fn series_full_scan_keeps_hinted_batch_intact_across_unhinted_folder() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let mut scan_hints = LibraryScanHintSet::new();

    for index in 0..22 {
        let folder_name = if index < 11 {
            format!("A Hinted Show {index:02} (1999)")
        } else {
            format!("Z Hinted Show {index:02} (1999)")
        };
        let folder = series_root.join(folder_name);
        std::fs::create_dir_all(&folder).expect("create hinted show folder");
        std::fs::write(folder.join("S01E01.mkv"), b"episode").unwrap();
        let folder_path = folder.to_string_lossy().to_string();
        scan_hints.push(LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportSonarr,
            facet: LibraryScanHintFacet::Series,
            path_key: crate::library_scan_folder_leaf_key(&folder_path)
                .expect("folder leaf path key"),
            full_path_key: crate::library_scan_folder_full_path_key(&folder_path),
            ids: vec![
                ExternalIdHint::normalized(
                    ExternalIdProvider::Tvdb,
                    &(910_000 + index).to_string(),
                )
                .expect("normalized tvdb id"),
            ],
        });
    }
    std::fs::create_dir_all(series_root.join("M Unhinted Show (1999)"))
        .expect("create unhinted show folder");
    std::fs::write(
        series_root.join("M Unhinted Show (1999)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway = Arc::new(RecordingExactIdMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![build_root_folder_entry(&series_root, true)],
    )
    .await
    .expect("store series root");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            Some(scan_hints),
        )
        .await
        .expect("trigger mixed hinted series scan");

    wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
        matches!(
            session.status,
            LibraryScanStatus::Completed | LibraryScanStatus::Warning
        )
    })
    .await;

    // Hinted and unhinted candidates share one match queue. The title
    // surface sends the exact-ID lookups (which may create a missing series)
    // and the fuzzy lookup (which may not) as separate searchTitlesBatch
    // requests, exactly like movies, so no request mixes the two kinds. How
    // many requests carry the 22 hinted lookups depends on the wall-clock
    // flush interval (LIBRARY_SCAN_MATCH_FLUSH_INTERVAL) under load, so assert
    // on the union: every hinted folder fires one exact lookup, the unhinted
    // folder fires a fuzzy one, and nothing is dropped or duplicated.
    let batches = metadata_gateway.batch_queries().await;
    let is_exact = |query: &MetadataSearchQuery| {
        query.query.is_empty()
            && query.type_hint == "series"
            && query.tvdb_id.is_some()
            && query.imdb_id.is_none()
            && query.tmdb_id.is_none()
    };
    let is_fuzzy =
        |query: &MetadataSearchQuery| !query.query.trim().is_empty() && query.tvdb_id.is_none();
    for batch in &batches {
        assert!(
            batch.iter().all(is_exact) || batch.iter().all(is_fuzzy),
            "exact and fuzzy lookups share a request: {batch:?}"
        );
    }
    let queries: Vec<_> = batches.iter().flatten().collect();
    let exact: Vec<_> = queries.iter().filter(|query| is_exact(query)).collect();
    assert_eq!(exact.len(), 22, "{batches:?}");
    let distinct_tvdb_ids: std::collections::HashSet<_> = exact
        .iter()
        .filter_map(|query| query.tvdb_id.clone())
        .collect();
    assert_eq!(distinct_tvdb_ids.len(), 22);
    assert!(queries.iter().any(|query| is_fuzzy(query)), "{batches:?}");
}

#[tokio::test]
async fn movie_full_scan_batches_radarr_identity_hints_at_gateway_cap() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let mut scan_hints = LibraryScanHintSet::new();
    let mut library_files = Vec::new();

    for index in 0..22 {
        let folder = movie_root.join(format!("Arr Movie {index:02} (1999)"));
        std::fs::create_dir_all(&folder).expect("create hinted movie folder");
        let movie_file = folder.join(format!("Arr Movie {index:02}.mkv"));
        std::fs::write(&movie_file, b"movie").expect("write hinted movie file");
        let file_path = movie_file.to_string_lossy().to_string();
        library_files.push(build_test_library_file(&file_path));
        scan_hints.push(LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportRadarr,
            facet: LibraryScanHintFacet::Movie,
            path_key: crate::library_scan_file_leaf_key(&file_path).expect("file leaf path key"),
            full_path_key: crate::library_scan_file_full_path_key(&file_path),
            ids: vec![
                ExternalIdHint::normalized(
                    ExternalIdProvider::Tmdb,
                    &(800_000 + index).to_string(),
                )
                .expect("normalized tmdb id"),
            ],
        });
    }

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway = Arc::new(RecordingExactIdMetadataGateway::default());
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner.set_library_files(library_files).await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movie_root, true)],
    )
    .await
    .expect("store movie root");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted movie scan");

    let projected =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    assert_eq!(
        projected.summary.as_ref().map(|summary| summary.matched),
        Some(22)
    );
    assert_eq!(metadata_gateway.detail_calls(), 0);

    // Movie discovery yields folders, so each candidate runs async NFO/dir
    // probing before it lands in the pending match queue. Under full-suite
    // load the arrival spread of the 22 candidates can exceed the 50ms
    // wall-clock flush interval (LIBRARY_SCAN_MATCH_FLUSH_INTERVAL), so the
    // match batcher may flush them across more than one gateway call. That
    // split is a scheduling artifact, not a batching regression -- every
    // candidate still fires its id-anchored exact lookup. Assert on the
    // flattened union of all batches instead of requiring a single coalesced
    // call, which is what made this test flaky.
    let batches = metadata_gateway.batch_queries().await;
    let queries: Vec<_> = batches.iter().flatten().collect();
    assert_eq!(queries.len(), 22);
    for query in &queries {
        assert_eq!(query.query, "");
        assert_eq!(query.type_hint, "movie");
        assert_eq!(query.year, None);
        assert!(query.tmdb_id.is_some());
        assert_eq!(query.imdb_id, None);
        assert_eq!(query.tvdb_id, None);
    }
    // Each candidate carries a distinct tmdb id, so the union must contain
    // exactly the 22 expected anchored lookups with none dropped or duplicated
    // across the split.
    let distinct_tmdb_ids: std::collections::HashSet<_> = queries
        .iter()
        .filter_map(|query| query.tmdb_id.clone())
        .collect();
    assert_eq!(distinct_tmdb_ids.len(), 22);

    let title_batches = metadata_gateway.title_batch_queries().await;
    assert!(!title_batches.is_empty());
    assert!(
        title_batches
            .iter()
            .all(|(_, kind, create_missing)| { kind == "movie" && *create_missing })
    );
    let titles = app
        .list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
        .await
        .expect("list movie titles");
    assert_eq!(titles.len(), 22);
    assert!(titles.iter().all(|title| {
        title
            .external_ids
            .iter()
            .any(|id| id.source.eq_ignore_ascii_case("tvdb") && !id.value.trim().is_empty())
    }));
}

#[tokio::test]
async fn movie_full_scan_creates_a_tmdb_primary_title_from_a_radarr_hint() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let movie_folder = movie_root.join("TMDB Primary Match (2020)");
    std::fs::create_dir_all(&movie_folder).expect("create movie folder");
    let movie_file = movie_folder.join("TMDB.Primary.Match.2020.mkv");
    std::fs::write(&movie_file, b"movie").expect("write movie file");
    let movie_path = movie_file.to_string_lossy().to_string();

    let mut scan_hints = LibraryScanHintSet::new();
    scan_hints.push(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportRadarr,
        facet: LibraryScanHintFacet::Movie,
        path_key: crate::library_scan_file_leaf_key(&movie_path).expect("file leaf path key"),
        full_path_key: crate::library_scan_file_full_path_key(&movie_path),
        ids: vec![
            ExternalIdHint::normalized(ExternalIdProvider::Tmdb, "7777")
                .expect("normalized tmdb id"),
        ],
    });

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway =
        Arc::new(RecordingExactIdMetadataGateway::with_tmdb_primary_movie_matches());
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(&movie_path)])
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movie_root, true)],
    )
    .await
    .expect("store movie root");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted movie scan");
    let projected =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    assert_eq!(
        projected.summary.as_ref().map(|summary| summary.matched),
        Some(1)
    );

    let title_batches = metadata_gateway.title_batch_queries().await;
    assert_eq!(title_batches.len(), 1);
    assert_eq!(title_batches[0].1, "movie");
    assert!(
        title_batches[0].2,
        "external-id matches create missing titles"
    );
    assert_eq!(title_batches[0].0.len(), 1);
    assert_eq!(title_batches[0].0[0].query, "");
    assert_eq!(title_batches[0].0[0].tmdb_id.as_deref(), Some("7777"));
    assert!(metadata_gateway.batch_queries().await.is_empty());

    let titles = app
        .list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
        .await
        .expect("list movie titles");
    assert_eq!(titles.len(), 1);
    assert!(titles[0].metadata_fetched_at.is_none());
    assert!(
        titles[0]
            .external_ids
            .iter()
            .any(|id| { id.source.eq_ignore_ascii_case("smg") && id.value == "7777" })
    );
    assert!(
        titles[0]
            .external_ids
            .iter()
            .any(|id| { id.source.eq_ignore_ascii_case("tmdb") && id.value == "7777" })
    );
    assert!(
        titles[0]
            .external_ids
            .iter()
            .any(|id| { id.source.eq_ignore_ascii_case("imdb") && id.value == "tt0077777" })
    );
    assert!(
        !titles[0]
            .external_ids
            .iter()
            .any(|id| id.source.eq_ignore_ascii_case("tvdb")),
        "TMDB-primary matches must not synthesize a TVDB id"
    );
}

/// The batched search returns SMG's full identity set for every facet, and a
/// scan-created series keeps all of it -- indexer search subjects, RSS candidate
/// indexes, notification payloads and the `externalIds` readback all read these
/// ids without checking the facet, so throwing the non-TVDB ids away left a
/// series unidentifiable everywhere downstream.
#[tokio::test]
async fn series_full_scan_keeps_every_identity_from_a_rich_gateway_match() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let folder = series_root.join("Rich Identity Show (1999)");
    std::fs::create_dir_all(&folder).expect("create hinted show folder");
    std::fs::write(folder.join("S01E01.mkv"), b"episode").unwrap();
    let folder_path = folder.to_string_lossy().to_string();

    let mut scan_hints = LibraryScanHintSet::new();
    scan_hints.push(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportSonarr,
        facet: LibraryScanHintFacet::Series,
        path_key: crate::library_scan_folder_leaf_key(&folder_path).expect("folder leaf path key"),
        full_path_key: crate::library_scan_folder_full_path_key(&folder_path),
        ids: vec![
            ExternalIdHint::normalized(ExternalIdProvider::Tvdb, "900001")
                .expect("normalized tvdb id"),
        ],
    });

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway =
        Arc::new(RecordingExactIdMetadataGateway::default().with_rich_external_ids());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![build_root_folder_entry(&series_root, true)],
    )
    .await
    .expect("store series root");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted series scan");
    let projected =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    assert_eq!(
        projected.summary.as_ref().map(|summary| summary.matched),
        Some(1)
    );

    let titles = app
        .list_titles_unpaged(&user, Some(MediaFacet::Series), None, None)
        .await
        .expect("list series titles");
    assert_eq!(titles.len(), 1);
    let mut external_ids = titles[0]
        .external_ids
        .iter()
        .map(|id| (id.source.to_ascii_lowercase(), id.value.clone()))
        .collect::<Vec<_>>();
    external_ids.sort();
    assert_eq!(
        external_ids,
        vec![
            ("imdb".to_string(), "tt0055555".to_string()),
            ("smg".to_string(), "5555".to_string()),
            ("tmdb".to_string(), "6666".to_string()),
            ("tvdb".to_string(), "900001".to_string()),
        ],
        "a scan-created series keeps every identity the gateway returned"
    );
}

/// The movie side of the same match keeps every identity SMG returned.
#[tokio::test]
async fn movie_full_scan_keeps_every_identity_from_a_rich_gateway_match() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let movie_folder = movie_root.join("TMDB Primary Match (2020)");
    std::fs::create_dir_all(&movie_folder).expect("create movie folder");
    let movie_file = movie_folder.join("TMDB.Primary.Match.2020.mkv");
    std::fs::write(&movie_file, b"movie").expect("write movie file");
    let movie_path = movie_file.to_string_lossy().to_string();

    let mut scan_hints = LibraryScanHintSet::new();
    scan_hints.push(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportRadarr,
        facet: LibraryScanHintFacet::Movie,
        path_key: crate::library_scan_file_leaf_key(&movie_path).expect("file leaf path key"),
        full_path_key: crate::library_scan_file_full_path_key(&movie_path),
        ids: vec![
            ExternalIdHint::normalized(ExternalIdProvider::Tmdb, "7777")
                .expect("normalized tmdb id"),
        ],
    });

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway = Arc::new(
        RecordingExactIdMetadataGateway::with_tmdb_primary_movie_matches().with_rich_external_ids(),
    );
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(&movie_path)])
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movie_root, true)],
    )
    .await
    .expect("store movie root");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted movie scan");
    let projected =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    assert_eq!(
        projected.summary.as_ref().map(|summary| summary.matched),
        Some(1)
    );

    let titles = app
        .list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
        .await
        .expect("list movie titles");
    assert_eq!(titles.len(), 1);
    let mut external_ids = titles[0]
        .external_ids
        .iter()
        .map(|id| (id.source.to_ascii_lowercase(), id.value.clone()))
        .collect::<Vec<_>>();
    external_ids.sort();
    assert_eq!(
        external_ids,
        vec![
            ("imdb".to_string(), "tt0077777".to_string()),
            ("smg".to_string(), "7777".to_string()),
            ("tmdb".to_string(), "7777".to_string()),
            ("tvdb".to_string(), "444444".to_string()),
        ],
        "a scan-created movie keeps every identity the gateway returned"
    );
}

#[tokio::test]
async fn movie_full_scan_batches_unhinted_fuzzy_candidates_at_gateway_cap() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let mut library_files = Vec::new();
    let titles = [
        "Amber Harbor",
        "Blue Orchard",
        "Copper Lantern",
        "Distant Meadow",
        "Emerald Signal",
        "Frosted Avenue",
        "Golden Trellis",
        "Hidden Valley",
        "Ivory Station",
        "Jade Horizon",
        "Kindred Bridge",
        "Lunar Garden",
        "Marble Echo",
        "Northern Arcade",
        "Opal Junction",
        "Pacific Ember",
        "Quiet Meridian",
        "River Anthem",
        "Silver Plateau",
        "Timber Bloom",
        "Umber Skyline",
        "Velvet Harbor",
    ];

    for title in titles {
        let folder = movie_root.join(format!("Fuzzy Movie {title} (1999)"));
        std::fs::create_dir_all(&folder).expect("create fuzzy movie folder");
        let movie_file = folder.join(format!("Fuzzy Movie {title}.mkv"));
        std::fs::write(&movie_file, b"movie").expect("write fuzzy movie file");
        library_files.push(build_test_library_file(
            movie_file.to_string_lossy().as_ref(),
        ));
    }

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway = Arc::new(RecordingExactIdMetadataGateway::default());
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner.set_library_files(library_files).await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movie_root, true)],
    )
    .await
    .expect("store movie root");

    let session = app
        .trigger_library_scan_by_id(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .expect("trigger unhinted movie scan");

    wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
        matches!(
            session.status,
            LibraryScanStatus::Completed | LibraryScanStatus::Warning
        )
    })
    .await;

    // Same flush-timer split as the hinted sibling above: movie folders run
    // async NFO/dir probing before entering the pending match queue, so under
    // load the 22 fuzzy candidates can be flushed across more than one gateway
    // call. Assert on the flattened union rather than a single coalesced call.
    let batches = metadata_gateway.batch_queries().await;
    let queries: Vec<_> = batches.iter().flatten().collect();
    assert_eq!(queries.len(), 22);
    assert!(queries.iter().all(|query| {
        !query.query.trim().is_empty()
            && query.type_hint == "movie"
            && query.imdb_id.is_none()
            && query.tmdb_id.is_none()
            && query.tvdb_id.is_none()
    }));
    // Each fuzzy candidate comes from a distinctly named folder, so the union
    // must hold exactly 22 distinct title queries with none lost across the
    // split.
    let distinct_titles: std::collections::HashSet<_> =
        queries.iter().map(|query| query.query.trim()).collect();
    assert_eq!(distinct_titles.len(), 22);

    let title_batches = metadata_gateway.title_batch_queries().await;
    assert!(!title_batches.is_empty());
    assert!(
        title_batches
            .iter()
            .all(|(_, kind, create_missing)| { kind == "movie" && !create_missing })
    );
}

#[tokio::test]
async fn movie_full_scan_marks_title_match_total_known_before_completion() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    std::fs::create_dir_all(&movie_root).expect("create movie root");
    let movie_folder = movie_root.join("Unknown One (2020)");
    std::fs::create_dir(&movie_folder).expect("create movie folder");
    let movie_path = movie_folder.join("Unknown.One.2020.mkv");
    std::fs::write(&movie_path, b"movie").expect("seed movie");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            movie_root.to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )])
        .await;
    let metadata_gateway = Arc::new(BlockingBatchMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    let session_id = "movie-title-match-known-before-complete";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Movie,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    metadata_gateway.wait_for_batch_search().await;

    let projected = wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
        session.found_titles == 1 && session.title_match_total_known
    })
    .await;
    assert_eq!(projected.title_match_progress.total, 1);
    assert_eq!(projected.title_match_progress.completed, 0);
    assert!(projected.summary.is_none());

    metadata_gateway.release();

    let summary = handle
        .await
        .expect("join movie full scan task")
        .expect("movie full scan should complete");
    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.unmatched, 1);
}

#[tokio::test]
async fn movie_full_scan_completes_title_match_while_inventory_walk_is_blocked() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let movie_folder = movie_root.join("Blocked Movie (2024)");
    std::fs::create_dir_all(&movie_folder).expect("create movie folder");
    let movie_file = movie_folder.join("Blocked.Movie.2024.mkv");
    std::fs::write(&movie_file, b"movie").expect("write movie file");

    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    scanner
        .set_directory_files(
            &movie_folder,
            vec![build_test_library_file(
                movie_file.to_string_lossy().as_ref(),
            )],
        )
        .await;
    scanner.block_directory(&movie_folder).await;

    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(FixedBatchSearchMetadataGateway {
            results: vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "445566".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Blocked Movie".to_string(),
                year: Some(2024),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        }),
    );
    let app = app.with_test_overrides(|builder| builder.with_library_scanner(scanner.clone()));
    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movie_root, true)],
    )
    .await
    .expect("store movie root");

    let session = app
        .trigger_library_scan_by_id(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .expect("trigger blocked-inventory movie scan");

    // The candidate's recursive inventory walk is held; title evidence and
    // SMG matching must complete anyway.
    scanner.wait_for_blocked_directory_scan().await;
    let projected =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            session.title_match_total_known && session.title_match_progress.completed >= 1
        })
        .await;
    assert_eq!(projected.title_match_progress.total, 1);
    assert!(
        !projected.file_total_known,
        "media total must stay unknown while a matched candidate's inventory is pending"
    );
    assert!(projected.summary.is_none());

    scanner.release_blocked_directory_scans().await;

    let completed =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    let summary = completed.summary.expect("completed scan summary");
    assert_eq!(summary.matched, 1);
    assert_eq!(summary.unmatched, 0);
}

#[tokio::test]
async fn multi_root_full_scan_counts_media_from_every_root() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let roots = [
        tempdir.path().join("movies-a"),
        tempdir.path().join("movies-b"),
    ];
    for root in &roots {
        std::fs::create_dir_all(root).unwrap();
    }
    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    let (base_app, user, _) =
        bootstrap_movie_scan_app(&roots[0], Vec::new(), Arc::new(EmptySearchMetadataGateway)).await;
    let app = base_app.with_test_overrides(|builder| builder.with_library_scanner(scanner.clone()));
    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&roots[0], true),
            build_root_folder_entry(&roots[1], false),
        ],
    )
    .await
    .unwrap();
    for (index, root) in roots.iter().enumerate() {
        let label = format!("scan-item-{index}");
        let folder = root.join(&label);
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Vec::new();
        for part in 0..=index {
            let file = folder.join(format!("{label}-{part}.mkv"));
            std::fs::write(&file, b"scan").unwrap();
            files.push(build_test_library_file(file.to_string_lossy().as_ref()));
        }
        scanner.set_directory_files(&folder, files).await;
        create_movie_title_with_folder(&app, &user, &label, &folder).await;
        if index == 1 {
            scanner.block_directory(&folder).await;
        }
    }
    let session = app
        .trigger_library_scan_by_id(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .unwrap();
    scanner.wait_for_blocked_directory_scan().await;
    let between_roots =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            session.file_progress.completed == 1
        })
        .await;
    assert_eq!(between_roots.file_progress.total, 1);
    assert!(!between_roots.file_total_known);
    assert!(!between_roots.status.is_terminal());
    scanner.release_blocked_directory_scans().await;
    let completed =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            session.status.is_terminal()
        })
        .await;
    assert_eq!(completed.status, LibraryScanStatus::Completed);
    assert!(completed.file_total_known);
    assert_eq!(completed.file_progress.total, 3);
    assert_eq!(completed.file_progress.completed, 3);
    assert_eq!(completed.file_progress.failed, 0);
    assert_eq!(completed.found_titles, 2);
}

#[tokio::test]
async fn movie_full_scan_marks_exact_media_total_before_blocked_analysis_finishes() {
    const ITEM_COUNT: usize = 90;

    let tempdir = tempfile::tempdir().expect("tempdir");
    let scan_root = tempdir.path().join("scan-root");
    std::fs::create_dir_all(&scan_root).expect("create scan root");

    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    let (base_app, user, _) =
        bootstrap_movie_scan_app(&scan_root, Vec::new(), Arc::new(EmptySearchMetadataGateway))
            .await;
    let blocking_analyzer = Arc::new(BlockingMediaAnalyzer::default());
    blocking_analyzer.block();
    let app = base_app.with_test_overrides(|builder| {
        builder
            .with_library_scanner(scanner.clone())
            .with_media_analyzer(blocking_analyzer.clone())
    });

    for index in 0..ITEM_COUNT {
        let item_label = format!("scan-item-{index:03}");
        let item_folder = scan_root.join(&item_label);
        std::fs::create_dir_all(&item_folder).expect("create scan item folder");
        let item_file = item_folder.join(format!("{item_label}.mkv"));
        std::fs::write(&item_file, b"scan").expect("write scan item file");
        scanner
            .set_directory_files(
                &item_folder,
                vec![build_test_library_file(
                    item_file.to_string_lossy().as_ref(),
                )],
            )
            .await;
        create_movie_title_with_folder(&app, &user, &item_label, item_folder.as_path()).await;
    }

    let session_id = "scan-exact-total-before-analysis-complete";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Movie,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    blocking_analyzer
        .wait_for_active_analysis(crate::GLOBAL_LIBRARY_SCAN_ANALYSIS_CONCURRENCY)
        .await;
    assert_eq!(
        blocking_analyzer.max_active_calls(),
        crate::GLOBAL_LIBRARY_SCAN_ANALYSIS_CONCURRENCY
    );
    let projected = wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
        session.file_total_known && session.file_progress.total == ITEM_COUNT
    })
    .await;
    assert_eq!(projected.file_progress.total, ITEM_COUNT);
    assert_eq!(projected.file_progress.completed, 0);
    assert_eq!(projected.file_progress.failed, 0);
    assert!(projected.title_match_total_known);
    assert!(!projected.status.is_terminal());

    blocking_analyzer.release();
    let summary = handle
        .await
        .expect("join movie full scan task")
        .expect("movie full scan should complete");
    assert_eq!(summary.scanned, ITEM_COUNT);
}

#[tokio::test]
async fn movie_full_scan_streams_completed_final_hydration_chunks_into_analysis() {
    const ITEM_COUNT: usize = 25;

    let tempdir = tempfile::tempdir().expect("tempdir");
    let scan_root = tempdir.path().join("scan-root");
    std::fs::create_dir_all(&scan_root).expect("create scan root");

    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    let metadata_gateway = Arc::new(BlockingBulkHydrationMetadataGateway::default());
    let (base_app, user, _) =
        bootstrap_movie_scan_app(&scan_root, Vec::new(), metadata_gateway.clone()).await;
    let blocking_analyzer = Arc::new(BlockingMediaAnalyzer::default());
    blocking_analyzer.block();
    let app = base_app.with_test_overrides(|builder| {
        builder
            .with_library_scanner(scanner.clone())
            .with_media_analyzer(blocking_analyzer.clone())
    });

    for index in 0..ITEM_COUNT {
        let item_label = format!("scan-item-{index:03}");
        let item_folder = scan_root.join(&item_label);
        std::fs::create_dir_all(&item_folder).expect("create scan item folder");
        let item_file = item_folder.join(format!("{item_label}.mkv"));
        std::fs::write(&item_file, b"scan").expect("write scan item file");
        scanner
            .set_directory_files(
                &item_folder,
                vec![build_test_library_file(
                    item_file.to_string_lossy().as_ref(),
                )],
            )
            .await;

        let mut title = make_due_hydration_title(
            &format!("scan-title-{index:03}"),
            MediaFacet::Movie,
            90_000 + index as i64,
        );
        title.name = item_label;
        title.folder_path = Some(item_folder.to_string_lossy().to_string());
        let title = app
            .services
            .catalog
            .titles
            .create(title)
            .await
            .expect("seed due-hydration movie title");
        app.services
            .catalog
            .titles
            .set_folder_path(&title.id, item_folder.to_string_lossy().as_ref())
            .await
            .expect("set movie folder path");
    }

    let session_id = "scan-final-hydration-streams-to-analysis";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Movie,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    metadata_gateway.wait_for_bulk_calls(2).await;
    let projected = wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
        session.file_total_known && session.file_progress.total == ITEM_COUNT
    })
    .await;
    assert_eq!(projected.file_progress.completed, 0);
    assert_eq!(projected.file_progress.failed, 0);
    assert!(!projected.status.is_terminal());

    metadata_gateway.release_through(1);
    blocking_analyzer.wait_for_analysis().await;
    assert!(
        blocking_analyzer.max_active_calls() > 0,
        "first completed hydration chunk should stream into media analysis before later chunks finish"
    );

    metadata_gateway.release_all();
    blocking_analyzer.release();
    let summary = handle
        .await
        .expect("join movie full scan task")
        .expect("movie full scan should complete");
    assert_eq!(summary.scanned, ITEM_COUNT);
    assert_eq!(summary.matched, ITEM_COUNT);
}

#[tokio::test]
async fn movie_full_scan_of_empty_library_completes_with_deterministic_zero_totals() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    std::fs::create_dir_all(&movie_root).expect("create empty movie root");

    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway = Arc::new(RecordingExactIdMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );
    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movie_root, true)],
    )
    .await
    .expect("store movie root");

    let session = app
        .trigger_library_scan_by_id(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .expect("trigger empty movie scan");

    let completed =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;

    assert!(completed.title_match_total_known);
    assert_eq!(completed.title_match_progress.total, 0);
    assert_eq!(completed.file_progress.total, 0);
    let summary = completed.summary.expect("empty scan summary");
    assert_eq!(summary.scanned, 0);
    assert!(
        metadata_gateway.batch_queries().await.is_empty(),
        "an empty library must not issue SMG lookups"
    );
}

#[tokio::test]
async fn movie_full_scan_by_id_uses_selected_library_scope() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let default_root = tempdir.path().join("default-movies");
    let selected_root = tempdir.path().join("selected-movies");
    let default_title_dir = default_root.join("Default Movie (2025)");
    let selected_title_dir = selected_root.join("Selected Movie (2026)");
    std::fs::create_dir_all(&default_title_dir).expect("create default movie folder");
    std::fs::create_dir_all(&selected_title_dir).expect("create selected movie folder");
    let default_file = default_title_dir.join("Default.Movie.2025.mkv");
    let selected_file = selected_title_dir.join("Selected.Movie.2026.mkv");
    std::fs::write(&default_file, b"default movie").expect("write default movie");
    std::fs::write(&selected_file, b"selected movie").expect("write selected movie");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            default_root.to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (base_app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items,
        Arc::new(HydratingMovieSearchGateway {
            search_item: MetadataSearchItem {
                is_adult: false,
                tvdb_id: "778899".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Selected Movie".to_string(),
                year: Some(2026),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into()],
            },
            movie: make_movie_metadata(778899, "Selected Movie"),
        }),
    );
    base_app
        .reconcile_default_library_roots()
        .await
        .expect("reconcile default movie root");
    let selected_library = base_app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Selected Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: selected_root.to_string_lossy().to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create selected movie library");

    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    scanner
        .set_directory_files(
            &default_title_dir,
            vec![build_test_library_file(
                default_file.to_string_lossy().as_ref(),
            )],
        )
        .await;
    scanner
        .set_directory_files(
            &selected_title_dir,
            vec![build_test_library_file(
                selected_file.to_string_lossy().as_ref(),
            )],
        )
        .await;
    let app = base_app.with_test_overrides(|builder| {
        builder
            .with_library_scanner(scanner.clone())
            .with_media_analyzer(Arc::new(CountingValidMediaAnalyzer::default()))
    });

    let session = app
        .trigger_library_scan_by_id(&user, &selected_library.id)
        .await
        .expect("trigger selected movie library scan");
    assert_eq!(
        session.library_id.as_deref(),
        Some(selected_library.id.as_str())
    );
    let completed =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;

    assert_eq!(
        scanner.scanned_directories().await,
        vec![selected_title_dir.to_string_lossy().to_string()]
    );
    assert_eq!(
        completed.library_id.as_deref(),
        Some(selected_library.id.as_str())
    );
    assert_eq!(completed.found_titles, 1);
    assert_eq!(completed.title_match_progress.total, 1);
    assert_eq!(completed.file_progress.total, 1);
    let summary = completed.summary.expect("selected library scan summary");
    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.matched, 1);

    let stored_titles = titles.store.lock().await.clone();
    assert_eq!(stored_titles.len(), 1);
    let selected_title = &stored_titles[0];
    assert_eq!(selected_title.name, "Selected Movie");
    assert_eq!(selected_title.library_id, selected_library.id);
    assert_eq!(selected_title.root_folder_id, selected_library.roots[0].id);
    assert_eq!(
        selected_title.folder_path.as_deref(),
        Some(selected_title_dir.to_string_lossy().as_ref())
    );
    let media_files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&selected_title.id)
        .await
        .expect("list selected movie media files");
    assert_eq!(media_files.len(), 1);
    assert_eq!(media_files[0].file_path, selected_file.to_string_lossy());
    assert!(stored_titles.iter().all(|title| {
        title.library_id != scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
    }));
}

#[tokio::test]
async fn movie_full_scan_ignores_empty_folder_until_media_arrives() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let empty_folder = movie_root.join("scan-item-empty");
    std::fs::create_dir_all(&empty_folder).expect("create empty movie folder");

    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    scanner.set_directory_files(&empty_folder, Vec::new()).await;
    let (base_app, user, _) = bootstrap_movie_scan_app(
        &movie_root,
        Vec::new(),
        Arc::new(FixedBatchSearchMetadataGateway {
            results: vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "667788".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "scan-item-empty".to_string(),
                year: None,
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into()],
            }],
        }),
    )
    .await;
    let app = base_app.with_test_overrides(|builder| builder.with_library_scanner(scanner.clone()));

    let session = app
        .trigger_library_scan_by_id(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .expect("trigger movie scan with empty folder");
    let completed =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    let summary = completed.summary.expect("scan summary");
    assert_eq!(summary.scanned, 0);
    assert_eq!(summary.matched, 0);
    assert_eq!(summary.skipped, 0);
    assert_eq!(summary.unmatched, 0);
    assert!(completed.file_total_known);
    assert_eq!(completed.file_progress.total, 0);
    assert_eq!(completed.file_progress.completed, 0);
    assert_eq!(completed.file_progress.failed, 0);

    let pending = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("pending imports");
    assert_eq!(pending.total, 0);
    let ignored = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Ignored,
            50,
            0,
        )
        .await
        .expect("ignored imports");
    assert_eq!(ignored.total, 0);

    let counts = app
        .pending_import_counts(&user)
        .await
        .expect("pending import counts");
    assert_eq!(counts.movie, 0);

    let movie_file = empty_folder.join("scan-item-empty.mkv");
    std::fs::write(&movie_file, b"movie").expect("write movie file");
    scanner
        .set_directory_files(
            &empty_folder,
            vec![build_test_library_file(
                movie_file.to_string_lossy().as_ref(),
            )],
        )
        .await;
    let second_session = app
        .trigger_library_scan_by_id(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .expect("trigger movie scan after adding media file");
    let second_completed = wait_for_projected_library_scan_session_matching(
        &app,
        &second_session.session_id,
        |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        },
    )
    .await;
    assert_eq!(
        second_completed
            .summary
            .as_ref()
            .map(|summary| summary.matched),
        Some(1)
    );
    let ignored_after_success = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Ignored,
            50,
            0,
        )
        .await
        .expect("ignored imports after successful match");
    assert_eq!(ignored_after_success.total, 0);
}

#[tokio::test]
async fn movie_full_scan_ignores_empty_folder_without_creating_pending_import() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let empty_folder = movie_root.join("scan-item-unmatched (2024)");
    std::fs::create_dir_all(&empty_folder).expect("create empty movie folder");

    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    scanner.set_directory_files(&empty_folder, Vec::new()).await;
    let (base_app, user, _) = bootstrap_movie_scan_app(
        &movie_root,
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let app = base_app.with_test_overrides(|builder| builder.with_library_scanner(scanner.clone()));

    let session = app
        .trigger_library_scan_by_id(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )
        .await
        .expect("trigger empty unmatched movie scan");
    let completed =
        wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    let summary = completed.summary.expect("scan summary");
    assert_eq!(summary.scanned, 0);
    assert_eq!(summary.matched, 0);
    assert_eq!(summary.unmatched, 0);
    assert_eq!(summary.skipped, 0);
    assert!(completed.file_total_known);
    assert_eq!(completed.file_progress.total, 0);

    let pending = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("pending imports");
    assert_eq!(pending.total, 0);

    let ignored = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Ignored,
            50,
            0,
        )
        .await
        .expect("ignored imports");
    assert_eq!(ignored.total, 0);
}

/// A file whose metadata cannot be read is recorded as an ignored item. A
/// file with nothing at its name is not: it is judged as one not found.
#[cfg(unix)]
#[tokio::test]
async fn title_scan_records_unreadable_file_skip_as_ignored_pending_import() {
    use std::os::unix::fs::PermissionsExt;

    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let title_folder = series_root.join("scan-title");
    let locked = title_folder.join("Season 01");
    std::fs::create_dir_all(&locked).expect("create title folder");
    let missing_file = locked.join("scan-title - S01E01.mkv");
    std::fs::write(&missing_file, b"episode").expect("write episode");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    struct Unlock(PathBuf);
    impl Drop for Unlock {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }
    let _unlock = Unlock(locked.clone());
    if std::fs::metadata(&missing_file).is_ok() {
        // Permissions do not bind this user.
        return;
    }
    let gone_file = title_folder.join("scan-title - S01E02.mkv");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "scan-title".to_string(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..NewTitle::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_folder.to_string_lossy().as_ref())
        .await
        .expect("set title folder");
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");

    let summary = app
        .scan_title_library_with_discovered_files(
            &user,
            title.clone(),
            vec![
                build_test_library_file(missing_file.to_string_lossy().as_ref()),
                build_test_library_file(gone_file.to_string_lossy().as_ref()),
            ],
        )
        .await
        .expect("title scan should complete with skipped unreadable file");
    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.skipped, 1);

    let pending = app
        .pending_imports(
            &user,
            MediaFacet::Series,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("pending imports");
    assert_eq!(pending.total, 0);
    let ignored = app
        .pending_imports(
            &user,
            MediaFacet::Series,
            None,
            PendingImportStatus::Ignored,
            50,
            0,
        )
        .await
        .expect("ignored imports");
    assert_eq!(ignored.total, 1);
    assert_eq!(ignored.items[0].status, PendingImportStatus::Ignored);
    assert_eq!(
        ignored.items[0].title_id.as_deref(),
        Some(title.id.as_str())
    );
    assert_eq!(
        ignored.items[0].path,
        missing_file.to_string_lossy().to_string()
    );
    assert_eq!(
        ignored.items[0].reason,
        crate::LibraryScanReason::SkippedFileMetadataUnreadable.into()
    );
}

#[tokio::test]
async fn series_full_scan_marks_title_match_total_known_before_completion() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    std::fs::create_dir_all(series_root.join("Unknown Show (2020)")).expect("create series folder");
    std::fs::write(
        series_root.join("Unknown Show (2020)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;

    let metadata_gateway = Arc::new(BlockingBatchMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy series root");

    let session_id = "series-title-match-known-before-complete";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    metadata_gateway.wait_for_batch_search().await;

    let projected = wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
        session.found_titles == 1 && session.title_match_total_known
    })
    .await;
    assert_eq!(projected.title_match_progress.total, 1);
    assert_eq!(projected.title_match_progress.completed, 0);
    assert!(projected.summary.is_none());

    metadata_gateway.release();

    let summary = handle
        .await
        .expect("join series full scan task")
        .expect("series full scan should complete");
    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.unmatched, 1);
}

#[tokio::test]
async fn series_full_scan_starts_immediate_title_walk_before_blocked_metadata_lookup_finishes() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let known_folder = series_root.join("Known Show (2020)");
    let unknown_folder = series_root.join("Unknown Show (2021)");
    let known_season = known_folder.join("Season 01");
    std::fs::create_dir_all(&known_season).expect("create known show season");
    std::fs::create_dir_all(&unknown_folder).expect("create unknown show folder");
    std::fs::write(unknown_folder.join("S01E01.mkv"), b"episode").unwrap();
    let known_file = known_season.join("Known Show - S01E01.mkv");
    std::fs::write(&known_file, b"episode").expect("write known episode");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;
    let metadata_gateway = Arc::new(BlockingBatchMetadataGateway::default());
    let notifying_scanner = Arc::new(NotifyingLibraryScanner::default());
    notifying_scanner
        .set_library_files(build_test_library_files(&[known_file.as_path()]))
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );
    let app =
        app.with_test_overrides(|builder| builder.with_library_scanner(notifying_scanner.clone()));
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy series root");
    app.add_title(
        &user,
        NewTitle {
            name: "Known Show".into(),
            facet: MediaFacet::Series,
            monitored: true,
            tags: vec![],
            external_ids: vec![],
            min_availability: None,
            year: Some(2020),
            ..Default::default()
        },
    )
    .await
    .expect("create existing series title");

    let session_id = "series-immediate-walk-before-metadata";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    metadata_gateway.wait_for_batch_search().await;
    notifying_scanner.wait_for_directory_scan().await;
    metadata_gateway.release();

    let summary = handle
        .await
        .expect("join series full scan task")
        .expect("series full scan should complete");
    assert_eq!(summary.scanned, 2);
    assert_eq!(summary.matched, 1);
    assert_eq!(summary.unmatched, 1);
}

#[tokio::test]
async fn series_full_scan_marks_media_total_known_after_enumeration_before_analysis_finishes() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let known_folder = series_root.join("Known Show (2020)");
    let known_season = known_folder.join("Season 01");
    std::fs::create_dir_all(&known_season).expect("create known show season");
    let known_file = known_season.join("Known Show - S01E01.mkv");
    std::fs::write(&known_file, b"episode").expect("write known episode");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;
    let notifying_scanner = Arc::new(NotifyingLibraryScanner::default());
    notifying_scanner
        .set_library_files(build_test_library_files(&[known_file.as_path()]))
        .await;
    let blocking_analyzer = Arc::new(BlockingMediaAnalyzer::default());
    blocking_analyzer.block();

    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    let app = app.with_test_overrides(|builder| {
        builder
            .with_library_scanner(notifying_scanner.clone())
            .with_media_analyzer(blocking_analyzer.clone())
    });
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Known Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                year: Some(2020),
                ..Default::default()
            },
        )
        .await
        .expect("create existing series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, known_folder.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    app.services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: Some("2020-01-01".to_string()),
            duration_seconds: Some(420),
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
            created_at: Utc::now(),
        })
        .await
        .expect("create episode");

    let session_id = "series-media-known-before-analysis-complete";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    notifying_scanner.wait_for_directory_scan().await;
    blocking_analyzer.wait_for_analysis().await;

    let projected = wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
        session.file_total_known && session.file_progress.total == 1
    })
    .await;
    assert_eq!(projected.file_progress.total, 1);
    assert_eq!(projected.file_progress.completed, 0);
    assert_eq!(projected.file_progress.failed, 0);
    assert!(!projected.status.is_terminal());

    blocking_analyzer.release();

    let summary = handle
        .await
        .expect("join series full scan task")
        .expect("series full scan should complete");
    assert_eq!(summary.scanned, 1);
}

#[tokio::test]
async fn series_full_scan_starts_media_analysis_while_later_enumeration_is_pending() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let fast_folder = series_root.join("Fast Show (2020)");
    let fast_season = fast_folder.join("Season 01");
    let slow_folder = series_root.join("Slow Show (2020)");
    let slow_season = slow_folder.join("Season 01");
    std::fs::create_dir_all(&fast_season).expect("create fast show season");
    std::fs::create_dir_all(&slow_season).expect("create slow show season");
    let fast_file = fast_season.join("Fast Show - S01E01.mkv");
    let slow_file = slow_season.join("Slow Show - S01E01.mkv");
    std::fs::write(&fast_file, b"episode").expect("write fast episode");
    std::fs::write(&slow_file, b"episode").expect("write slow episode");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;
    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    scanner
        .set_library_files(build_test_library_files(&[
            fast_file.as_path(),
            slow_file.as_path(),
        ]))
        .await;
    scanner
        .set_directory_files(
            &fast_folder,
            build_test_library_files(&[fast_file.as_path()]),
        )
        .await;
    scanner
        .set_directory_files(
            &slow_folder,
            build_test_library_files(&[slow_file.as_path()]),
        )
        .await;
    scanner.block_directory(&slow_folder).await;
    let blocking_analyzer = Arc::new(BlockingMediaAnalyzer::default());
    blocking_analyzer.block();

    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    let app = app.with_test_overrides(|builder| {
        builder
            .with_library_scanner(scanner.clone())
            .with_media_analyzer(blocking_analyzer.clone())
    });
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy series root");

    for (name, folder) in [
        ("Fast Show", fast_folder.as_path()),
        ("Slow Show", slow_folder.as_path()),
    ] {
        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: name.into(),
                    facet: MediaFacet::Series,
                    monitored: true,
                    tags: vec![],
                    external_ids: vec![],
                    min_availability: None,
                    year: Some(2020),
                    ..Default::default()
                },
            )
            .await
            .expect("create existing series title");
        app.services
            .catalog
            .titles
            .set_folder_path(&title.id, folder.to_string_lossy().as_ref())
            .await
            .expect("set series folder path");
        let season = app
            .services
            .catalog
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type: CollectionType::Season,
                collection_index: "1".to_string(),
                label: Some("Season 1".to_string()),
                ordered_path: None,
                narrative_order: Some("1".to_string()),
                first_episode_number: Some("1".to_string()),
                last_episode_number: Some("1".to_string()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create season");
        app.services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some("1".to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some("S01E01".to_string()),
                title: Some("Pilot".to_string()),
                air_date: Some("2020-01-01".to_string()),
                duration_seconds: Some(420),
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
                created_at: Utc::now(),
            })
            .await
            .expect("create episode");
    }

    let session_id = "series-analysis-before-enumeration-drain";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    scanner.wait_for_blocked_directory_scan().await;
    blocking_analyzer.wait_for_analysis().await;

    let projected = wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
        !session.file_total_known && session.file_progress.total == 1
    })
    .await;
    assert_eq!(projected.file_progress.total, 1);
    assert_eq!(projected.file_progress.completed, 0);
    assert!(!projected.status.is_terminal());

    scanner.release_blocked_directory_scans().await;
    blocking_analyzer.release();

    let summary = handle
        .await
        .expect("join series full scan task")
        .expect("series full scan should complete");
    assert_eq!(summary.scanned, 2);
}

#[tokio::test]
async fn multi_root_full_scan_waits_for_final_root_to_mark_totals_known() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root_one = tempdir.path().join("series-a");
    let root_two = tempdir.path().join("series-b");
    std::fs::create_dir_all(root_one.join("Unknown Show One (2020)"))
        .expect("create first series folder");
    std::fs::create_dir_all(root_two.join("Unknown Show Two (2021)"))
        .expect("create second series folder");

    std::fs::write(
        root_one.join("Unknown Show One (2020)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();
    std::fs::write(
        root_two.join("Unknown Show Two (2021)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();
    let settings = Arc::new(StoredSettingsRepo::default());
    let metadata_gateway = Arc::new(BlockingBatchMetadataGateway::blocking_calls(&[1, 2]));
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![
            build_root_folder_entry(&root_one, true),
            build_root_folder_entry(&root_two, false),
        ],
    )
    .await
    .expect("store series roots");

    let session_id = "series-multi-root-title-match-known";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    metadata_gateway.wait_for_batch_search_calls(1).await;

    let first_root_projected =
        wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
            session.found_titles == 1
        })
        .await;
    assert!(!first_root_projected.title_match_total_known);

    metadata_gateway.release_through(1);
    metadata_gateway.wait_for_batch_search_calls(2).await;

    let final_root_projected =
        wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
            session.found_titles == 2 && session.title_match_total_known
        })
        .await;
    assert_eq!(final_root_projected.title_match_progress.total, 2);
    assert!(!final_root_projected.metadata_total_known);
    assert!(!final_root_projected.file_total_known);
    assert!(final_root_projected.summary.is_none());

    metadata_gateway.release();

    let summary = handle
        .await
        .expect("join multi-root full scan task")
        .expect("multi-root full scan should complete");
    assert_eq!(summary.scanned, 2);
    assert_eq!(summary.unmatched, 2);
}

#[tokio::test]
async fn additive_scan_keeps_title_match_total_unknown_until_completion() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    std::fs::create_dir_all(series_root.join("Unknown Show (2020)")).expect("create series folder");
    std::fs::write(
        series_root.join("Unknown Show (2020)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;

    let metadata_gateway = Arc::new(BlockingBatchMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );
    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        vec![LibraryRootDraft {
            id: None,
            path: series_root.to_string_lossy().to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("store series library roots");

    let session_id = "series-additive-title-match-stays-unknown";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .background_library_refresh_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                session_id,
            )
            .await
    });

    metadata_gateway.wait_for_batch_search().await;

    let projected = wait_for_projected_library_scan_session_matching(&app, session_id, |session| {
        session.found_titles == 1
    })
    .await;
    assert!(!projected.title_match_total_known);

    metadata_gateway.release();

    let summary = handle
        .await
        .expect("join additive scan task")
        .expect("additive scan should complete");
    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.unmatched, 1);
}

#[tokio::test]
async fn movie_full_scan_skips_invalid_roots_and_finishes_warning() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let valid_root = tempdir.path().join("movies-valid");
    let invalid_root = tempdir.path().join("movies-missing");
    std::fs::create_dir_all(&valid_root).expect("create valid movie root");
    let movie_folder = valid_root.join("Unknown One (2020)");
    std::fs::create_dir(&movie_folder).expect("create movie folder");
    std::fs::write(movie_folder.join("Unknown.One.2020.mkv"), b"movie-one").expect("seed movie");

    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&valid_root, true),
            build_root_folder_entry(&invalid_root, false),
        ],
    )
    .await
    .expect("store movie roots");

    let session_id = "movie-invalid-root-warning";
    let summary = app
        .scan_library_with_tracking(
            &user,
            MediaFacet::Movie,
            Some(session_id.to_string()),
            LibraryScanMode::Full,
        )
        .await
        .expect("movie full scan with invalid root");

    assert_eq!(summary.scanned, 1);
    assert_eq!(summary.unmatched, 1);
    assert_eq!(summary.skipped, 1);

    let projected =
        crate::library_scan_coordinator::load_projected_library_scan_session(&app, session_id)
            .await
            .expect("projected session")
            .expect("session snapshot");
    assert_eq!(projected.found_titles, 1);
    assert_eq!(projected.status, LibraryScanStatus::Warning);
}

#[tokio::test]
async fn background_refresh_movies_scans_all_configured_roots() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root_one = tempdir.path().join("movies-a");
    let root_two = tempdir.path().join("movies-b");
    std::fs::create_dir_all(&root_one).expect("create movie root one");
    std::fs::create_dir_all(&root_two).expect("create movie root two");
    let movie_one = root_one.join("Unknown One (2020)");
    let movie_two = root_two.join("Unknown Two (2021)");
    std::fs::create_dir(&movie_one).expect("create movie one folder");
    std::fs::create_dir(&movie_two).expect("create movie two folder");
    std::fs::write(movie_one.join("Unknown.One.2020.mkv"), b"movie-one").expect("seed movie one");
    std::fs::write(movie_two.join("Unknown.Two.2021.mkv"), b"movie-two").expect("seed movie two");

    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );

    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        vec![
            LibraryRootDraft {
                id: None,
                path: root_one.to_string_lossy().to_string(),
                is_default: true,
            },
            LibraryRootDraft {
                id: None,
                path: root_two.to_string_lossy().to_string(),
                is_default: false,
            },
        ],
    )
    .await
    .expect("store movie roots");

    let session_id = "movie-multi-root-refresh";
    let summary = app
        .background_library_refresh_with_tracking(&user, MediaFacet::Movie, session_id)
        .await
        .expect("movie background refresh");

    assert_eq!(summary.scanned, 2);
    assert_eq!(summary.unmatched, 2);

    let projected =
        crate::library_scan_coordinator::load_projected_library_scan_session(&app, session_id)
            .await
            .expect("projected session")
            .expect("session snapshot");
    assert_eq!(projected.found_titles, 2);
}

#[tokio::test]
async fn cancel_full_library_scan_with_in_flight_title_walk_drains_executor_permits() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let known_folder = series_root.join("Known Show (2020)");
    let known_season = known_folder.join("Season 01");
    std::fs::create_dir_all(&known_season).expect("create known show season");
    let known_file = known_season.join("Known Show - S01E01.mkv");
    std::fs::write(&known_file, b"episode").expect("write known episode");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;
    let notifying_scanner = Arc::new(NotifyingLibraryScanner::default());
    notifying_scanner
        .set_library_files(build_test_library_files(&[known_file.as_path()]))
        .await;
    notifying_scanner.block_directory_scans();
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    let app =
        app.with_test_overrides(|builder| builder.with_library_scanner(notifying_scanner.clone()));
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy series root");
    app.add_title(
        &user,
        NewTitle {
            name: "Known Show".into(),
            facet: MediaFacet::Series,
            monitored: true,
            tags: vec![],
            external_ids: vec![],
            min_availability: None,
            year: Some(2020),
            ..Default::default()
        },
    )
    .await
    .expect("create existing series title");

    let session_id = "cancel-in-flight-title-walk";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    notifying_scanner.wait_for_directory_scan().await;
    let cancel_result = app
        .cancel_library_scan(&user, session_id)
        .await
        .expect("cancel full library scan");
    assert!(cancel_result.accepted);

    let summary = timeout(TEST_WAIT_DEADLINE, handle)
        .await
        .expect("scan task should drain after cancellation")
        .expect("join canceled scan task")
        .expect("canceled scan task should not error");
    assert_eq!(summary.matched, 1);
    notifying_scanner.release_directory_scans();

    let projected =
        crate::library_scan_coordinator::load_projected_library_scan_session(&app, session_id)
            .await
            .expect("projected canceled session")
            .expect("canceled session snapshot");
    assert_eq!(projected.status, LibraryScanStatus::Canceled);
    assert_eq!(
        app.runtime
            .library
            .library_scan_title_walk_limit
            .available_permits(),
        LIBRARY_SCAN_GLOBAL_TITLE_WALK_CONCURRENCY
    );
    assert_eq!(
        app.runtime
            .library
            .library_scan_analysis_limit
            .available_permits(),
        GLOBAL_LIBRARY_SCAN_ANALYSIS_CONCURRENCY
    );
}

#[tokio::test]
async fn distinct_movie_libraries_scan_concurrently_and_cancel_independently() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let default_root = tempdir.path().join("default-movies");
    let first_root = tempdir.path().join("first-movies");
    let second_root = tempdir.path().join("second-movies");
    let first_title_dir = first_root.join("First Unknown Movie (2025)");
    let second_title_dir = second_root.join("Second Unknown Movie (2026)");
    std::fs::create_dir_all(&default_root).expect("create default movie root");
    std::fs::create_dir_all(&first_title_dir).expect("create first movie folder");
    std::fs::create_dir_all(&second_title_dir).expect("create second movie folder");
    std::fs::write(
        first_title_dir.join("First.Unknown.Movie.2025.mkv"),
        b"movie",
    )
    .unwrap();
    std::fs::write(
        second_title_dir.join("Second.Unknown.Movie.2026.mkv"),
        b"movie",
    )
    .unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            default_root.to_string_lossy().as_ref(),
        )
        .await;
    let (base_app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    base_app
        .reconcile_default_library_roots()
        .await
        .expect("reconcile default movie root");
    let first_library = base_app
        .create_library(
            &user,
            MediaFacet::Movie,
            "First Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: first_root.to_string_lossy().to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create first movie library");
    let second_library = base_app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Second Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: second_root.to_string_lossy().to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create second movie library");

    let scanner = Arc::new(PerDirectoryBlockingLibraryScanner::default());
    scanner
        .set_directory_files(&first_title_dir, Vec::new())
        .await;
    scanner
        .set_directory_files(&second_title_dir, Vec::new())
        .await;
    scanner.block_directory(&first_title_dir).await;
    scanner.block_directory(&second_title_dir).await;
    let app = base_app.with_test_overrides(|builder| builder.with_library_scanner(scanner.clone()));

    let first = app
        .trigger_library_scan_by_id(&user, &first_library.id)
        .await
        .expect("start first movie library scan");
    let second = app
        .trigger_library_scan_by_id(&user, &second_library.id)
        .await
        .expect("start second movie library scan");
    scanner.wait_for_blocked_directory_scan_count(2).await;

    let mut active_library_ids = app
        .active_library_scan_sessions()
        .await
        .into_iter()
        .filter_map(|session| session.library_id)
        .collect::<Vec<_>>();
    active_library_ids.sort();
    let mut expected_library_ids = vec![first_library.id.clone(), second_library.id.clone()];
    expected_library_ids.sort();
    assert_eq!(active_library_ids, expected_library_ids);
    let default_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    assert!(
        !app.runtime
            .library
            .library_scan_tracker
            .has_conflicting_session(&MediaFacet::Movie, Some(&default_library_id))
            .await,
        "custom library scans must not block the default-library job scope"
    );
    app.trigger_library_scan_by_id(&user, &first_library.id)
        .await
        .expect_err("duplicate scan for first library should be rejected");

    app.cancel_library_scan(&user, &first.session_id)
        .await
        .expect("request first scan cancellation");
    scanner
        .release_blocked_directory_scan(&first_title_dir)
        .await;
    let canceled =
        wait_for_projected_library_scan_session_matching(&app, &first.session_id, |session| {
            session.status == LibraryScanStatus::Canceled
        })
        .await;
    assert_eq!(
        canceled.library_id.as_deref(),
        Some(first_library.id.as_str())
    );

    let active = app.active_library_scan_sessions().await;
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].session_id, second.session_id);
    let restarted = app
        .trigger_library_scan_by_id(&user, &first_library.id)
        .await
        .expect("restart first library while second remains active");
    let restarted =
        wait_for_projected_library_scan_session_matching(&app, &restarted.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    assert_eq!(
        restarted.library_id.as_deref(),
        Some(first_library.id.as_str())
    );

    scanner
        .release_blocked_directory_scan(&second_title_dir)
        .await;
    let second =
        wait_for_projected_library_scan_session_matching(&app, &second.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    assert_eq!(
        second.library_id.as_deref(),
        Some(second_library.id.as_str())
    );
}

#[tokio::test]
async fn cancel_full_library_scan_marks_session_canceled_and_allows_restart() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    std::fs::create_dir_all(series_root.join("Unknown Show (2020)")).expect("create series folder");
    std::fs::write(
        series_root.join("Unknown Show (2020)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;

    let metadata_gateway = Arc::new(BlockingBatchMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy series root");

    let session_id = "cancel-full-library-scan";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .scan_library_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            )
            .await
    });

    metadata_gateway.wait_for_batch_search().await;

    let cancel_result = app
        .cancel_library_scan(&user, session_id)
        .await
        .expect("cancel full library scan");
    assert!(cancel_result.accepted);
    assert_eq!(cancel_result.session_id, session_id);

    metadata_gateway.release();

    handle
        .await
        .expect("join canceled scan task")
        .expect("canceled scan task should not error");

    let projected =
        crate::library_scan_coordinator::load_projected_library_scan_session(&app, session_id)
            .await
            .expect("projected canceled session")
            .expect("canceled session snapshot");
    assert_eq!(projected.status, LibraryScanStatus::Canceled);
    assert_eq!(projected.found_titles, 1);
    assert!(
        app.runtime
            .library
            .library_scan_cancellation_tokens
            .lock()
            .await
            .get(session_id)
            .is_none(),
        "cancellation token should be cleared after terminal cancel",
    );

    let retry_summary = app
        .scan_library_with_tracking(
            &user,
            MediaFacet::Series,
            Some("cancel-full-library-scan-retry".to_string()),
            LibraryScanMode::Full,
        )
        .await
        .expect("retry full scan after cancel");
    assert_eq!(retry_summary.unmatched, 1);
}

#[tokio::test]
async fn cancel_library_scan_rejects_additive_sessions() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    std::fs::create_dir_all(series_root.join("Unknown Show (2020)")).expect("create series folder");
    std::fs::write(
        series_root.join("Unknown Show (2020)/S01E01.mkv"),
        b"episode",
    )
    .unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;

    let metadata_gateway = Arc::new(BlockingBatchMetadataGateway::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        metadata_gateway.clone(),
    );
    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        vec![LibraryRootDraft {
            id: None,
            path: series_root.to_string_lossy().to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("store series library roots");

    let session_id = "cancel-additive-library-scan";
    let app_for_scan = app.clone();
    let user_for_scan = user.clone();
    let handle = tokio::spawn(async move {
        app_for_scan
            .background_library_refresh_with_tracking(
                &user_for_scan,
                MediaFacet::Series,
                session_id,
            )
            .await
    });

    metadata_gateway.wait_for_batch_search().await;

    let error = app
        .cancel_library_scan(&user, session_id)
        .await
        .expect_err("additive scan should not be cancelable");
    assert_matches!(
        error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("only full library scans"),
        "unexpected cancel error: {error:?}"
    );

    metadata_gateway.release();

    handle
        .await
        .expect("join additive scan task")
        .expect("background refresh should complete");
}

#[tokio::test]
async fn ensure_library_scan_cancellation_token_reuses_existing_token() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, _user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );

    let first = app
        .ensure_library_scan_cancellation_token("reused-library-scan-token", LibraryScanMode::Full)
        .await
        .expect("first full-scan cancel token");
    let second = app
        .ensure_library_scan_cancellation_token("reused-library-scan-token", LibraryScanMode::Full)
        .await
        .expect("second full-scan cancel token");

    first.cancel();

    assert!(
        second.is_cancelled(),
        "subsequent ensure should reuse the existing cancellation token",
    );
    assert_eq!(
        app.runtime
            .library
            .library_scan_cancellation_tokens
            .lock()
            .await
            .len(),
        1,
        "reusing a cancellation token should not create duplicate map entries",
    );
}

#[tokio::test]
async fn pending_import_lists_preserve_recorded_sizes_without_filesystem_backfill() {
    let temp = tempfile::tempdir().expect("tempdir");
    let file_path = temp.path().join("Unknown.Movie.mkv");
    std::fs::write(&file_path, b"actual file contents").expect("write media fixture");
    let root = crate::stored_paths::path_to_stored_string(temp.path());
    let path = crate::stored_paths::path_to_stored_string(&file_path);
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );

    for status in [PendingImportStatus::Pending, PendingImportStatus::Ignored] {
        for size_bytes in [None, Some(0), Some(7)] {
            let mut item = build_test_unmatched_item(
                "recorded-size",
                MediaFacet::Movie,
                &root,
                &path,
                "Unknown Movie",
                "Unknown Movie",
                None,
            );
            item.status = status;
            item.size_bytes = size_bytes;
            unmatched_items
                .upsert_library_scan_unmatched_item(&item)
                .await
                .expect("seed item");
            let page = app
                .pending_imports(&user, MediaFacet::Movie, None, status, 50, 0)
                .await
                .expect("list pending imports");
            assert_eq!(page.total, 1);
            assert_eq!(
                page.items[0].size_bytes, size_bytes,
                "list feedback must reflect the recorded size, not live file metadata"
            );
        }
    }
}

#[tokio::test]
async fn pending_import_counts_and_items_are_facet_scoped() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) =
        bootstrap_with_scan_unmatched_tracking(settings, library_scanner, unmatched_items.clone());
    let known_movie_title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Known Movie".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..NewTitle::default()
            },
        )
        .await
        .expect("seed known movie title");
    app.services
        .catalog
        .titles
        .set_folder_path(&known_movie_title.title.id, "/movies/Known Movie")
        .await
        .expect("set known movie folder");
    let known_series_title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Known Show".to_string(),
                facet: MediaFacet::Series,
                monitored: true,
                ..NewTitle::default()
            },
        )
        .await
        .expect("seed known series title");

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-1",
            MediaFacet::Movie,
            "/movies",
            "/movies/Unknown.Movie.2020.mkv",
            "Unknown Movie",
            "Unknown Movie",
            Some(2020),
        ))
        .await
        .expect("seed movie item");
    let mut matched_movie = build_test_unmatched_item(
        "movie-matched-1",
        MediaFacet::Movie,
        "/movies",
        "/movies/Known.Movie.2020.mkv",
        "Known Movie",
        "Known Movie",
        Some(2020),
    );
    matched_movie.title_id = Some(known_movie_title.title.id.clone());
    unmatched_items
        .upsert_library_scan_unmatched_item(&matched_movie)
        .await
        .expect("seed matched movie item");
    let mut ownership_conflict = build_test_unmatched_item(
        "movie-ownership-conflict-1",
        MediaFacet::Movie,
        "/movies",
        "/movies/Known Movie Copy/Known.Movie.2020.mkv",
        "Known Movie",
        "Known Movie",
        Some(2020),
    );
    ownership_conflict.title_id = Some(known_movie_title.title.id.clone());
    ownership_conflict.reason_code = crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder.into();
    unmatched_items
        .upsert_library_scan_unmatched_item(&ownership_conflict)
        .await
        .expect("seed ownership conflict");
    let mut series_item = build_test_unmatched_item(
        "series-1",
        MediaFacet::Series,
        "/series",
        "/series/Unknown Show (2020)",
        "Unknown Show (2020)",
        "Unknown Show",
        Some(2020),
    );
    series_item.title_id = Some(known_series_title.title.id.clone());
    unmatched_items
        .upsert_library_scan_unmatched_item(&series_item)
        .await
        .expect("seed series item");
    let mut ignored_movie = build_test_unmatched_item(
        "movie-ignored-1",
        MediaFacet::Movie,
        "/movies",
        "/movies/Ignored.Movie.2020.mkv",
        "Ignored Movie",
        "Ignored Movie",
        Some(2020),
    );
    ignored_movie.status = PendingImportStatus::Ignored;
    unmatched_items
        .upsert_library_scan_unmatched_item(&ignored_movie)
        .await
        .expect("seed ignored movie item");

    let counts = app
        .pending_import_counts(&user)
        .await
        .expect("pending import counts");
    assert_eq!(counts.movie, 2);
    assert_eq!(counts.series, 1);
    assert_eq!(counts.anime, 0);

    let movie_items = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("movie pending imports");
    assert_eq!(movie_items.total, 2);
    assert_eq!(movie_items.items.len(), 2);
    let unknown_movie = movie_items
        .items
        .iter()
        .find(|item| item.id == "movie-1")
        .expect("unknown movie pending import");
    assert_eq!(unknown_movie.display_name, "Unknown Movie");
    assert_eq!(unknown_movie.path, "/movies/Unknown.Movie.2020.mkv");
    assert_eq!(unknown_movie.folder_path, None);
    let ownership_conflict = movie_items
        .items
        .iter()
        .find(|item| item.id == "movie-ownership-conflict-1")
        .expect("ownership conflict pending import");
    assert_eq!(
        ownership_conflict.title_id.as_deref(),
        Some(known_movie_title.title.id.as_str())
    );

    let ignored_movie_items = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Ignored,
            50,
            0,
        )
        .await
        .expect("ignored movie imports");
    assert_eq!(ignored_movie_items.total, 1);
    assert_eq!(ignored_movie_items.items.len(), 1);
    assert_eq!(ignored_movie_items.items[0].display_name, "Ignored Movie");
    assert_eq!(
        ignored_movie_items.items[0].status,
        PendingImportStatus::Ignored
    );

    let series_items = app
        .pending_imports(
            &user,
            MediaFacet::Series,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("series pending imports");
    assert_eq!(series_items.total, 1);
    assert_eq!(series_items.items.len(), 1);
    assert_eq!(
        series_items.items[0].folder_path.as_deref(),
        Some("/series/Unknown Show (2020)")
    );
    assert_eq!(
        series_items.items[0].title_id.as_deref(),
        Some(known_series_title.title.id.as_str())
    );
    assert_eq!(
        series_items.items[0].title_name.as_deref(),
        Some(known_series_title.title.name.as_str())
    );
    assert_eq!(
        series_items.items[0].title_slug,
        known_series_title.title.slug
    );
}

#[tokio::test]
async fn bulk_ignore_gives_each_id_the_outcome_a_serial_ignore_gives() {
    async fn seeded() -> (AppUseCase, User, Arc<TrackingLibraryScanUnmatchedItemRepo>) {
        let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
        let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
            Arc::new(StoredSettingsRepo::default()),
            Arc::new(MutableLibraryScanner::default()),
            unmatched_items.clone(),
            Arc::new(HydratingMovieSearchGateway {
                search_item: MetadataSearchItem {
                    is_adult: false,
                    tvdb_id: "123456".to_string(),
                    smg_id: None,
                    primary_source: None,
                    external_ids: vec![],
                    name: "Emberfall".to_string(),
                    year: Some(2020),
                    auto_match_safe: true,
                    auto_match_signals: vec!["exact_title".to_string()],
                },
                movie: make_movie_metadata(123456, "Emberfall"),
            }),
        );
        for (id, ignored) in [
            ("movie-bulk-1", false),
            ("movie-bulk-2", true),
            ("movie-bulk-3", false),
        ] {
            let mut item = build_test_unmatched_item(
                id,
                MediaFacet::Movie,
                "/movies",
                &format!("/movies/{id}.mkv"),
                "Emberfall",
                "Emberfall",
                Some(2020),
            );
            if ignored {
                item.status = PendingImportStatus::Ignored;
            }
            unmatched_items
                .upsert_library_scan_unmatched_item(&item)
                .await
                .expect("seed pending import");
        }
        (app, user, unmatched_items)
    }
    async fn statuses(repo: &TrackingLibraryScanUnmatchedItemRepo) -> Vec<(String, String)> {
        let mut rows = repo
            .list_library_scan_unmatched_items(None, None, None, i64::MAX, 0)
            .await
            .expect("list rows")
            .into_iter()
            .map(|item| (item.id, item.status.as_str().to_string()))
            .collect::<Vec<_>>();
        rows.sort();
        rows
    }

    let requested = [
        "movie-bulk-1",
        "",
        "movie-bulk-2",
        "movie-absent",
        "movie-bulk-1",
        " movie-bulk-3 ",
    ]
    .map(str::to_string);

    let (serial_app, serial_user, serial_repo) = seeded().await;
    let mut seen = std::collections::HashSet::new();
    let mut serial_ignored = Vec::new();
    let mut serial_failed = Vec::new();
    for id in requested
        .iter()
        .filter(|id| seen.insert(id.trim().to_string()))
    {
        match serial_app.ignore_pending_import(&serial_user, id).await {
            Ok(result) => serial_ignored.push(format!("{result:?}")),
            Err(error) => serial_failed.push((id.clone(), format!("{error:?}"))),
        }
    }

    let (bulk_app, bulk_user, bulk_repo) = seeded().await;
    let bulk = bulk_app
        .ignore_pending_imports(&bulk_user, &requested)
        .await
        .expect("bulk ignore");
    let bulk_ignored = bulk
        .ignored
        .iter()
        .map(|result| format!("{result:?}"))
        .collect::<Vec<_>>();
    let bulk_failed = bulk
        .failed
        .iter()
        .map(|(id, error)| (id.clone(), format!("{error:?}")))
        .collect::<Vec<_>>();

    assert_eq!(bulk_ignored, serial_ignored);
    assert_eq!(bulk_failed, serial_failed);
    assert_eq!(bulk_ignored.len(), 3);
    assert_eq!(bulk_failed.len(), 2);
    assert_eq!(statuses(&bulk_repo).await, statuses(&serial_repo).await);

    let pending = bulk_app
        .pending_imports(
            &bulk_user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("pending after bulk ignore");
    assert_eq!(pending.total, 0);
}

#[tokio::test]
async fn bulk_ignore_refuses_more_distinct_ids_than_the_maximum_and_counts_repeats_once() {
    use crate::error_reasons::library as reasons;

    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        Arc::new(HydratingMovieSearchGateway {
            search_item: MetadataSearchItem {
                is_adult: false,
                tvdb_id: "123456".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Emberfall".to_string(),
                year: Some(2020),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".to_string()],
            },
            movie: make_movie_metadata(123456, "Emberfall"),
        }),
    );
    let seeded = ["movie-cap-1", "movie-cap-2"];
    for id in seeded {
        unmatched_items
            .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
                id,
                MediaFacet::Movie,
                "/movies",
                &format!("/movies/{id}.mkv"),
                "Emberfall",
                "Emberfall",
                Some(2020),
            ))
            .await
            .expect("seed pending import");
    }
    let statuses = || async {
        let mut rows = unmatched_items
            .list_library_scan_unmatched_items(None, None, None, i64::MAX, 0)
            .await
            .expect("list rows")
            .into_iter()
            .map(|item| (item.id, item.status))
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    };
    let distinct_ids = |count: usize| {
        seeded
            .iter()
            .map(|id| id.to_string())
            .chain((seeded.len()..count).map(|n| format!("movie-cap-absent-{n}")))
            .collect::<Vec<_>>()
    };

    // One past the maximum is refused whole, and nothing changes.
    let before = statuses().await;
    let error = app
        .ignore_pending_imports(&user, &distinct_ids(PENDING_IMPORT_IGNORE_BATCH_MAX + 1))
        .await
        .expect_err("one past the maximum is refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::PendingImportIgnoreBatchTooLarge)
    );
    let AppError::ValidationRefused { facts, .. } = &error else {
        panic!("expected a refusal with facts, got {error:?}");
    };
    assert_eq!(
        facts,
        &vec![
            RefusalFact::new(
                reasons::PENDING_IMPORT_IGNORE_MAX_IDS_FACT,
                PENDING_IMPORT_IGNORE_BATCH_MAX.to_string(),
            ),
            RefusalFact::new(
                reasons::PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT,
                (PENDING_IMPORT_IGNORE_BATCH_MAX + 1).to_string(),
            ),
        ]
    );
    assert_eq!(statuses().await, before);
    assert!(
        before
            .iter()
            .all(|(_, status)| *status == PendingImportStatus::Pending)
    );

    // Repeats, including ones that differ only by surrounding space, count
    // once, so a longer list of exactly the maximum distinct ids is accepted.
    let mut with_repeats = distinct_ids(PENDING_IMPORT_IGNORE_BATCH_MAX);
    with_repeats.extend(seeded.iter().map(|id| format!(" {id} ")));
    with_repeats.extend(seeded.iter().map(|id| id.to_string()));
    assert!(with_repeats.len() > PENDING_IMPORT_IGNORE_BATCH_MAX);
    let accepted = app
        .ignore_pending_imports(&user, &with_repeats)
        .await
        .expect("repeats count once");
    assert_eq!(accepted.ignored.len(), seeded.len());
    assert_eq!(
        accepted.failed.len(),
        PENDING_IMPORT_IGNORE_BATCH_MAX - seeded.len()
    );
    assert!(
        statuses()
            .await
            .iter()
            .all(|(_, status)| *status == PendingImportStatus::Ignored)
    );

    // Exactly the maximum distinct ids is accepted.
    let exact = app
        .ignore_pending_imports(&user, &distinct_ids(PENDING_IMPORT_IGNORE_BATCH_MAX))
        .await
        .expect("exactly the maximum is accepted");
    assert_eq!(
        exact.ignored.len() + exact.failed.len(),
        PENDING_IMPORT_IGNORE_BATCH_MAX
    );
    assert_eq!(exact.ignored.len(), seeded.len());
}

#[tokio::test]
async fn ignore_pending_import_moves_item_out_of_pending_counts() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(HydratingMovieSearchGateway {
            search_item: MetadataSearchItem {
                is_adult: false,
                tvdb_id: "123456".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Existing Movie".to_string(),
                year: Some(2020),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".to_string()],
            },
            movie: make_movie_metadata(123456, "Existing Movie"),
        }),
    );

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-ignore-1",
            MediaFacet::Movie,
            "/movies",
            "/movies/Needs.Ignore.2020.mkv",
            "Needs Ignore",
            "Needs Ignore",
            Some(2020),
        ))
        .await
        .expect("seed pending import");

    let result = app
        .ignore_pending_import(&user, "movie-ignore-1")
        .await
        .expect("ignore pending import");
    assert_eq!(result.status, PendingImportStatus::Ignored);

    let counts = app
        .pending_import_counts(&user)
        .await
        .expect("pending import counts after ignore");
    assert_eq!(counts.movie, 0);

    let pending_items = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("pending movie imports after ignore");
    assert_eq!(pending_items.total, 0);

    let ignored_items = app
        .pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Ignored,
            50,
            0,
        )
        .await
        .expect("ignored movie imports after ignore");
    assert_eq!(ignored_items.total, 1);
    assert_eq!(ignored_items.items[0].id, "movie-ignore-1");
    assert_eq!(ignored_items.items[0].status, PendingImportStatus::Ignored);
}

#[tokio::test]
async fn update_media_settings_removing_root_clears_pending_imports_for_removed_root() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root_one = tempdir.path().join("movies-a");
    let root_two = tempdir.path().join("movies-b");
    std::fs::create_dir_all(&root_one).expect("create root one");
    std::fs::create_dir_all(&root_two).expect("create root two");

    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&root_one, true),
            build_root_folder_entry(&root_two, false),
        ],
    )
    .await
    .expect("seed movie roots");

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-root-one",
            MediaFacet::Movie,
            root_one.to_string_lossy().as_ref(),
            root_one
                .join("Unknown.One.2020.mkv")
                .to_string_lossy()
                .as_ref(),
            "Unknown One",
            "Unknown One",
            Some(2020),
        ))
        .await
        .expect("seed first pending import");
    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-root-two",
            MediaFacet::Movie,
            root_two.to_string_lossy().as_ref(),
            root_two
                .join("Unknown.Two.2021.mkv")
                .to_string_lossy()
                .as_ref(),
            "Unknown Two",
            "Unknown Two",
            Some(2021),
        ))
        .await
        .expect("seed second pending import");

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&root_one, true)],
    )
    .await
    .expect("remove second movie root");

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].scan_root, root_one.to_string_lossy());
}

#[tokio::test]
async fn update_media_settings_root_folders_sync_default_library_roots() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root_one = tempdir.path().join("movies-a");
    let root_two = tempdir.path().join("movies-b");

    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&root_one, true),
            build_root_folder_entry(&root_two, false),
        ],
    )
    .await
    .expect("save movie roots");

    let library = app
        .services
        .catalog
        .libraries
        .default_for_facet(MediaFacet::Movie)
        .await
        .expect("lookup should succeed")
        .expect("default movie library");
    assert_eq!(
        library
            .roots
            .iter()
            .map(|root| (root.path.clone(), root.is_default))
            .collect::<Vec<_>>(),
        vec![
            (root_one.to_string_lossy().to_string(), true),
            (root_two.to_string_lossy().to_string(), false),
        ]
    );
}

#[tokio::test]
async fn reconcile_default_library_roots_backfills_legacy_root_folders_when_bootstrap() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let legacy_roots = vec![
        RootFolderEntry {
            path: "/mnt/anime-main".to_string(),
            is_default: true,
        },
        RootFolderEntry {
            path: "/mnt/anime-archive".to_string(),
            is_default: false,
        },
    ];
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "anime.root_folders",
            &serde_json::to_string(&legacy_roots).expect("serialize legacy roots"),
        )
        .await;

    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings.clone(),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let anime_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    let anime_library = app
        .services
        .catalog
        .libraries
        .get_by_id(&anime_library_id)
        .await
        .expect("library lookup")
        .expect("default anime library");
    app.services
        .catalog
        .libraries
        .update(
            &anime_library_id,
            anime_library.name.clone(),
            anime_library.slug.clone(),
            crate::lib_tests::with_stored_root_ids(
                &anime_library,
                vec![LibraryRootDraft {
                    id: None,
                    path: "/data/anime".to_string(),
                    is_default: true,
                }],
            ),
        )
        .await
        .expect("seed bootstrap root");

    app.reconcile_default_library_roots()
        .await
        .expect("reconcile roots");

    let media_settings = app
        .get_media_settings(&user, MediaFacet::Anime)
        .await
        .expect("anime settings");
    assert_eq!(media_settings.library_path, "/mnt/anime-main");
    assert_eq!(media_settings.root_folders, legacy_roots);
}

#[tokio::test]
async fn reconcile_default_library_roots_keeps_non_bootstrap_canonical_roots() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_MEDIA, "movies.path", "/legacy/movies")
        .await;

    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings.clone(),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let movie_library = app
        .services
        .catalog
        .libraries
        .get_by_id(&movie_library_id)
        .await
        .expect("library lookup")
        .expect("default movie library");
    app.services
        .catalog
        .libraries
        .update(
            &movie_library_id,
            movie_library.name.clone(),
            movie_library.slug.clone(),
            vec![LibraryRootDraft {
                id: None,
                path: "/canonical/movies".to_string(),
                is_default: true,
            }],
        )
        .await
        .expect("seed canonical root");

    app.reconcile_default_library_roots()
        .await
        .expect("reconcile roots");

    let paths = app.get_library_paths(&user).await.expect("library paths");
    assert_eq!(paths.movie_path, "/canonical/movies");
    assert_eq!(
        app.read_setting_string_value_for_scope_explicit(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            None,
        )
        .await
        .expect("read mirror"),
        Some("/canonical/movies".to_string())
    );
}

/// A default movie library holding only `path`, in an app whose setup is
/// finished or not.
async fn app_with_sole_movie_root(path: &str, setup_complete: bool) -> (AppUseCase, User) {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let library = app
        .services
        .catalog
        .libraries
        .get_by_id(&library_id)
        .await
        .expect("library lookup")
        .expect("default movie library");
    let roots = crate::lib_tests::with_stored_root_ids(
        &library,
        vec![LibraryRootDraft {
            id: None,
            path: path.to_string(),
            is_default: true,
        }],
    );
    app.services
        .catalog
        .libraries
        .update(&library_id, library.name, library.slug, roots)
        .await
        .expect("seed movie root");
    if setup_complete {
        app.complete_setup(&user).await.expect("complete setup");
    }
    (app, user)
}

async fn default_movie_roots(app: &AppUseCase) -> Vec<String> {
    app.services
        .catalog
        .libraries
        .default_for_facet(MediaFacet::Movie)
        .await
        .expect("library lookup")
        .expect("default movie library")
        .roots
        .into_iter()
        .map(|root| root.path)
        .collect()
}

#[tokio::test]
async fn a_native_install_starts_with_no_library_folder_and_refuses_a_scan() {
    let (app, user) = app_with_sole_movie_root(crate::DEFAULT_MOVIE_LIBRARY_PATH, false).await;
    // Twice: the next start leaves the unset library alone.
    for _ in 0..2 {
        app.reconcile_default_library_roots_with(DefaultLibraryRoots::OperatorChooses)
            .await
            .expect("reconcile roots");
        assert_eq!(default_movie_roots(&app).await, Vec::<String>::new());
    }

    let paths = app.get_library_paths(&user).await.expect("library paths");
    assert_eq!(paths.movie_path, "");
    let error = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect_err("a library with no folder is not scanned");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
        Some(crate::LibraryReason::RootsNotConfigured)
    );
}

#[tokio::test]
async fn a_container_install_keeps_the_image_paths_as_its_library_folders() {
    let (app, _user) = app_with_sole_movie_root(crate::DEFAULT_MOVIE_LIBRARY_PATH, false).await;
    app.reconcile_default_library_roots_with(DefaultLibraryRoots::ContainerPaths)
        .await
        .expect("reconcile roots");
    assert_eq!(
        default_movie_roots(&app).await,
        [crate::DEFAULT_MOVIE_LIBRARY_PATH]
    );
}

#[tokio::test]
async fn a_native_install_keeps_a_stored_library_folder() {
    // Setup is finished: whatever is stored stays, container path or not.
    let (app, _user) = app_with_sole_movie_root(crate::DEFAULT_MOVIE_LIBRARY_PATH, true).await;
    app.reconcile_default_library_roots_with(DefaultLibraryRoots::OperatorChooses)
        .await
        .expect("reconcile roots");
    assert_eq!(
        default_movie_roots(&app).await,
        [crate::DEFAULT_MOVIE_LIBRARY_PATH]
    );

    // A folder the operator chose is kept while it is missing, setup or not.
    let (app, _user) = app_with_sole_movie_root("/synthetic/not-mounted/movies", false).await;
    app.reconcile_default_library_roots_with(DefaultLibraryRoots::OperatorChooses)
        .await
        .expect("reconcile roots");
    assert_eq!(
        default_movie_roots(&app).await,
        ["/synthetic/not-mounted/movies"]
    );
}

#[tokio::test]
async fn reconcile_default_library_roots_repairs_missing_default_libraries() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_settings_repo_and_profiles_and_libraries(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
        Arc::new(MockLibraryRepo::empty()),
    );

    app.reconcile_default_library_roots_with(DefaultLibraryRoots::ContainerPaths)
        .await
        .expect("reconcile missing defaults");

    let libraries = app
        .services
        .catalog
        .libraries
        .list(None)
        .await
        .expect("list repaired libraries");
    assert_eq!(libraries.len(), 3);

    let library_paths = app.get_library_paths(&user).await.expect("library paths");
    assert_eq!(library_paths.movie_path, "/data/movies");
    assert_eq!(library_paths.series_path, "/data/series");
    assert_eq!(library_paths.anime_path, "/data/anime");

    for (facet, expected_path) in [
        (MediaFacet::Movie, "/data/movies"),
        (MediaFacet::Series, "/data/series"),
        (MediaFacet::Anime, "/data/anime"),
    ] {
        let library = app
            .services
            .catalog
            .libraries
            .default_for_facet(facet.clone())
            .await
            .expect("lookup repaired library")
            .expect("default library should be recreated");
        assert_eq!(
            crate::settings::runtime::root_folder_entries_from_library_roots(&library.roots),
            vec![RootFolderEntry {
                path: expected_path.to_string(),
                is_default: true,
            }]
        );
    }
}

#[tokio::test]
async fn find_or_create_default_user_dedupes_duplicate_default_library_grants() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let duplicate_movie_library = mock_default_library(MediaFacet::Movie);
    let libraries = vec![
        duplicate_movie_library.clone(),
        duplicate_movie_library,
        mock_default_library(MediaFacet::Series),
        mock_default_library(MediaFacet::Anime),
    ];
    let (app, user) = bootstrap_with_settings_repo_and_profiles_and_libraries(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
        Arc::new(MockLibraryRepo::with_libraries(libraries)),
    );

    let admin = app
        .find_or_create_default_user()
        .await
        .expect("create default admin");
    assert_eq!(admin.username, user.username);

    let grants = test_library_grants(&app, &admin.id)
        .await
        .expect("load grants");
    let unique_library_ids = grants
        .iter()
        .map(|grant| grant.library_id.clone())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(grants.len(), 3);
    assert_eq!(unique_library_ids.len(), 3);
}

#[tokio::test]
async fn find_or_create_default_user_creates_passwordless_default_actor() {
    let (app, _) = bootstrap();

    let admin = app
        .find_or_create_default_user()
        .await
        .expect("create default admin actor");

    assert_eq!(admin.username, "admin");
    assert!(admin.password_hash.is_none());
    assert!(
        !app.existing_default_admin_uses_bootstrap_password()
            .await
            .expect("check default admin password")
    );
}

#[tokio::test]
async fn existing_default_admin_uses_bootstrap_password_detects_admin_password() {
    let (app, _) = bootstrap();
    let mut admin = User::new_admin("admin");
    admin.password_hash = Some(app.hash_password("admin").expect("hash admin password"));
    app.services
        .identity
        .users
        .create(admin, Default::default())
        .await
        .expect("seed default admin");

    assert!(
        app.existing_default_admin_uses_bootstrap_password()
            .await
            .expect("check default admin password")
    );
}

#[tokio::test]
async fn usable_admin_login_accepts_non_default_full_admin() {
    let users = Arc::new(MockUserRepo::default());
    let (app, _) = bootstrap_with_user_repo(users.clone());
    let mut owner = User::new_admin("owner");
    owner.password_hash = Some(
        app.hash_password("correct horse battery staple")
            .expect("hash owner password"),
    );
    let owner = users
        .create(owner, Default::default())
        .await
        .expect("seed owner");
    set_test_app_permissions(
        &app,
        &owner.id,
        scryer_domain::UserAuthorization::full_admin().app,
    )
    .await
    .expect("grant full admin permissions");

    assert!(
        app.usable_admin_login_exists()
            .await
            .expect("check usable admin login")
    );
}

#[tokio::test]
async fn usable_admin_login_rejects_passwordless_default_admin_only() {
    let (app, _) = bootstrap();
    app.find_or_create_default_user()
        .await
        .expect("create passwordless default admin");

    assert!(
        !app.usable_admin_login_exists()
            .await
            .expect("check usable admin login")
    );
}

#[tokio::test]
async fn usable_admin_login_rejects_malformed_password_hash() {
    let users = Arc::new(MockUserRepo::default());
    let (app, _) = bootstrap_with_user_repo(users.clone());
    let mut owner = User::new_admin("owner");
    owner.password_hash = Some("v2$not-a-phc-hash".to_string());
    let owner = users
        .create(owner, Default::default())
        .await
        .expect("seed owner");
    set_test_app_permissions(
        &app,
        &owner.id,
        scryer_domain::UserAuthorization::full_admin().app,
    )
    .await
    .expect("grant full admin permissions");

    assert!(
        !app.usable_admin_login_exists()
            .await
            .expect("check usable admin login")
    );
}

#[tokio::test]
async fn recover_reserved_admin_access_creates_recovery_admin() {
    let (app, _) = bootstrap();
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            MFA_REQUIRE_CONFIG_STEP_UP_KEY,
            None,
            "true".to_string(),
            "test",
            None,
        )
        .await
        .expect("seed config step-up setting");

    let recovery_admin = app
        .recover_reserved_admin_access("new recovery password")
        .await
        .expect("recover reserved admin access");
    assert_eq!(recovery_admin.username, "recovery-admin");

    let stored_recovery_admin = app
        .services
        .identity
        .users
        .get_by_username("recovery-admin")
        .await
        .expect("load recovery admin")
        .expect("recovery admin created during recovery");
    assert_eq!(stored_recovery_admin.id, recovery_admin.id);
    let password_hash = recovery_admin
        .password_hash
        .as_deref()
        .expect("recovery admin password hash");
    assert!(
        app.validate_password("new recovery password", password_hash)
            .expect("validate recovery admin password")
    );
    assert_matches!(
        app.authenticate_credentials("recovery-admin", "new recovery password")
            .await,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
    );
    app.set_recovery_admin_login_enabled(true);
    assert_eq!(
        app.authenticate_credentials("recovery-admin", "new recovery password")
            .await
            .expect("authenticate recovery admin while recovery is enabled")
            .id,
        recovery_admin.id
    );
    assert!(
        app.services
            .identity
            .totp
            .get_credential_for_user(&recovery_admin.id)
            .await
            .expect("load recovery admin TOTP")
            .is_none()
    );
    assert!(
        app.services
            .identity
            .webauthn
            .list_credentials_for_user(&recovery_admin.id)
            .await
            .expect("load recovery admin passkeys")
            .is_empty()
    );

    let authorization = app
        .load_user_authorization(&recovery_admin)
        .await
        .expect("load recovery admin authorization");
    assert!(
        authorization
            .app
            .contains(scryer_domain::UserAuthorization::full_admin().app)
    );
    assert!(
        !app.security_settings()
            .await
            .expect("load security settings")
            .mfa_require_config_step_up
    );
}

#[tokio::test]
async fn recover_reserved_admin_access_reenables_environment_managed_identity() {
    let (app, _) = bootstrap();
    let recovery_admin = app
        .recover_reserved_admin_access("initial recovery password")
        .await
        .expect("create recovery admin");
    app.services
        .identity
        .users
        .update_login_status_and_rotate_session(
            &recovery_admin.id,
            scryer_domain::UserLoginStatus::Disabled,
            "disabled-session",
        )
        .await
        .expect("seed disabled recovery admin");

    let repaired = app
        .recover_reserved_admin_access("replacement recovery password")
        .await
        .expect("repair disabled recovery admin");

    assert_eq!(
        repaired.login_status(),
        scryer_domain::UserLoginStatus::Enabled
    );
    app.set_recovery_admin_login_enabled(true);
    assert_eq!(
        app.authenticate_credentials("recovery-admin", "replacement recovery password")
            .await
            .expect("authenticate repaired recovery admin")
            .id,
        recovery_admin.id
    );
}

#[tokio::test]
async fn update_default_library_roots_updates_all_facet_root_read_paths() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let expected_roots = vec![
        RootFolderEntry {
            path: "/library/movies-main".to_string(),
            is_default: true,
        },
        RootFolderEntry {
            path: "/library/movies-archive".to_string(),
            is_default: false,
        },
    ];

    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &movie_library_id,
        expected_roots
            .iter()
            .map(|root| LibraryRootDraft {
                id: None,
                path: root.path.clone(),
                is_default: root.is_default,
            })
            .collect(),
    )
    .await
    .expect("update canonical roots");

    let media_settings = app
        .get_media_settings(&user, MediaFacet::Movie)
        .await
        .expect("movie settings");
    assert_eq!(media_settings.library_path, "/library/movies-main");
    assert_eq!(media_settings.root_folders, expected_roots);

    let library_paths = app.get_library_paths(&user).await.expect("library paths");
    assert_eq!(library_paths.movie_path, "/library/movies-main");

    let root_folders = app
        .root_folders_for_facet(&MediaFacet::Movie)
        .await
        .expect("root folders");
    assert_eq!(root_folders, media_settings.root_folders);
}

#[tokio::test]
async fn title_root_resolution_uses_owning_library_roots() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &movie_library_id,
        vec![LibraryRootDraft {
            id: None,
            path: "/library/default-movies".to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("default movie library roots should update");
    let kids_library = app
        .create_library(
            &user,
            MediaFacet::Movie,
            "Kids Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/library/kids-movies".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("custom library should be created");
    let mut title = make_due_hydration_title("custom-library-title", MediaFacet::Movie, 42);
    title.library_id = kids_library.id.clone();
    title.root_folder_id = kids_library.roots[0].id.clone();

    let import_paths = crate::import_workflow::resolve_import_paths(&app, &title)
        .await
        .expect("import paths should resolve");
    assert_eq!(import_paths.media_root, "/library/kids-movies");

    let recycle_root = crate::recycle_bin::media_root_for_title(&app, &title).await;
    assert_eq!(recycle_root.as_deref(), Some("/library/kids-movies"));
}

#[tokio::test]
async fn update_default_library_rejects_empty_roots_without_persisting_them() {
    let (app, user) = bootstrap();
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &movie_library_id,
        vec![LibraryRootDraft {
            id: None,
            path: "/library/movies-main".to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("initial default roots should update");

    let error = app
        .update_library(&user, &movie_library_id, None, Some(Vec::new()), None)
        .await
        .expect_err("empty default roots should be rejected");
    assert_matches!(
        error, AppError::Validation(ref message) | AppError::ValidationRefused { ref message, .. } | AppError::ValidationRefusedWithCount { ref message, .. } if message.contains("libraries require at least one root folder"),
        "unexpected error: {error:?}"
    );

    let library = app
        .services
        .catalog
        .libraries
        .get_by_id(&movie_library_id)
        .await
        .expect("library lookup should succeed")
        .expect("movie library should exist");
    assert_eq!(library.roots.len(), 1);
    assert_eq!(library.roots[0].path, "/library/movies-main");
}

#[tokio::test]
async fn update_library_removing_root_clears_pending_imports_for_removed_root() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &movie_library_id,
        vec![LibraryRootDraft {
            id: None,
            path: "/movies-old".to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("initial default roots should update");
    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-old-root-canonical",
            MediaFacet::Movie,
            "/movies-old",
            "/movies-old/Unknown.Movie.2020.mkv",
            "Unknown Movie",
            "Unknown Movie",
            Some(2020),
        ))
        .await
        .expect("seed removed-root pending import");

    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &movie_library_id,
        vec![LibraryRootDraft {
            id: None,
            path: "/movies-new".to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("canonical roots should update");

    let items = unmatched_items.items().await;
    assert!(items.is_empty());
}

/// The navigation badge answers from facts published between recounts. A root
/// edit clears the removed root's pending imports, so the badge has to drop
/// them as soon as the edit returns, and keep agreeing with the import page.
#[tokio::test]
async fn removing_a_root_recounts_the_pending_import_badge() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &movie_library_id,
        vec![
            LibraryRootDraft {
                id: None,
                path: "/movies-kept".to_string(),
                is_default: true,
            },
            LibraryRootDraft {
                id: None,
                path: "/movies-retired".to_string(),
                is_default: false,
            },
        ],
    )
    .await
    .expect("initial roots should update");
    for (id, root, file) in [
        ("movie-kept-root", "/movies-kept", "Quiet.Harbor.2020.mkv"),
        (
            "movie-retired-root-a",
            "/movies-retired",
            "Amber.Field.2021.mkv",
        ),
        (
            "movie-retired-root-b",
            "/movies-retired",
            "Lantern.Row.2022.mkv",
        ),
    ] {
        unmatched_items
            .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
                id,
                MediaFacet::Movie,
                root,
                &format!("{root}/{file}"),
                file,
                file,
                None,
            ))
            .await
            .expect("seed pending import");
    }

    let page_total = |app: AppUseCase, user: User| async move {
        app.pending_imports(
            &user,
            MediaFacet::Movie,
            None,
            PendingImportStatus::Pending,
            50,
            0,
        )
        .await
        .expect("pending import page")
        .total
    };
    let before = app
        .navigation_badge_counts(&user)
        .await
        .expect("badge counts before the edit");
    assert_eq!(before.pending_imports.movie, 3);
    assert_eq!(page_total(app.clone(), user.clone()).await, 3);

    crate::lib_tests::replace_library_roots(
        &app,
        &user,
        &movie_library_id,
        vec![LibraryRootDraft {
            id: None,
            path: "/movies-kept".to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("retiring a root should update");

    let after = app
        .navigation_badge_counts(&user)
        .await
        .expect("badge counts after the edit");
    assert_eq!(after.pending_imports.movie, 1);
    assert_eq!(
        page_total(app.clone(), user.clone()).await,
        after.pending_imports.movie
    );
}

#[tokio::test]
async fn replacing_a_reconciled_default_root_clears_only_its_pending_imports() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_MEDIA, "movies.path", "/movies-old")
        .await;
    settings
        .set_value(SETTINGS_SCOPE_MEDIA, "series.path", "/series")
        .await;
    settings
        .set_value(SETTINGS_SCOPE_MEDIA, "anime.path", "/anime")
        .await;

    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy roots");

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-old-root",
            MediaFacet::Movie,
            "/movies-old",
            "/movies-old/Unknown.Movie.2020.mkv",
            "Unknown Movie",
            "Unknown Movie",
            Some(2020),
        ))
        .await
        .expect("seed removed-root pending import");
    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "series-root",
            MediaFacet::Series,
            "/series",
            "/series/Unknown Show (2020)",
            "Unknown Show",
            "Unknown Show",
            Some(2020),
        ))
        .await
        .expect("seed kept pending import");

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![RootFolderEntry {
            path: "/movies-new".to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("replace the default movie root");

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].facet, MediaFacet::Series);
    assert_eq!(items[0].scan_root, "/series");
}

#[tokio::test]
async fn default_library_roots_saved_per_facet_read_back_through_media_settings() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );

    for (facet, paths) in [
        (
            MediaFacet::Movie,
            ["/movies-primary", "/movies-secondary"].as_slice(),
        ),
        (
            MediaFacet::Series,
            ["/series-main", "/series-archive"].as_slice(),
        ),
        (MediaFacet::Anime, ["/anime"].as_slice()),
    ] {
        update_default_library_roots(
            &app,
            &user,
            facet,
            paths
                .iter()
                .enumerate()
                .map(|(index, path)| RootFolderEntry {
                    path: (*path).to_string(),
                    is_default: index == 0,
                })
                .collect(),
        )
        .await
        .expect("save default library roots");
    }

    let movie_settings = app
        .get_media_settings(&user, MediaFacet::Movie)
        .await
        .expect("movie settings");
    assert_eq!(movie_settings.library_path, "/movies-primary");
    assert_eq!(
        movie_settings.root_folders,
        vec![
            RootFolderEntry {
                path: "/movies-primary".to_string(),
                is_default: true,
            },
            RootFolderEntry {
                path: "/movies-secondary".to_string(),
                is_default: false,
            },
        ]
    );

    let series_settings = app
        .get_media_settings(&user, MediaFacet::Series)
        .await
        .expect("series settings");
    assert_eq!(series_settings.library_path, "/series-main");
    assert_eq!(
        series_settings.root_folders,
        vec![
            RootFolderEntry {
                path: "/series-main".to_string(),
                is_default: true,
            },
            RootFolderEntry {
                path: "/series-archive".to_string(),
                is_default: false,
            },
        ]
    );

    let movie_library = app
        .services
        .catalog
        .libraries
        .default_for_facet(MediaFacet::Movie)
        .await
        .expect("lookup should succeed")
        .expect("default movie library");
    assert_eq!(
        movie_library
            .roots
            .iter()
            .map(|root| (root.path.clone(), root.is_default))
            .collect::<Vec<_>>(),
        vec![
            ("/movies-primary".to_string(), true),
            ("/movies-secondary".to_string(), false),
        ]
    );

    let series_library = app
        .services
        .catalog
        .libraries
        .default_for_facet(MediaFacet::Series)
        .await
        .expect("lookup should succeed")
        .expect("default series library");
    assert_eq!(
        series_library
            .roots
            .iter()
            .map(|root| (root.path.clone(), root.is_default))
            .collect::<Vec<_>>(),
        vec![
            ("/series-main".to_string(), true),
            ("/series-archive".to_string(), false),
        ]
    );
}

fn pending_import_title_request(
    facet: MediaFacet,
    name: &str,
    tvdb_id: Option<&str>,
    year: Option<i32>,
) -> NewTitle {
    NewTitle {
        options: Default::default(),
        name: name.to_string(),
        facet,
        monitored: true,
        tags: vec!["should-be-cleared".to_string()],
        external_ids: tvdb_id
            .map_or_default(|value| vec![ExternalId::new("tvdb".to_string(), value.to_string())]),
        root_folder_id: Some("should-be-cleared".to_string()),
        min_availability: Some("should-be-cleared".to_string()),
        poster_url: None,
        year,
        overview: Some("Matched overview".to_string()),
        sort_title: Some(name.to_string()),
        slug: Some(name.to_ascii_lowercase().replace(' ', "-")),
        runtime_minutes: Some(101),
        language: Some("eng".to_string()),
        content_status: Some("Released".to_string()),
    }
}

#[derive(Default)]
struct PendingImportSearchMetadataGateway {
    results: Vec<RichMetadataSearchItem>,
    /// The search type of every title search, in order.
    searched_kinds: std::sync::Mutex<Vec<String>>,
    /// The adult choice of every title search, in order.
    adult_choices: std::sync::Mutex<Vec<AdultTitles>>,
    /// Series served to hydration through the title surface, keyed by TVDB id.
    series: HashMap<i64, SeriesMetadata>,
}

#[async_trait]
impl MetadataGateway for PendingImportSearchMetadataGateway {
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Ok(self.results.clone())
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        Err(AppError::Repository("not implemented in tests".into()))
    }

    async fn search_titles(
        &self,
        _query: &str,
        kind: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
        adult_titles: AdultTitles,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        self.adult_choices
            .lock()
            .expect("adult choices lock")
            .push(adult_titles);
        self.searched_kinds
            .lock()
            .expect("searched kinds lock")
            .push(kind.to_string());
        // Like the gateway: the series search returns every series, the anime
        // search only those classified as anime.
        Ok(self
            .results
            .iter()
            .filter(|result| match (kind, result.type_hint.as_deref()) {
                ("series", Some("series" | "anime")) => true,
                (kind, hint) => hint == Some(kind),
            })
            .cloned()
            .collect())
    }

    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        _language: &str,
        _include_episodes: bool,
        _include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        let mut result = SeriesTitleBulkResult::default();
        for (ref_index, series_ref) in refs.iter().enumerate() {
            match series_ref
                .tvdb_id
                .and_then(|tvdb_id| self.series.get(&tvdb_id))
            {
                Some(series) => {
                    result.by_ref_index.insert(ref_index, series.clone());
                }
                None => result.missing_ref_indexes.push(ref_index),
            }
        }
        Ok(result)
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        Ok(BulkMetadataResult {
            movies: HashMap::new(),
            series: series_tvdb_ids
                .iter()
                .filter_map(|id| self.series.get(id).map(|series| (*id, series.clone())))
                .collect(),
        })
    }
}

fn pending_import_search_result(tvdb_id: &str, name: &str) -> RichMetadataSearchItem {
    RichMetadataSearchItem {
        is_adult: false,
        tvdb_id: tvdb_id.to_string(),
        smg_id: None,
        primary_source: None,
        external_ids: vec![],
        name: name.to_string(),
        imdb_id: None,
        slug: Some(name.to_ascii_lowercase().replace(' ', "-")),
        type_hint: Some("movie".to_string()),
        year: Some(2020),
        status: Some("Released".to_string()),
        overview: None,
        popularity: None,
        poster_url: None,
        language: Some("eng".to_string()),
        runtime_minutes: Some(101),
        sort_title: Some(name.to_string()),
    }
}

#[tokio::test]
async fn pending_import_title_search_annotates_same_library_titles_only() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(PendingImportSearchMetadataGateway {
            results: vec![
                pending_import_search_result("123456", "Other Library Movie"),
                pending_import_search_result("333333", "Existing Movie"),
                pending_import_search_result("222222", "New Movie"),
            ],
            ..Default::default()
        }),
    );

    let mut existing_request = pending_import_title_request(
        MediaFacet::Movie,
        "Existing Movie",
        Some("333333"),
        Some(2020),
    );
    existing_request.root_folder_id = None;
    existing_request.min_availability = None;
    let existing_title = app
        .create_title_without_hydration(&user, existing_request)
        .await
        .expect("seed existing title");
    let mut other_library_title = existing_title.title.clone();
    other_library_title.id = "other-library-movie-title".to_string();
    other_library_title.library_id = "other-movie-library".to_string();
    other_library_title.name = "Other Library Movie".to_string();
    other_library_title.external_ids =
        vec![ExternalId::new("tvdb".to_string(), "123456".to_string())];
    {
        let mut store = titles.store.lock().await;
        store.push(other_library_title);
        for index in 0..100 {
            let mut noise_title = existing_title.title.clone();
            noise_title.id = format!("noise-movie-title-{index}");
            noise_title.name = format!("Noise Movie {index}");
            noise_title.external_ids =
                vec![ExternalId::new("tvdb".to_string(), format!("9{index:05}"))];
            store.push(noise_title);
        }
    }

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-search-filter-1",
            MediaFacet::Movie,
            "/movies",
            "/movies/Unknown.Movie.2020.mkv",
            "Unknown Movie",
            "Existing Movie",
            Some(2020),
        ))
        .await
        .expect("seed pending import");

    let results = app
        .pending_import_title_search(
            &user,
            "movie-search-filter-1",
            "Movie",
            8,
            "eng",
            Some(2020),
        )
        .await
        .expect("search pending import titles");

    // Every candidate is returned; the one this library already owns is
    // annotated with its title id instead of being dropped, so the dialog can
    // offer "attach to existing title" rather than looking like a failure.
    let annotated = results
        .iter()
        .map(|result| {
            (
                result.item.tvdb_id.as_str(),
                result.existing_title_id.as_deref(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        annotated,
        vec![
            ("123456", None),
            ("333333", Some(existing_title.title.id.as_str())),
            ("222222", None),
        ]
    );
    assert_eq!(
        titles.external_id_batch_lookup_calls.load(Ordering::SeqCst),
        1,
        "pending-import title search should batch the same-library lookup"
    );
}

/// Matching a folder by hand is a user's search, so it follows what that user
/// is shown and not the scan, which asks for every title. The candidates the
/// scan stored are read the same way.
#[tokio::test]
async fn pending_imports_offer_adult_titles_only_to_a_user_shown_them() {
    use super::discovery_sync::hidden_facets::{ViewerSettings, allow_adult_content};

    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let gateway = Arc::new(PendingImportSearchMetadataGateway {
        results: vec![
            pending_import_search_result("820001", "Quiet Meridian"),
            RichMetadataSearchItem {
                is_adult: true,
                ..pending_import_search_result("820002", "Synthetic Adult Title")
            },
        ],
        ..Default::default()
    });
    let (app, user, _titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        gateway.clone(),
    );
    let app = app.with_test_overrides(|builder| {
        builder.with_user_ui_settings_store(Arc::new(ViewerSettings {
            hidden_facets: Vec::new(),
            hide_watched: false,
            adult_shown_to: vec!["fixture-adult-viewer".to_string()],
        }))
    });
    let mut item = build_test_unmatched_item(
        "movie-adult-choice-1",
        MediaFacet::Movie,
        "/movies",
        "/movies/Quiet.Meridian.2020.mkv",
        "Quiet Meridian",
        "Quiet Meridian",
        Some(2020),
    );
    item.search_attempts = vec![crate::LibraryScanUnmatchedSearchAttempt {
        query: "Quiet Meridian".to_string(),
        result_count: 3,
        top_results: vec![
            "Synthetic Adult Title".to_string(),
            "Quiet Meridian".to_string(),
        ],
        adult_results: crate::AdultSearchResults {
            count: 1,
            top_results: vec![0],
        },
    }];
    unmatched_items
        .upsert_library_scan_unmatched_item(&item)
        .await
        .expect("seed pending import");
    let mut viewer = user.clone();
    viewer.id = "fixture-adult-viewer".to_string();

    for (allowed, actor, shown) in [
        (true, &user, false),
        (true, &viewer, true),
        (false, &viewer, false),
    ] {
        allow_adult_content(&app, allowed).await;
        let found = app
            .pending_import_title_search(
                actor,
                "movie-adult-choice-1",
                "Quiet Meridian",
                8,
                "eng",
                None,
            )
            .await
            .expect("search pending import titles");
        assert_eq!(found.len(), if shown { 2 } else { 1 });

        let page = app
            .pending_imports(
                actor,
                MediaFacet::Movie,
                None,
                PendingImportStatus::Pending,
                50,
                0,
            )
            .await
            .expect("pending imports");
        assert_eq!(page.total, 1, "the file itself is never hidden");
        let attempt = &page.items[0].search_attempts[0];
        assert_eq!(attempt.result_count, if shown { 3 } else { 2 });
        assert_eq!(
            attempt.summary.contains("Synthetic Adult Title")
                || attempt
                    .top_results
                    .iter()
                    .any(|name| name == "Synthetic Adult Title"),
            shown
        );
    }

    assert_eq!(
        *gateway.adult_choices.lock().expect("adult choices lock"),
        [
            AdultTitles::LeaveOut,
            AdultTitles::Include,
            AdultTitles::LeaveOut
        ]
    );
}

/// An attempt stored before adult results were recorded still reads, as one
/// that holds none.
#[test]
fn an_older_search_attempt_reads_as_holding_no_adult_result() {
    let attempt: crate::LibraryScanUnmatchedSearchAttempt = scryer_codec::json::from_str(
        r#"{"query":"Quiet Meridian","result_count":1,"top_results":["Quiet Meridian"]}"#,
    )
    .expect("an older row");
    assert_eq!(attempt.adult_results, crate::AdultSearchResults::default());
}

/// One movie, one series SMG has classified as anime and one it has not, all
/// answering the same query, searched for a folder in a library of `facet`.
/// Returns the search types asked for and the names offered.
async fn folder_match_search(facet: MediaFacet) -> (Vec<String>, Vec<String>) {
    let candidate = |tvdb_id: &str, name: &str, type_hint: &str| RichMetadataSearchItem {
        is_adult: false,
        type_hint: Some(type_hint.to_string()),
        ..pending_import_search_result(tvdb_id, name)
    };
    let gateway = Arc::new(PendingImportSearchMetadataGateway {
        results: vec![
            candidate("810001", "Fixture Lantern Film", "movie"),
            candidate("810002", "Fixture Lantern Classified", "anime"),
            candidate("810003", "Fixture Lantern Unclassified", "series"),
        ],
        ..Default::default()
    });
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, _titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        gateway.clone(),
    );
    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "folder-match-search-1",
            facet,
            "/fixture-root",
            "/fixture-root/Fixture Lantern",
            "Fixture Lantern",
            "Fixture Lantern",
            None,
        ))
        .await
        .expect("seed pending import");

    let names = app
        .pending_import_title_search(
            &user,
            "folder-match-search-1",
            "Fixture Lantern",
            8,
            "eng",
            None,
        )
        .await
        .expect("search pending import titles")
        .into_iter()
        .map(|result| result.item.name)
        .collect();
    let kinds = gateway
        .searched_kinds
        .lock()
        .expect("searched kinds lock")
        .clone();
    (kinds, names)
}

#[tokio::test]
async fn pending_import_title_search_finds_an_anime_the_gateway_has_not_classified() {
    let (kinds, names) = folder_match_search(MediaFacet::Anime).await;
    assert_eq!(kinds, ["series"]);
    assert_eq!(
        names,
        ["Fixture Lantern Classified", "Fixture Lantern Unclassified"]
    );
}

#[tokio::test]
async fn pending_import_title_search_keeps_movie_and_series_libraries_on_their_own_search() {
    let (kinds, names) = folder_match_search(MediaFacet::Movie).await;
    assert_eq!(kinds, ["movie"]);
    assert_eq!(names, ["Fixture Lantern Film"]);

    let (kinds, names) = folder_match_search(MediaFacet::Series).await;
    assert_eq!(kinds, ["series"]);
    assert_eq!(
        names,
        ["Fixture Lantern Classified", "Fixture Lantern Unclassified"]
    );
}

#[tokio::test]
async fn resolving_an_anime_folder_with_a_series_result_keeps_the_library_facet() {
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let item = build_test_unmatched_item(
        "anime-resolve-series-result-1",
        MediaFacet::Anime,
        "/anime",
        "/anime/Fixture Lantern",
        "Fixture Lantern",
        "Fixture Lantern",
        None,
    );
    unmatched_items
        .upsert_library_scan_unmatched_item(&item)
        .await
        .expect("seed pending import");

    // The request carries the facet of the result, a plain series.
    let result = app
        .resolve_pending_import(
            &user,
            &item.id,
            pending_import_title_request(
                MediaFacet::Series,
                "Fixture Lantern Unclassified",
                Some("810003"),
                None,
            ),
            false,
        )
        .await
        .expect("resolve the anime folder with a series result");

    assert!(result.created);
    assert_eq!(result.title.facet, MediaFacet::Anime);
    assert_eq!(result.title.library_id, item.library_id);
}

#[tokio::test]
async fn resolve_pending_import_creates_unmonitored_movie_title_and_keeps_item_bound() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_path = tempdir.path().join("Unknown.Movie.2020.mkv");
    std::fs::write(&movie_path, b"fake-video").expect("seed movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )])
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(MockMetadataGateway {
            movies: HashMap::from([(
                123_456,
                MovieMetadata {
                    target_key: None,
                    smg_id: None,
                    primary_source: "tvdb".into(),
                    tvdb_id: Some(123_456),
                    name: "Matched Movie".into(),
                    slug: "matched-movie".into(),
                    year: Some(2020),
                    content_status: "Released".into(),
                    overview: "Matched overview".into(),
                    poster_url: "https://example.com/poster.jpg".into(),
                    background_url: None,
                    language: "eng".into(),
                    original_language: Some("eng".into()),
                    runtime_minutes: 101,
                    sort_title: "Matched Movie".into(),
                    imdb_id: "tt0123456".into(),
                    tmdb_id: None,
                    popularity: None,
                    anidb_id: None,
                    canonical_tags: vec![],
                    studio: "Test Studio".into(),
                    tmdb_release_date: Some("2020-01-01".into()),
                    ratings: Default::default(),
                    credits: Vec::new(),
                    ..Default::default()
                },
            )]),
        }),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-resolve-1",
            MediaFacet::Movie,
            tempdir.path().to_string_lossy().as_ref(),
            movie_path.to_string_lossy().as_ref(),
            "Unknown Movie",
            "Matched Movie",
            Some(2020),
        ))
        .await
        .expect("seed pending import");

    let mut request = pending_import_title_request(
        MediaFacet::Movie,
        "Matched Movie",
        Some("123456"),
        Some(2020),
    );
    request.external_ids = vec![ExternalId::new("tmdb".to_string(), "5001".to_string())];
    let result = app
        .resolve_pending_import(&user, "movie-resolve-1", request, false)
        .await
        .expect("resolve pending import");

    assert!(result.created);
    assert!(!result.title.monitored);
    assert_eq!(result.title.name, "Matched Movie");
    assert!(result.title.tags.is_empty());
    assert_ne!(result.title.root_folder_id, "should-be-cleared");
    assert_eq!(result.title.min_availability, None);
    assert_eq!(
        app.get_movie_availability_for_title(&user, &result.title.id)
            .await
            .unwrap()
            .unwrap()
            .minimum_availability,
        "released"
    );
    assert!(result.library_scan.is_none());
    assert_matches!(
        result.metadata_hydration_state,
        AddTitleHydrationState::Pending
    );
    assert!(unmatched_items.items().await.is_empty());
}

#[tokio::test]
async fn resolve_ignored_pending_import_creates_unmonitored_movie_title_and_clears_item() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_path = tempdir.path().join("Ignored.Movie.2020.mkv");
    std::fs::write(&movie_path, b"fake-video").expect("seed movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )])
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(MockMetadataGateway {
            movies: HashMap::from([(
                123_456,
                MovieMetadata {
                    target_key: None,
                    smg_id: None,
                    primary_source: "tvdb".into(),
                    tvdb_id: Some(123_456),
                    name: "Matched Movie".into(),
                    slug: "matched-movie".into(),
                    year: Some(2020),
                    content_status: "Released".into(),
                    overview: "Matched overview".into(),
                    poster_url: "https://example.com/poster.jpg".into(),
                    background_url: None,
                    language: "eng".into(),
                    original_language: Some("eng".into()),
                    runtime_minutes: 101,
                    sort_title: "Matched Movie".into(),
                    imdb_id: "tt0123456".into(),
                    tmdb_id: None,
                    popularity: None,
                    anidb_id: None,
                    canonical_tags: vec![],
                    studio: "Test Studio".into(),
                    tmdb_release_date: Some("2020-01-01".into()),
                    ratings: Default::default(),
                    credits: Vec::new(),
                    ..Default::default()
                },
            )]),
        }),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    let mut ignored_item = build_test_unmatched_item(
        "movie-resolve-ignored-1",
        MediaFacet::Movie,
        tempdir.path().to_string_lossy().as_ref(),
        movie_path.to_string_lossy().as_ref(),
        "Ignored Movie",
        "Matched Movie",
        Some(2020),
    );
    ignored_item.status = PendingImportStatus::Ignored;

    unmatched_items
        .upsert_library_scan_unmatched_item(&ignored_item)
        .await
        .expect("seed ignored import");

    let result = app
        .resolve_pending_import(
            &user,
            "movie-resolve-ignored-1",
            pending_import_title_request(
                MediaFacet::Movie,
                "Matched Movie",
                Some("123456"),
                Some(2020),
            ),
            false,
        )
        .await
        .expect("resolve ignored pending import");

    assert!(result.created);
    assert_eq!(result.title.name, "Matched Movie");
    assert!(unmatched_items.items().await.is_empty());
}

#[tokio::test]
async fn resolve_pending_import_failure_keeps_pending_item() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_path = tempdir.path().join("Unknown.Movie.2020.mkv");
    std::fs::write(&movie_path, b"fake-video").expect("seed movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )])
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) =
        bootstrap_with_scan_unmatched_tracking(settings, library_scanner, unmatched_items.clone());
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-resolve-failure-1",
            MediaFacet::Movie,
            tempdir.path().to_string_lossy().as_ref(),
            movie_path.to_string_lossy().as_ref(),
            "Unknown Movie",
            "Matched Movie",
            Some(2020),
        ))
        .await
        .expect("seed pending import");

    let error = app
        .resolve_pending_import(
            &user,
            "movie-resolve-failure-1",
            pending_import_title_request(MediaFacet::Movie, "Matched Movie", None, Some(2020)),
            false,
        )
        .await
        .expect_err("resolution should fail without tvdb id");
    assert!(!error.to_string().trim().is_empty());
    assert_eq!(unmatched_items.items().await.len(), 1);
    assert!(
        app.list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn nested_title_pending_import_rejects_boundary_rows_on_the_server() {
    let root = tempfile::tempdir().unwrap();
    let bucket = root.path().join("E");
    std::fs::create_dir_all(bucket.join("Example")).unwrap();
    let file = bucket.join("Example/movie.mkv");
    std::fs::write(&file, b"preserved").unwrap();
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            &root.path().to_string_lossy(),
        )
        .await;
    let unmatched = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched.clone(),
    );
    app.reconcile_default_library_roots().await.unwrap();
    let mut item = build_test_unmatched_item(
        "boundary-rejected",
        MediaFacet::Movie,
        &root.path().to_string_lossy(),
        &bucket.to_string_lossy(),
        "E",
        "Example",
        Some(2001),
    );
    item.reason_code = crate::LibraryScanReason::InvalidTitleBoundary.into();
    unmatched
        .upsert_library_scan_unmatched_item(&item)
        .await
        .unwrap();
    let error = app
        .resolve_pending_import(
            &user,
            &item.id,
            pending_import_title_request(MediaFacet::Movie, "Example", Some("123456"), Some(2001)),
            false,
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("not a title boundary"));
    assert_eq!(unmatched.items().await.len(), 1);
    assert_eq!(std::fs::read(file).unwrap(), b"preserved");
    assert!(
        app.list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn hydrate_titles_bulk_updates_title_name_for_selected_metadata_language() {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, METADATA_LANGUAGE_KEY, "jpn")
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items,
        Arc::new(MockMetadataGateway {
            movies: HashMap::from([(
                123_456,
                MovieMetadata {
                    target_key: None,
                    smg_id: None,
                    primary_source: "tvdb".into(),
                    tvdb_id: Some(123_456),
                    name: "サンドライン".into(),
                    slug: "sandline".into(),
                    year: Some(2021),
                    content_status: "Released".into(),
                    overview: "日本語概要".into(),
                    poster_url: "https://example.com/poster.jpg".into(),
                    background_url: None,
                    language: "jpn".into(),
                    original_language: Some("jpn".into()),
                    runtime_minutes: 155,
                    sort_title: "サンドライン".into(),
                    imdb_id: "tt1160419".into(),
                    tmdb_id: None,
                    popularity: None,
                    anidb_id: None,
                    canonical_tags: vec![],
                    studio: "Legendary".into(),
                    tmdb_release_date: Some("2021-10-22".into()),
                    ratings: Default::default(),
                    credits: Vec::new(),
                    ..Default::default()
                },
            )]),
        }),
    );

    let created = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                options: Default::default(),
                name: "Glass Harbor".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "123456".to_string())],
                root_folder_id: None,
                min_availability: None,
                poster_url: None,
                year: None,
                overview: None,
                sort_title: None,
                slug: None,
                runtime_minutes: None,
                language: None,
                content_status: None,
            },
        )
        .await
        .expect("seed untranslated title");
    let created_title = created.title;

    let mut outcome = app
        .hydrate_titles_bulk(vec![crate::catalog_workflow::HydrationTarget {
            title: created_title.clone(),
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: false,
            source: crate::catalog_workflow::HydrationSource::Interactive,
        }])
        .await
        .expect("hydrate title");

    let hydrated = outcome
        .hydrated_titles
        .remove(&created_title.id)
        .expect("hydrated title should be returned");
    assert_eq!(hydrated.name, "サンドライン");
    assert_eq!(hydrated.metadata_language.as_deref(), Some("jpn"));
    assert_eq!(hydrated.overview.as_deref(), Some("日本語概要"));

    let persisted = app
        .list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
        .await
        .expect("list titles");
    assert_eq!(persisted[0].name, "サンドライン");
    assert_eq!(persisted[0].metadata_language.as_deref(), Some("jpn"));
}

#[tokio::test]
async fn hydrate_titles_bulk_persists_movie_tmdb_external_id() {
    let mut movie = make_movie_metadata(91_501, "Hydrated Movie");
    movie.imdb_id = "tt9150100".to_string();
    movie.tmdb_id = Some(815_010);
    movie.anidb_id = Some(715_010);
    let metadata_gateway = Arc::new(MockMetadataGateway {
        // This test gateway remains TVDB-keyed; TMDB-primary rows are not in this map.
        movies: HashMap::from([(movie.tvdb_id.unwrap_or(0), movie)]),
    });
    let (app, _user, titles) = bootstrap_with_metadata_gateway_and_titles(metadata_gateway);
    let title = make_due_hydration_title("movie-tmdb-hydration", MediaFacet::Movie, 91_501);

    TitleRepository::create(&*titles, title.clone())
        .await
        .expect("seed due movie title");

    let mut outcome = app
        .hydrate_titles_bulk(vec![crate::catalog_workflow::HydrationTarget {
            title: title.clone(),
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: false,
            source: crate::catalog_workflow::HydrationSource::Interactive,
        }])
        .await
        .expect("hydrate title");

    let hydrated = outcome
        .hydrated_titles
        .remove(&title.id)
        .expect("hydrated title should be returned");
    assert!(
        hydrated
            .external_ids
            .iter()
            .any(|external_id| { external_id.source == "tmdb" && external_id.value == "815010" })
    );

    let persisted = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load hydrated title")
        .expect("hydrated title should exist");
    assert!(
        persisted
            .external_ids
            .iter()
            .any(|external_id| { external_id.source == "tmdb" && external_id.value == "815010" })
    );
}

#[tokio::test]
async fn background_hydration_completes_without_inline_recommendation_refresh() {
    let recommendation_calls = Arc::new(AtomicUsize::new(0));
    let recommendation_release = Arc::new(Notify::new());
    let metadata_gateway = Arc::new(CountingRecommendationMetadataGateway {
        movies: HashMap::from([(91_601, make_movie_metadata(91_601, "Hydrated Movie"))]),
        title_recommendation_calls: Arc::clone(&recommendation_calls),
        recommendation_release: Some(Arc::clone(&recommendation_release)),
    });
    let (app, _user, titles) = bootstrap_with_metadata_gateway_and_titles(metadata_gateway);
    let title = make_due_hydration_title("movie-background-hydration", MediaFacet::Movie, 91_601);
    TitleRepository::create(&*titles, title.clone())
        .await
        .expect("seed due movie title");
    let mut outcome = timeout(
        TEST_WAIT_DEADLINE,
        app.hydrate_titles_bulk(vec![crate::catalog_workflow::HydrationTarget {
            title: title.clone(),
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: false,
            source: crate::catalog_workflow::HydrationSource::BackgroundDue,
        }]),
    )
    .await
    .expect("background hydration should not wait for recommendation refresh")
    .expect("hydrate title");

    recommendation_release.notify_one();

    assert!(
        outcome.hydrated_titles.remove(&title.id).is_some(),
        "metadata persistence should complete hydration"
    );
    assert!(
        recommendation_calls.load(Ordering::SeqCst) <= 1,
        "background hydration may queue one async recommendation refresh"
    );
}

#[tokio::test]
async fn interactive_hydration_queues_recommendations_off_the_hydration_path() {
    let recommendation_calls = Arc::new(AtomicUsize::new(0));
    let recommendation_release = Arc::new(Notify::new());
    let metadata_gateway = Arc::new(CountingRecommendationMetadataGateway {
        movies: HashMap::from([(91_602, make_movie_metadata(91_602, "Hydrated Movie"))]),
        title_recommendation_calls: Arc::clone(&recommendation_calls),
        recommendation_release: Some(Arc::clone(&recommendation_release)),
    });
    let (app, _user, titles) = bootstrap_with_metadata_gateway_and_titles(metadata_gateway);
    let title = make_due_hydration_title("movie-interactive-hydration", MediaFacet::Movie, 91_602);
    TitleRepository::create(&*titles, title.clone())
        .await
        .expect("seed due movie title");

    timeout(
        TEST_WAIT_DEADLINE,
        app.hydrate_titles_bulk(vec![crate::catalog_workflow::HydrationTarget {
            title,
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: false,
            source: crate::catalog_workflow::HydrationSource::Interactive,
        }]),
    )
    .await
    .expect("interactive hydration should not wait for recommendation refresh")
    .expect("hydrate title");

    wait_until(
        "the queued recommendation refresh to reach the metadata gateway",
        || async { recommendation_calls.load(Ordering::SeqCst) > 0 },
    )
    .await;
    assert_eq!(
        recommendation_calls.load(Ordering::SeqCst),
        1,
        "interactive hydration should queue one recommendation refresh"
    );
    recommendation_release.notify_one();
}

#[tokio::test]
async fn resolve_pending_import_rejects_existing_title_in_same_library() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_path = tempdir.path().join("Missing.Movie.2020.mkv");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner.set_library_files(vec![]).await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) =
        bootstrap_with_scan_unmatched_tracking(settings, library_scanner, unmatched_items.clone());
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    let existing_title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                options: Default::default(),
                name: "Existing Movie".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "123456".to_string())],
                root_folder_id: None,
                min_availability: None,
                poster_url: None,
                year: Some(2020),
                overview: None,
                sort_title: None,
                slug: None,
                runtime_minutes: None,
                language: None,
                content_status: None,
            },
        )
        .await
        .expect("seed existing title");
    let existing_title = existing_title.title;
    app.services
        .catalog
        .titles
        .set_folder_path(&existing_title.id, "/existing/movies/Existing Movie")
        .await
        .expect("set original folder path");

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-resolve-existing-failure-1",
            MediaFacet::Movie,
            tempdir.path().to_string_lossy().as_ref(),
            movie_path.to_string_lossy().as_ref(),
            "Unknown Movie",
            "Existing Movie",
            Some(2020),
        ))
        .await
        .expect("seed pending import");

    let error = app
        .resolve_pending_import(
            &user,
            "movie-resolve-existing-failure-1",
            pending_import_title_request(
                MediaFacet::Movie,
                "Existing Movie",
                Some("123456"),
                Some(2020),
            ),
            false,
        )
        .await
        .expect_err("resolution should fail when title already exists");
    assert!(
        error
            .to_string()
            .contains("title already exists in this library")
    );
    assert_eq!(unmatched_items.items().await.len(), 1);

    let refreshed_title = app
        .services
        .catalog
        .titles
        .get_by_id(&existing_title.id)
        .await
        .expect("load existing title")
        .expect("existing title should still exist");
    assert_eq!(
        refreshed_title.folder_path.as_deref(),
        Some("/existing/movies/Existing Movie")
    );
}

#[tokio::test]
async fn resolve_pending_import_attaches_movie_to_existing_title_in_same_library() {
    pending_movie_attachment_preserves_boundary(false).await;
}

#[tokio::test]
async fn nested_title_pending_import_claims_movie_folder_not_bucket() {
    pending_movie_attachment_preserves_boundary(true).await;
}

async fn pending_movie_attachment_preserves_boundary(nested: bool) {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_path = tempdir.path().join(if nested {
        "E/Example/Missing.Movie.2020.mkv"
    } else {
        "Missing.Movie.2020.mkv"
    });
    std::fs::create_dir_all(movie_path.parent().unwrap()).unwrap();
    let expected_folder =
        nested.then(|| movie_path.parent().unwrap().to_string_lossy().to_string());
    let sibling = tempdir.path().join("E/Echo/echo.mkv");
    if nested {
        std::fs::create_dir_all(sibling.parent().unwrap()).unwrap();
        std::fs::write(&sibling, b"sibling remains").unwrap();
    }
    tokio::fs::write(&movie_path, b"movie")
        .await
        .expect("create pending movie");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![LibraryFile {
            path: movie_path.to_string_lossy().to_string(),
            display_name: "Missing.Movie.2020".to_string(),
            nfo_path: None,
            size_bytes: Some(5),
            source_signature_scheme: None,
            source_signature_value: None,
        }])
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(HydratingMovieSearchGateway {
            search_item: MetadataSearchItem {
                is_adult: false,
                tvdb_id: "123456".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Existing Movie".to_string(),
                year: Some(2020),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".to_string()],
            },
            movie: make_movie_metadata(123456, "Existing Movie"),
        }),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    let existing_title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                options: Default::default(),
                name: "Existing Movie".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                tags: vec![],
                external_ids: vec![ExternalId::new("tvdb".to_string(), "123456".to_string())],
                root_folder_id: None,
                min_availability: None,
                poster_url: None,
                year: Some(2020),
                overview: None,
                sort_title: None,
                slug: None,
                runtime_minutes: None,
                language: None,
                content_status: None,
            },
        )
        .await
        .expect("seed existing title");
    let existing_title = existing_title.title;

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "movie-resolve-attach-1",
            MediaFacet::Movie,
            tempdir.path().to_string_lossy().as_ref(),
            movie_path.to_string_lossy().as_ref(),
            "Unknown Movie",
            "Existing Movie",
            Some(2020),
        ))
        .await
        .expect("seed pending import");

    let result = app
        .resolve_pending_import(
            &user,
            "movie-resolve-attach-1",
            pending_import_title_request(
                MediaFacet::Movie,
                "Existing Movie",
                Some("123456"),
                Some(2020),
            ),
            true,
        )
        .await
        .expect("attach pending import to the existing title");

    assert!(!result.created);
    assert_eq!(result.title.id, existing_title.id);
    assert_eq!(result.title.folder_path, expected_folder);
    assert_eq!(
        app.services
            .catalog
            .titles
            .get_by_id(&existing_title.id)
            .await
            .expect("reload attached movie title")
            .expect("attached movie title")
            .folder_path,
        expected_folder
    );
    assert!(
        result
            .library_scan
            .as_ref()
            .is_some_and(|summary| summary.imported > 0 || summary.matched > 0)
    );
    // The pending row is consumed only after its file is durably associated.
    assert!(unmatched_items.items().await.is_empty());
    let media_files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&existing_title.id)
        .await
        .expect("load attached movie media");
    assert!(
        media_files
            .iter()
            .any(|file| file.file_path == movie_path.to_string_lossy())
    );
    app.scan_title_library(&user, &existing_title.id)
        .await
        .expect("rescan attached movie");
    assert!(
        app.services
            .library
            .media_files
            .list_media_files_for_title(&existing_title.id)
            .await
            .expect("load rescanned movie media")
            .iter()
            .any(|file| file.file_path == movie_path.to_string_lossy())
    );
    assert_eq!(
        app.list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
            .await
            .expect("list movie titles")
            .len(),
        1,
        "attaching must not create a second title"
    );
    if nested {
        assert_eq!(std::fs::read(sibling).unwrap(), b"sibling remains");
    }
}

#[tokio::test]
async fn resolve_pending_import_attaches_series_to_existing_title_in_same_library() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );

    let existing_title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Existing Show".to_string(),
                facet: MediaFacet::Series,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "654321".to_string())],
                ..NewTitle::default()
            },
        )
        .await
        .expect("seed existing series title");
    let existing_title = existing_title.title;

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "series-resolve-attach-1",
            MediaFacet::Series,
            "/shows",
            "/shows/Unknown Show",
            "Unknown Show",
            "Existing Show",
            None,
        ))
        .await
        .expect("seed pending import");

    let result = app
        .resolve_pending_import(
            &user,
            "series-resolve-attach-1",
            pending_import_title_request(MediaFacet::Series, "Existing Show", Some("654321"), None),
            true,
        )
        .await
        .expect("attach pending import to the existing series title");

    assert!(!result.created);
    assert_eq!(result.title.id, existing_title.id);
    // A series pending import stays pending, bound to the title, so the user
    // can still pick episodes - the same state the create path produces.
    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].title_id.as_deref(),
        Some(existing_title.id.as_str())
    );
    assert_eq!(items[0].status, PendingImportStatus::Pending);
}

#[tokio::test]
async fn resolve_pending_import_attaches_series_folder_to_existing_title() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let series_folder = series_root.join("Fixture Drama (2026)");
    std::fs::create_dir_all(&series_folder).expect("create series folder");
    let matched_path = series_folder.join("Fixture Drama - S01E01 - Opening WEBDL-1080p.mkv");
    let stray_path = series_folder.join("Fixture Drama - Behind The Scenes.mkv");
    std::fs::write(&matched_path, vec![0_u8; 128]).expect("write matched episode file");
    std::fs::write(&stray_path, vec![0_u8; 128]).expect("write stray file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[
            matched_path.as_path(),
            stray_path.as_path(),
        ]))
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let existing_title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Fixture Drama".to_string(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                external_ids: vec![ExternalId::new("tvdb".to_string(), "778899".to_string())],
                ..NewTitle::default()
            },
        )
        .await
        .expect("seed existing series title")
        .title;
    {
        // The title already carries its metadata, so attaching a folder scans
        // instead of re-hydrating it through the metadata gateway.
        let mut store = titles.store.lock().await;
        let stored = store
            .iter_mut()
            .find(|candidate| candidate.id == existing_title.id)
            .expect("stored title");
        stored.metadata_fetched_at = Some(Utc::now());
        stored.metadata_language = Some("eng".to_string());
    }
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: existing_title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    app.services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: existing_title.id.clone(),
            collection_id: Some(season.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Opening".to_string()),
            air_date: Some("2026-01-01".to_string()),
            duration_seconds: Some(420),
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
            created_at: Utc::now(),
        })
        .await
        .expect("create episode");

    let item = build_test_unmatched_item(
        "series-folder-attach-1",
        MediaFacet::Series,
        series_root.to_string_lossy().as_ref(),
        series_folder.to_string_lossy().as_ref(),
        "Fixture Drama (2026)",
        "Fixture Drama",
        Some(2026),
    );
    unmatched_items
        .upsert_library_scan_unmatched_item(&item)
        .await
        .expect("seed folder-level pending import");

    let result = app
        .resolve_pending_import(
            &user,
            &item.id,
            pending_import_title_request(
                MediaFacet::Series,
                "Fixture Drama",
                Some("778899"),
                Some(2026),
            ),
            true,
        )
        .await
        .expect("attach the series folder to the existing title");

    assert!(!result.created);
    assert_eq!(result.title.id, existing_title.id);
    assert_eq!(
        result.title.folder_path.as_deref(),
        Some(series_folder.to_string_lossy().as_ref()),
        "attaching a folder must claim it for the title"
    );
    let summary = result
        .library_scan
        .expect("a folder attach reports the scan it ran");
    assert_eq!(summary.scanned, 2);
    assert_eq!(summary.matched, 1);
    assert_eq!(summary.unmatched, 1);

    let media_files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&existing_title.id)
        .await
        .expect("list attached media files");
    assert_eq!(media_files.len(), 1);
    assert_eq!(media_files[0].file_path, matched_path.to_string_lossy());

    let remaining = unmatched_items.items().await;
    assert!(
        remaining
            .iter()
            .all(|pending| pending.item_path != series_folder.to_string_lossy()),
        "the folder-level pending row must be gone once the folder is attached"
    );
    let stray_item = remaining
        .iter()
        .find(|pending| pending.item_path == stray_path.to_string_lossy())
        .expect("a file the scan could not place becomes its own pending row");
    assert_eq!(
        stray_item.title_id.as_deref(),
        Some(existing_title.id.as_str()),
        "leftover files stay bound to the title so they can be bound per file"
    );
    assert_eq!(stray_item.status, PendingImportStatus::Pending);
}

#[tokio::test]
async fn resolve_pending_import_creating_series_title_from_folder_claims_folder_and_splits_files() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_root = tempdir.path().join("series");
    let series_folder = series_root.join("Fixture Drama (2026)");
    std::fs::create_dir_all(&series_folder).expect("create series folder");
    let first_path = series_folder.join("Fixture Drama - S01E01 - Opening WEBDL-1080p.mkv");
    let second_path = series_folder.join("Fixture Drama - S01E02 - Second WEBDL-1080p.mkv");
    std::fs::write(&first_path, vec![0_u8; 128]).expect("write first file");
    std::fs::write(&second_path, vec![0_u8; 128]).expect("write second file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            series_root.to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[
            first_path.as_path(),
            second_path.as_path(),
        ]))
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, _titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(PendingImportSearchMetadataGateway {
            // The folder scan hydrates the brand-new title before it walks
            // the files; this series has no episodes yet, so nothing matches.
            series: HashMap::from([(
                778_899,
                SeriesMetadata {
                    tvdb_id: 778_899,
                    name: "Fixture Drama".to_string(),
                    sort_name: "Fixture Drama".to_string(),
                    slug: "fixture-drama".to_string(),
                    year: Some(2026),
                    ..Default::default()
                },
            )]),
            ..Default::default()
        }),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let item = build_test_unmatched_item(
        "series-folder-create-1",
        MediaFacet::Series,
        series_root.to_string_lossy().as_ref(),
        series_folder.to_string_lossy().as_ref(),
        "Fixture Drama (2026)",
        "Fixture Drama",
        Some(2026),
    );
    unmatched_items
        .upsert_library_scan_unmatched_item(&item)
        .await
        .expect("seed folder-level pending import");

    let result = app
        .resolve_pending_import(
            &user,
            &item.id,
            pending_import_title_request(
                MediaFacet::Series,
                "Fixture Drama",
                Some("778899"),
                Some(2026),
            ),
            false,
        )
        .await
        .expect("create a series title from the folder");

    assert!(result.created);
    assert_eq!(
        result.title.folder_path.as_deref(),
        Some(series_folder.to_string_lossy().as_ref()),
        "creating a title from a folder must claim the folder"
    );
    assert_eq!(
        result.title.options.monitor_type,
        Some(scryer_domain::MonitorType::FutureEpisodes),
        "a title created from a pending import takes the library's default monitoring"
    );
    let summary = result
        .library_scan
        .expect("a folder resolution reports the scan it ran");
    assert_eq!(summary.scanned, 2);
    assert_eq!(
        summary.matched, 0,
        "a new title has no episodes to match yet"
    );
    assert_eq!(summary.unmatched, 2);

    let remaining = unmatched_items.items().await;
    assert!(
        remaining
            .iter()
            .all(|pending| pending.item_path != series_folder.to_string_lossy()),
        "the folder-level pending row must not stay bound to a directory"
    );
    for path in [&first_path, &second_path] {
        let file_item = remaining
            .iter()
            .find(|pending| pending.item_path == path.to_string_lossy())
            .expect("each file becomes its own pending row");
        assert_eq!(
            file_item.title_id.as_deref(),
            Some(result.title.id.as_str())
        );
        assert_eq!(file_item.status, PendingImportStatus::Pending);
    }
}

#[tokio::test]
async fn title_bound_directory_pending_import_releases_its_stale_title_link() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let series_folder = tempdir.path().join("Fixture Drama (2026)");
    std::fs::create_dir_all(&series_folder).expect("create series folder");

    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Fixture Drama".to_string(),
                facet: MediaFacet::Series,
                monitored: true,
                ..NewTitle::default()
            },
        )
        .await
        .expect("seed existing series title")
        .title;

    // A row attached before folder binding existed: title-bound, but its path
    // is the series directory, so no file can be bound to an episode.
    let mut legacy = build_test_unmatched_item(
        "series-legacy-folder-bind-1",
        MediaFacet::Series,
        tempdir.path().to_string_lossy().as_ref(),
        series_folder.to_string_lossy().as_ref(),
        "Fixture Drama (2026)",
        "Fixture Drama",
        None,
    );
    legacy.title_id = Some(title.id.clone());
    unmatched_items
        .upsert_library_scan_unmatched_item(&legacy)
        .await
        .expect("seed legacy title-bound folder row");

    let preview_error = app
        .preview_title_bound_pending_import(&user, &legacy.id)
        .await
        .expect_err("a directory cannot be previewed for episode binding");
    assert!(
        preview_error.to_string().contains("folder, not a file"),
        "unexpected error: {preview_error}"
    );
    let released = unmatched_items.items().await;
    assert_eq!(released.len(), 1);
    assert_eq!(
        released[0].title_id, None,
        "the stale title link must be released so the folder can be attached again"
    );

    // The same repair happens for API clients that call the bind mutation.
    unmatched_items
        .upsert_library_scan_unmatched_item(&legacy)
        .await
        .expect("restore legacy title-bound folder row");
    let bind_error = app
        .bind_title_bound_pending_import(&user, &legacy.id, None, &["episode-1".to_string()])
        .await
        .expect_err("a directory cannot be bound to episodes");
    assert!(
        bind_error.to_string().contains("folder, not a file"),
        "unexpected error: {bind_error}"
    );
    assert_eq!(unmatched_items.items().await[0].title_id, None);
}

#[tokio::test]
async fn resolve_pending_movie_attach_keeps_item_when_title_owns_another_folder() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_path = tempdir.path().join("Missing.Movie.2020.mkv");
    tokio::fs::write(&movie_path, b"movie").await.unwrap();
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    app.reconcile_default_library_roots().await.unwrap();
    let title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Existing Movie".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "123456".to_string())],
                root_folder_id: None,
                year: Some(2020),
                ..NewTitle::default()
            },
        )
        .await
        .unwrap()
        .title;
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, "/other/movie")
        .await
        .unwrap();
    let item = build_test_unmatched_item(
        "movie-ownership-conflict-1",
        MediaFacet::Movie,
        tempdir.path().to_string_lossy().as_ref(),
        movie_path.to_string_lossy().as_ref(),
        "Unknown Movie",
        "Existing Movie",
        Some(2020),
    );
    unmatched_items
        .upsert_library_scan_unmatched_item(&item)
        .await
        .unwrap();
    let error = app
        .resolve_pending_import(
            &user,
            &item.id,
            pending_import_title_request(
                MediaFacet::Movie,
                "Existing Movie",
                Some("123456"),
                Some(2020),
            ),
            true,
        )
        .await
        .expect_err("other folder must not be attached");
    assert!(error.to_string().contains("already owns another folder"));
    assert_eq!(unmatched_items.items().await.len(), 1);
}

#[tokio::test]
async fn resolve_pending_movie_directory_retries_until_every_file_is_attached() {
    let tempdir = tempfile::tempdir().unwrap();
    let directory = tempdir.path().join("Existing Movie (2020)");
    tokio::fs::create_dir(&directory).await.unwrap();
    let first = directory.join("Existing.Movie.2020.1080p.mkv");
    let second = directory.join("Existing.Movie.2020.2160p.mkv");
    tokio::fs::write(&first, b"first").await.unwrap();
    let scanner = Arc::new(MutableLibraryScanner::default());
    scanner
        .set_library_files(vec![
            LibraryFile {
                path: first.to_string_lossy().to_string(),
                display_name: "first".into(),
                nfo_path: None,
                size_bytes: Some(5),
                source_signature_scheme: None,
                source_signature_value: None,
            },
            LibraryFile {
                path: second.to_string_lossy().to_string(),
                display_name: "second".into(),
                nfo_path: None,
                size_bytes: Some(6),
                source_signature_scheme: None,
                source_signature_value: None,
            },
        ])
        .await;
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        scanner,
        unmatched_items.clone(),
        Arc::new(HydratingMovieSearchGateway {
            search_item: MetadataSearchItem {
                is_adult: false,
                tvdb_id: "123456".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Existing Movie".to_string(),
                year: Some(2020),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".to_string()],
            },
            movie: make_movie_metadata(123456, "Existing Movie"),
        }),
    );
    app.reconcile_default_library_roots().await.unwrap();
    let title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Existing Movie".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "123456".to_string())],
                root_folder_id: None,
                year: Some(2020),
                ..NewTitle::default()
            },
        )
        .await
        .unwrap()
        .title;
    let item = build_test_unmatched_item(
        "movie-directory-retry-1",
        MediaFacet::Movie,
        tempdir.path().to_string_lossy().as_ref(),
        directory.to_string_lossy().as_ref(),
        "Existing Movie",
        "Existing Movie",
        Some(2020),
    );
    unmatched_items
        .upsert_library_scan_unmatched_item(&item)
        .await
        .unwrap();
    let request = pending_import_title_request(
        MediaFacet::Movie,
        "Existing Movie",
        Some("123456"),
        Some(2020),
    );
    assert!(
        app.resolve_pending_import(&user, &item.id, request.clone(), true)
            .await
            .is_err()
    );
    let first_items = unmatched_items.items().await;
    assert!(first_items.iter().any(|pending| pending.id == item.id));
    assert!(
        app.services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap()
            .iter()
            .any(|file| file.file_path == first.to_string_lossy())
    );
    tokio::fs::write(&second, b"second").await.unwrap();
    let result = app
        .resolve_pending_import(&user, &item.id, request, true)
        .await
        .unwrap();
    assert_eq!(
        result.title.folder_path.as_deref(),
        Some(directory.to_string_lossy().as_ref())
    );
    let remaining_items = unmatched_items.items().await;
    assert!(remaining_items.iter().all(|pending| pending.id != item.id));
    // The file missing on the first attempt was judged not found, not
    // recorded as unreadable.
    assert!(
        remaining_items
            .iter()
            .all(|pending| pending.item_path != second.to_string_lossy())
    );
    let media_files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    assert_eq!(media_files.len(), 2);
    let paths = media_files
        .into_iter()
        .map(|file| file.file_path)
        .collect::<HashSet<_>>();
    assert_eq!(paths.len(), 2);
    assert!(paths.contains(&first.to_string_lossy().to_string()));
    assert!(paths.contains(&second.to_string_lossy().to_string()));
}

#[tokio::test]
async fn ownership_conflict_pending_import_cannot_be_bound_or_adopted() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Case Split Fixture".to_string(),
                facet: MediaFacet::Series,
                monitored: true,
                ..NewTitle::default()
            },
        )
        .await
        .expect("seed existing title")
        .title;
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, "/series/CASE SPLIT FIXTURE")
        .await
        .expect("set owned folder");
    let mut conflict = build_test_unmatched_item(
        "series-ownership-conflict-1",
        MediaFacet::Series,
        "/series",
        "/series/Case Split Fixture/Season 01/Case Split Fixture - S01E01.mkv",
        "Case Split Fixture",
        "Case Split Fixture",
        None,
    );
    conflict.title_id = Some(title.id.clone());
    conflict.reason_code = crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder.into();
    unmatched_items
        .upsert_library_scan_unmatched_item(&conflict)
        .await
        .expect("seed ownership conflict");

    let resolve_error = app
        .resolve_pending_import(
            &user,
            &conflict.id,
            pending_import_title_request(
                MediaFacet::Series,
                "Case Split Fixture",
                Some("123"),
                None,
            ),
            false,
        )
        .await
        .expect_err("ownership conflict must not be adopted");
    let preview_error = app
        .preview_title_bound_pending_import(&user, &conflict.id)
        .await
        .expect_err("ownership conflict must not be previewed for binding");
    let bind_error = app
        .bind_title_bound_pending_import(&user, &conflict.id, None, &[])
        .await
        .expect_err("ownership conflict must not be bound");

    for error in [resolve_error, preview_error, bind_error] {
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::FolderOwnershipConflict)
        );
    }
    assert_eq!(unmatched_items.items().await, vec![conflict]);
}

struct FixMatchFixture {
    _tempdir: tempfile::TempDir,
    app: AppUseCase,
    user: User,
    unmatched_items: Arc<TrackingLibraryScanUnmatchedItemRepo>,
    folder: std::path::PathBuf,
    file: std::path::PathBuf,
    wrong_title: Title,
    wrong_folder: String,
    conflict: LibraryScanUnmatchedItem,
}

/// A movie folder the scan bound to a same-name title that already owns its
/// own folder: the shape "Fix Match" repairs.
async fn fix_match_fixture() -> FixMatchFixture {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let folder = tempdir.path().join("Quiet Meridian (2023)");
    tokio::fs::create_dir(&folder).await.unwrap();
    let file = folder.join("Quiet.Meridian.2023.1080p.mkv");
    tokio::fs::write(&file, b"movie").await.unwrap();
    let wrong_folder = tempdir
        .path()
        .join("Quiet Meridian (1960)")
        .to_string_lossy()
        .to_string();
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        Arc::new(MockMetadataGateway {
            movies: HashMap::from([(900_777, make_movie_metadata(900_777, "Quiet Meridian"))]),
        }),
    );
    app.reconcile_default_library_roots().await.unwrap();
    let wrong_title = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Quiet Meridian".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "900111".to_string())],
                root_folder_id: None,
                year: Some(1960),
                ..NewTitle::default()
            },
        )
        .await
        .unwrap()
        .title;
    app.services
        .catalog
        .titles
        .set_folder_path(&wrong_title.id, &wrong_folder)
        .await
        .unwrap();
    let wrong_title = app
        .services
        .catalog
        .titles
        .get_by_id(&wrong_title.id)
        .await
        .unwrap()
        .expect("wrong title");
    let mut conflict = build_test_unmatched_item(
        "movie-fix-match-1",
        MediaFacet::Movie,
        tempdir.path().to_string_lossy().as_ref(),
        file.to_string_lossy().as_ref(),
        "Quiet Meridian",
        "Quiet Meridian",
        Some(2023),
    );
    conflict.title_id = Some(wrong_title.id.clone());
    conflict.reason_code = crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder.into();
    unmatched_items
        .upsert_library_scan_unmatched_item(&conflict)
        .await
        .unwrap();
    FixMatchFixture {
        _tempdir: tempdir,
        app,
        user,
        unmatched_items,
        folder,
        file,
        wrong_title,
        wrong_folder,
        conflict,
    }
}

async fn assert_wrong_title_untouched(fixture: &FixMatchFixture) {
    let reread = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&fixture.wrong_title.id)
        .await
        .unwrap()
        .expect("the previously bound title still exists");
    assert_eq!(
        reread.folder_path.as_deref(),
        Some(fixture.wrong_folder.as_str())
    );
    assert_eq!(reread.external_ids, fixture.wrong_title.external_ids);
    assert!(
        fixture
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&fixture.wrong_title.id)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn fix_match_rebinds_an_ownership_conflict_to_an_existing_title() {
    let fixture = fix_match_fixture().await;
    let chosen = fixture
        .app
        .create_title_without_hydration(
            &fixture.user,
            NewTitle {
                name: "Quiet Meridian".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "900777".to_string())],
                root_folder_id: None,
                year: Some(2023),
                ..NewTitle::default()
            },
        )
        .await
        .unwrap()
        .title;

    let result = fixture
        .app
        .resolve_pending_import(
            &fixture.user,
            &fixture.conflict.id,
            pending_import_title_request(
                MediaFacet::Movie,
                "Quiet Meridian",
                Some("900777"),
                Some(2023),
            ),
            true,
        )
        .await
        .expect("fix match binds the chosen title");

    assert_eq!(result.title.id, chosen.id);
    assert!(!result.created);
    assert_eq!(
        result.title.folder_path.as_deref(),
        Some(fixture.folder.to_string_lossy().as_ref())
    );
    assert!(
        fixture
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&chosen.id)
            .await
            .unwrap()
            .iter()
            .any(|media| media.file_path == fixture.file.to_string_lossy())
    );
    assert!(fixture.unmatched_items.items().await.is_empty());
    assert_wrong_title_untouched(&fixture).await;
}

#[tokio::test]
async fn fix_match_creates_the_chosen_title_and_clears_the_conflict() {
    let fixture = fix_match_fixture().await;

    let result = fixture
        .app
        .resolve_pending_import(
            &fixture.user,
            &fixture.conflict.id,
            pending_import_title_request(
                MediaFacet::Movie,
                "Quiet Meridian",
                Some("900777"),
                Some(2023),
            ),
            false,
        )
        .await
        .expect("fix match creates the chosen title");

    assert!(result.created);
    assert_ne!(result.title.id, fixture.wrong_title.id);
    assert!(fixture.unmatched_items.items().await.is_empty());
    assert_wrong_title_untouched(&fixture).await;
}

#[tokio::test]
async fn fix_match_refuses_a_title_that_owns_another_folder() {
    let fixture = fix_match_fixture().await;
    let chosen = fixture
        .app
        .create_title_without_hydration(
            &fixture.user,
            NewTitle {
                name: "Quiet Meridian".to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: vec![ExternalId::new("tvdb".to_string(), "900777".to_string())],
                root_folder_id: None,
                year: Some(2023),
                ..NewTitle::default()
            },
        )
        .await
        .unwrap()
        .title;
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(&chosen.id, "/elsewhere/Quiet Meridian")
        .await
        .unwrap();

    for (request_tvdb, attach) in [("900777", true), ("900111", true)] {
        let error = fixture
            .app
            .resolve_pending_import(
                &fixture.user,
                &fixture.conflict.id,
                pending_import_title_request(
                    MediaFacet::Movie,
                    "Quiet Meridian",
                    Some(request_tvdb),
                    None,
                ),
                attach,
            )
            .await
            .expect_err("a title owning another folder is refused");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::folder_ownership::FolderOwnershipReason::TitleAlreadyOwnsAnotherFolder.code()),
            "tvdb {request_tvdb}"
        );
        assert_eq!(
            fixture.unmatched_items.items().await,
            vec![fixture.conflict.clone()]
        );
    }
    assert_wrong_title_untouched(&fixture).await;
}

// ── #224: a scan assigns and heals the root it actually walked ────────────

async fn library_root_id_for_path(
    app: &AppUseCase,
    facet: &MediaFacet,
    path: &std::path::Path,
) -> String {
    let library_id = scryer_domain::default_library_id_for_facet(facet);
    let library = app
        .services
        .catalog
        .libraries
        .get_by_id(&library_id)
        .await
        .expect("load library")
        .expect("library exists");
    let wanted = crate::catalog_workflow::normalize_library_root_path(&path.to_string_lossy());
    library
        .roots
        .iter()
        .find(|root| crate::catalog_workflow::normalize_library_root_path(&root.path) == wanted)
        .map(|root| root.id.clone())
        .unwrap_or_else(|| panic!("root {} should be configured", path.display()))
}

/// A movie found under the library's *second* root belongs to that root. It
/// used to land on the library default, which then made every rename of it
/// propose a cross-root move (#224).
#[tokio::test]
async fn movie_full_scan_assigns_the_root_the_candidate_was_found_under() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let default_root = tempdir.path().join("movies-default");
    let second_root = tempdir.path().join("movies-second");
    std::fs::create_dir_all(&default_root).expect("create default root");
    let movie_folder = second_root.join("Harbor Kestrels (2020)");
    std::fs::create_dir_all(&movie_folder).expect("create movie folder");
    let movie_file = movie_folder.join("Harbor.Kestrels.2020.mkv");
    std::fs::write(&movie_file, b"movie").expect("write movie file");
    let movie_path = movie_file.to_string_lossy().to_string();

    let mut scan_hints = LibraryScanHintSet::new();
    scan_hints.push(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportRadarr,
        facet: LibraryScanHintFacet::Movie,
        path_key: crate::library_scan_file_leaf_key(&movie_path).expect("file leaf path key"),
        full_path_key: crate::library_scan_file_full_path_key(&movie_path),
        ids: vec![
            ExternalIdHint::normalized(ExternalIdProvider::Tmdb, "7777")
                .expect("normalized tmdb id"),
        ],
    });

    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(&movie_path)])
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(RecordingExactIdMetadataGateway::with_tmdb_primary_movie_matches()),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&default_root, true),
            build_root_folder_entry(&second_root, false),
        ],
    )
    .await
    .expect("store movie roots");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted movie scan");
    wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
        matches!(
            session.status,
            LibraryScanStatus::Completed | LibraryScanStatus::Warning
        )
    })
    .await;

    let titles = app
        .list_titles_unpaged(&user, Some(MediaFacet::Movie), None, None)
        .await
        .expect("list movie titles");
    assert_eq!(titles.len(), 1);
    let second_root_id = library_root_id_for_path(&app, &MediaFacet::Movie, &second_root).await;
    assert_ne!(
        second_root_id,
        library_root_id_for_path(&app, &MediaFacet::Movie, &default_root).await
    );
    assert_eq!(
        titles[0].root_folder_id, second_root_id,
        "a movie discovered under the second root belongs to that root"
    );
}

/// The series side of the same rule.
#[tokio::test]
async fn series_full_scan_assigns_the_root_the_candidate_was_found_under() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let default_root = tempdir.path().join("series-default");
    let second_root = tempdir.path().join("series-second");
    std::fs::create_dir_all(&default_root).expect("create default root");
    let folder = second_root.join("Tidewater Signals (1999)");
    std::fs::create_dir_all(&folder).expect("create show folder");
    std::fs::write(folder.join("Tidewater.Signals.S01E01.mkv"), b"episode").unwrap();
    let folder_path = folder.to_string_lossy().to_string();

    let mut scan_hints = LibraryScanHintSet::new();
    scan_hints.push(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportSonarr,
        facet: LibraryScanHintFacet::Series,
        path_key: crate::library_scan_folder_leaf_key(&folder_path).expect("folder leaf path key"),
        full_path_key: crate::library_scan_folder_full_path_key(&folder_path),
        ids: vec![
            ExternalIdHint::normalized(ExternalIdProvider::Tvdb, "900001")
                .expect("normalized tvdb id"),
        ],
    });

    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(RecordingExactIdMetadataGateway::default().with_rich_external_ids()),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![
            build_root_folder_entry(&default_root, true),
            build_root_folder_entry(&second_root, false),
        ],
    )
    .await
    .expect("store series roots");

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted series scan");
    wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
        matches!(
            session.status,
            LibraryScanStatus::Completed | LibraryScanStatus::Warning
        )
    })
    .await;

    let titles = app
        .list_titles_unpaged(&user, Some(MediaFacet::Series), None, None)
        .await
        .expect("list series titles");
    assert_eq!(titles.len(), 1);
    let second_root_id = library_root_id_for_path(&app, &MediaFacet::Series, &second_root).await;
    assert_ne!(
        second_root_id,
        library_root_id_for_path(&app, &MediaFacet::Series, &default_root).await
    );
    assert_eq!(
        titles[0].root_folder_id, second_root_id,
        "a show discovered under the second root belongs to that root"
    );
}

/// An existing title whose recorded root disagrees with where the scan finds
/// its files is healed to the containing root — the "remove title, keep files,
/// rescan" repro in #224.
#[tokio::test]
async fn movie_full_scan_heals_an_existing_title_onto_the_root_holding_its_files() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let default_root = tempdir.path().join("movies-default");
    let second_root = tempdir.path().join("movies-second");
    std::fs::create_dir_all(&default_root).expect("create default root");
    let movie_folder = second_root.join("Lantern Drift (2021)");
    std::fs::create_dir_all(&movie_folder).expect("create movie folder");
    let movie_file = movie_folder.join("Lantern.Drift.2021.mkv");
    std::fs::write(&movie_file, b"movie").expect("write movie file");
    let movie_path = movie_file.to_string_lossy().to_string();

    let mut scan_hints = LibraryScanHintSet::new();
    scan_hints.push(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportRadarr,
        facet: LibraryScanHintFacet::Movie,
        path_key: crate::library_scan_file_leaf_key(&movie_path).expect("file leaf path key"),
        full_path_key: crate::library_scan_file_full_path_key(&movie_path),
        ids: vec![
            ExternalIdHint::normalized(ExternalIdProvider::Tmdb, "7777")
                .expect("normalized tmdb id"),
        ],
    });

    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(vec![build_test_library_file(&movie_path)])
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(RecordingExactIdMetadataGateway::with_tmdb_primary_movie_matches()),
    );

    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&default_root, true),
            build_root_folder_entry(&second_root, false),
        ],
    )
    .await
    .expect("store movie roots");

    let default_root_id = library_root_id_for_path(&app, &MediaFacet::Movie, &default_root).await;
    let existing = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Lantern Drift".to_string(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![ExternalId::new("tmdb".to_string(), "7777".to_string())],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create existing title");
    assert_eq!(existing.title.root_folder_id, default_root_id);

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            Some(scan_hints),
        )
        .await
        .expect("trigger hinted movie scan");
    wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
        matches!(
            session.status,
            LibraryScanStatus::Completed | LibraryScanStatus::Warning
        )
    })
    .await;

    let healed = app
        .services
        .catalog
        .titles
        .get_by_id(&existing.title.id)
        .await
        .expect("load healed title")
        .expect("title exists");
    assert_eq!(
        healed.root_folder_id,
        library_root_id_for_path(&app, &MediaFacet::Movie, &second_root).await,
        "the scan heals the recorded root to the one holding the files"
    );
}

/// The background refresh finds an already indexed title through its folder
/// and probes it directly, so the heal has to run on that path too; otherwise
/// a stale root id survives every scheduled refresh.
#[tokio::test]
async fn series_background_refresh_heals_an_indexed_title_onto_the_root_holding_its_folder() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let default_root = tempdir.path().join("series-default");
    let second_root = tempdir.path().join("series-second");
    std::fs::create_dir_all(&default_root).expect("create default root");
    let show_folder = second_root.join("Quarry Lanterns (2018)");
    std::fs::create_dir_all(&show_folder).expect("create show folder");

    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(RecordingExactIdMetadataGateway::default()),
    );
    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![
            build_root_folder_entry(&default_root, true),
            build_root_folder_entry(&second_root, false),
        ],
    )
    .await
    .expect("store series roots");

    let default_root_id = library_root_id_for_path(&app, &MediaFacet::Series, &default_root).await;
    let existing = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Quarry Lanterns".to_string(),
                facet: MediaFacet::Series,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create existing title");
    assert_eq!(existing.title.root_folder_id, default_root_id);
    app.services
        .catalog
        .titles
        .set_folder_path(&existing.title.id, &show_folder.to_string_lossy())
        .await
        .expect("record the title folder under the second root");

    app.background_library_refresh_with_tracking(
        &user,
        MediaFacet::Series,
        "series-indexed-root-heal",
    )
    .await
    .expect("series background refresh");

    let healed = app
        .services
        .catalog
        .titles
        .get_by_id(&existing.title.id)
        .await
        .expect("load healed title")
        .expect("title exists");
    assert_eq!(
        healed.root_folder_id,
        library_root_id_for_path(&app, &MediaFacet::Series, &second_root).await,
        "the refresh heals the recorded root to the one holding the folder"
    );
}

/// A folder under no configured root is not evidence for any root, so the
/// title keeps the id it has.
#[tokio::test]
async fn title_root_folder_id_is_untouched_when_the_folder_is_under_no_root() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let default_root = tempdir.path().join("movies-default");
    let outside = tempdir
        .path()
        .join("elsewhere")
        .join("Cobalt Meridian (2019)");
    std::fs::create_dir_all(&default_root).expect("create default root");
    std::fs::create_dir_all(&outside).expect("create outside folder");

    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(RecordingExactIdMetadataGateway::default()),
    );
    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&default_root, true)],
    )
    .await
    .expect("store movie root");

    let created = app
        .create_title_without_hydration(
            &user,
            NewTitle {
                name: "Cobalt Meridian".to_string(),
                facet: MediaFacet::Movie,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    let original_root_folder_id = created.title.root_folder_id.clone();
    let mut title = created.title;
    title.folder_path = Some(outside.to_string_lossy().to_string());

    let healed = app
        .heal_title_root_folder_id_for_owned_folder(
            &crate::location::ownership_guard::LIBRARY_SCAN_ENTRY,
            &mut title,
        )
        .await
        .expect("heal attempt");
    assert!(!healed, "a folder under no root is no evidence of a root");
    assert_eq!(title.root_folder_id, original_root_folder_id);
}

// ── Title-scan pending imports left behind by a deleted or moved title ────

fn title_scan_unmatched_row(
    title_id: &str,
    scan_root: &std::path::Path,
    file_name: &str,
) -> LibraryScanUnmatchedItem {
    let item_path = scan_root.join(file_name);
    let mut item = build_test_unmatched_item(
        &format!("unmatched-{title_id}-{file_name}"),
        MediaFacet::Series,
        &scan_root.to_string_lossy(),
        &item_path.to_string_lossy(),
        file_name,
        file_name,
        None,
    );
    item.title_id = Some(title_id.to_string());
    item.reason_code = crate::LibraryScanReason::EpisodeIdentityMissing.into();
    item
}

async fn create_series_title_owning(
    app: &AppUseCase,
    user: &User,
    name: &str,
    folder: &std::path::Path,
) -> Title {
    let created = app
        .create_title_without_hydration(
            user,
            NewTitle {
                name: name.to_string(),
                facet: MediaFacet::Series,
                monitored: false,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    app.services
        .catalog
        .titles
        .set_folder_path(&created.title.id, &folder.to_string_lossy())
        .await
        .expect("record title folder");
    app.services
        .catalog
        .titles
        .get_by_id(&created.title.id)
        .await
        .expect("load title")
        .expect("title exists")
}

#[tokio::test]
async fn deleting_a_title_removes_its_pending_imports() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root = tempdir.path().join("series");
    let folder = root.join("Copper Tidewalk");
    std::fs::create_dir_all(&folder).expect("create show folder");

    let unmatched = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched.clone(),
        Arc::new(RecordingExactIdMetadataGateway::default()),
    );
    let title = create_series_title_owning(&app, &user, "Copper Tidewalk", &folder).await;
    let bystander = title_scan_unmatched_row("another-title", &folder, "Bystander.avi");
    unmatched
        .upsert_library_scan_unmatched_item(&title_scan_unmatched_row(
            &title.id,
            &folder,
            "Copper Tidewalk Season 1 Episode 15.avi",
        ))
        .await
        .expect("seed title row");
    unmatched
        .upsert_library_scan_unmatched_item(&bystander)
        .await
        .expect("seed bystander row");

    // Deletion re-reads the actor's stored grants, so the fixture
    // administrator's permissions have to be persisted like a real account's.
    set_test_app_permissions(&app, &user.id, user.authorization.app)
        .await
        .expect("persist fixture administrator permissions");
    app.delete_title(&user, &title.id, false, None)
        .await
        .expect("delete title");

    assert_eq!(
        unmatched.items().await,
        vec![bystander],
        "only the deleted title's pending imports go"
    );
}

/// The user report: a show folder renamed, the title deleted and rescanned,
/// and the files the old title scan could not place still listed under the
/// old folder name. A full scan now drops them.
#[tokio::test]
async fn full_scan_drops_pending_imports_of_a_deleted_or_moved_title() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root = tempdir.path().join("series");
    let old_folder = root.join("Copper Tidewalk");
    let new_folder = root.join("Copper - Tidewalk");
    std::fs::create_dir_all(&new_folder).expect("create renamed show folder");

    let unmatched = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched.clone(),
        Arc::new(RecordingExactIdMetadataGateway::default()),
    );
    update_default_library_roots(
        &app,
        &user,
        MediaFacet::Series,
        vec![build_root_folder_entry(&root, true)],
    )
    .await
    .expect("store series root");
    let moved = create_series_title_owning(&app, &user, "Copper - Tidewalk", &new_folder).await;

    for row in [
        title_scan_unmatched_row("deleted-title", &old_folder, "Copper Tidewalk S03E26.avi"),
        title_scan_unmatched_row(&moved.id, &old_folder, "Copper Tidewalk S04E01.avi"),
    ] {
        unmatched
            .upsert_library_scan_unmatched_item(&row)
            .await
            .expect("seed stale row");
    }

    let session = app
        .trigger_library_scan_by_id_with_hints(
            &user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            None,
        )
        .await
        .expect("trigger series scan");
    wait_for_projected_library_scan_session_matching(&app, &session.session_id, |session| {
        matches!(
            session.status,
            LibraryScanStatus::Completed | LibraryScanStatus::Warning
        )
    })
    .await;

    let remaining = unmatched.items().await;
    assert!(
        remaining
            .iter()
            .all(|item| !item.scan_root.ends_with("Copper Tidewalk")),
        "rows under the old folder name must be gone: {remaining:?}"
    );
}

/// The cleanup only reads the title's recorded folder: a row under the folder
/// the title still owns, a row for another library, and a library-level row
/// are all left for their own reconcile.
#[tokio::test]
async fn title_scan_unmatched_reconcile_keeps_rows_a_title_still_owns() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root = tempdir.path().join("series");
    let folder = root.join("Copper Tidewalk");
    std::fs::create_dir_all(&folder).expect("create show folder");

    let unmatched = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched.clone(),
        Arc::new(RecordingExactIdMetadataGateway::default()),
    );
    let title = create_series_title_owning(&app, &user, "Copper Tidewalk", &folder).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);

    let owned = title_scan_unmatched_row(&title.id, &folder, "Copper Tidewalk Extras.avi");
    let mut other_library = title_scan_unmatched_row("deleted-title", &folder, "Elsewhere.avi");
    other_library.library_id = "another-library".to_string();
    let mut conflict = title_scan_unmatched_row("deleted-title", &root, "Loose Folder");
    conflict.scan_root = root.to_string_lossy().to_string();
    let stale = title_scan_unmatched_row("deleted-title", &folder, "Gone.avi");
    for row in [&owned, &other_library, &conflict, &stale] {
        unmatched
            .upsert_library_scan_unmatched_item(row)
            .await
            .expect("seed row");
    }

    crate::library_scan_unmatched::reconcile_title_scan_unmatched_items(
        &app,
        &MediaFacet::Series,
        &library_id,
        &root.to_string_lossy(),
    )
    .await
    .expect("reconcile");

    let mut remaining = unmatched
        .items()
        .await
        .into_iter()
        .map(|item| item.id)
        .collect::<Vec<_>>();
    remaining.sort();
    let mut expected = vec![owned.id, other_library.id, conflict.id];
    expected.sort();
    assert_eq!(remaining, expected);
}

/// An idle scheduled scan re-probes every title and records a delta for each
/// unchanged one. Those deltas used to be one domain event each (~12k rows per
/// library per cycle on the load-test library); they must now collapse into a
/// handful of coalesced records without moving the projected session.
#[tokio::test]
async fn unchanged_title_deltas_coalesce_into_few_events_without_moving_projection() {
    const TITLES: usize = 2_000;

    let (app, _user) = bootstrap();
    let session_id = "coalesced-delta-session";
    let tracker = app.runtime.library.library_scan_tracker.clone();
    let session = tracker
        .start_session_with_id_for_library(
            session_id.to_string(),
            MediaFacet::Movie,
            Some("library-1".to_string()),
            LibraryScanMode::Full,
        )
        .await
        .expect("start scan session");

    let coordinator = crate::library_scan_coordinator::LibraryScanCoordinator::with_facet(
        app.clone(),
        session_id,
        MediaFacet::Movie,
    );
    coordinator.publish_started(&session).await;
    coordinator.register_discovery_batch(TITLES, false).await;
    coordinator.mark_discovery_complete(false).await;
    coordinator.publish_progress().await;

    let deltas_after_discovery = recorded_library_scan_delta_events(&app).await;

    for index in 0..TITLES {
        coordinator.mark_title_match_completed(1).await;

        // The live tracker - and therefore GraphQL progress - still sees every
        // delta the moment it is recorded, coalescing or not.
        let live = tracker
            .get_session(session_id)
            .await
            .expect("live session during scan");
        assert_eq!(live.title_match_progress.completed, index + 1);
    }

    coordinator.mark_metadata_total_known().await;
    coordinator.mark_file_total_known().await;
    let summary = LibraryScanSummary {
        scanned: TITLES,
        matched: 0,
        imported: 0,
        skipped: TITLES,
        unmatched: 0,
        relinked: 0,
        arr_files_direct: 0,
        arr_files_from_history: 0,
        arr_files_conflicted: 0,
        other_changes: 0,
    };
    coordinator.set_summary(summary.clone()).await;
    coordinator.publish_progress().await;

    // The per-event baseline: the live session folded every single delta.
    let baseline = tracker
        .get_session(session_id)
        .await
        .expect("live session before completion");
    coordinator.maybe_complete().await;

    let delta_events = recorded_library_scan_delta_events(&app).await;
    let per_title_delta_events = delta_events - deltas_after_discovery;
    assert!(
        per_title_delta_events < TITLES / 100,
        "expected the {TITLES} unchanged-title deltas to coalesce, got {per_title_delta_events} delta events"
    );
    assert!(
        delta_events < 32,
        "expected a handful of coalesced delta events, got {delta_events}"
    );

    let projected =
        crate::library_scan_coordinator::load_projected_library_scan_session(&app, session_id)
            .await
            .expect("projected session")
            .expect("session snapshot");
    assert_eq!(projected.status, LibraryScanStatus::Completed);
    assert_eq!(projected.found_titles, baseline.found_titles);
    assert_eq!(
        projected.title_match_progress,
        baseline.title_match_progress
    );
    assert_eq!(projected.metadata_progress, baseline.metadata_progress);
    assert_eq!(projected.file_progress, baseline.file_progress);
    assert_eq!(projected.summary, Some(summary));
}

/// An unattended refresh that finds the library as it was leaves no trace in
/// the event log: its events are held until it is known to have done
/// something. Released, they tell the same story as events never held; live
/// progress moves either way; and progress itself is never an event.
#[tokio::test]
async fn held_scan_events_are_dropped_or_released_in_order() {
    let (app, _user) = bootstrap();
    let tracker = app.runtime.library.library_scan_tracker.clone();
    let events = || async {
        app.services
            .events
            .domain_events
            .list(&DomainEventFilter {
                limit: 0,
                ..DomainEventFilter::default()
            })
            .await
            .expect("list events")
    };
    let scan = |session_id: &'static str| {
        let app = app.clone();
        let tracker = tracker.clone();
        async move {
            let session = tracker
                .start_session_with_id_for_library(
                    session_id.to_string(),
                    MediaFacet::Movie,
                    Some(format!("library-{session_id}")),
                    LibraryScanMode::Additive,
                )
                .await
                .expect("start scan session");
            let coordinator = crate::library_scan_coordinator::LibraryScanCoordinator::with_facet(
                app,
                session_id,
                MediaFacet::Movie,
            );
            coordinator.publish_started(&session).await;
            coordinator.register_discovery_batch(3, false).await;
            coordinator.mark_discovery_complete(false).await;
            coordinator.publish_progress().await;
            coordinator.mark_title_match_completed(3).await;
            let live = tracker
                .get_session(session_id)
                .await
                .expect("live session during scan");
            assert_eq!(live.title_match_progress.completed, 3);
            coordinator.set_summary(LibraryScanSummary::default()).await;
            coordinator.publish_progress().await;
            coordinator.maybe_complete().await;
        }
    };
    let before = events().await.len();

    let held = tracker.hold_events("dropped");
    scan("dropped").await;
    assert_eq!(events().await.len(), before, "held events are not stored");
    drop(held);
    assert!(!tracker.holds_events("dropped"));
    assert_eq!(events().await.len(), before, "dropped events never are");

    let held = tracker.hold_events("released");
    scan("released").await;
    let released = held.release();
    assert!(matches!(
        released.first().map(|event| &event.payload),
        Some(DomainEventPayload::LibraryScanStarted(_))
    ));
    assert!(matches!(
        released.last().map(|event| &event.payload),
        Some(DomainEventPayload::LibraryScanCompleted(_))
    ));
    app.append_domain_events(released)
        .await
        .expect("append released events");

    scan("stored").await;
    for session_id in ["released", "stored"] {
        let projected =
            crate::library_scan_coordinator::load_projected_library_scan_session(&app, session_id)
                .await
                .expect("projected session")
                .expect("session snapshot");
        assert_eq!(projected.status, LibraryScanStatus::Completed);
        assert_eq!(projected.title_match_progress.completed, 3);
        assert!(projected.summary.is_some());
    }
    assert!(
        events()
            .await
            .iter()
            .all(|event| !matches!(event.payload, DomainEventPayload::LibraryScanProgressed(_))),
        "progress is live state, not an event"
    );
}

async fn recorded_library_scan_delta_events(app: &AppUseCase) -> usize {
    app.services
        .events
        .domain_events
        .list(&DomainEventFilter {
            event_types: Some(vec![DomainEventType::LibraryScanDeltaRecorded]),
            limit: 0,
            ..DomainEventFilter::default()
        })
        .await
        .expect("list delta events")
        .len()
}

/// How the fixture's tracked row describes the file on disk.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RelinkRow {
    /// Analysed, with the file's current signature, so a rescan takes the
    /// stored-record path and skips analysis.
    Current,
    /// Analysed, but with a signature the file no longer has, so a rescan
    /// re-parses and re-analyses it.
    StaleSignature,
    /// No row at all: the file is not tracked yet.
    Absent,
}

/// The catalog an [`EpisodeRelinkFixture`] title carries.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RelinkCatalog {
    /// A series with three season-one episodes.
    SeriesOneSeason,
    /// An anime with two seasons of three episodes each, absolute numbers 1-6
    /// running across both, and no numbering bridge.
    AnimeTwoSeasonsWithoutBridge,
}

/// A title with one file on disk; three season-one episodes unless the
/// catalog says otherwise. When the fixture seeds a row for the file, that
/// row is linked to the first episode only.
struct EpisodeRelinkFixture {
    app: AppUseCase,
    user: User,
    shows: Arc<MockShowRepo>,
    media_files: Arc<MockMediaFileRepo>,
    unmatched_items: Arc<TrackingLibraryScanUnmatchedItemRepo>,
    title_id: String,
    file_id: Option<String>,
    episode_path: PathBuf,
    library_root: PathBuf,
    episode_ids: Vec<String>,
    _tempdir: tempfile::TempDir,
}

async fn episode_relink_fixture(
    file_name: &str,
    original_file_path: Option<&str>,
) -> EpisodeRelinkFixture {
    episode_relink_fixture_with(file_name, original_file_path, RelinkRow::Current).await
}

async fn episode_relink_fixture_with(
    file_name: &str,
    original_file_path: Option<&str>,
    row: RelinkRow,
) -> EpisodeRelinkFixture {
    episode_relink_fixture_in(
        RelinkCatalog::SeriesOneSeason,
        "Season 01",
        file_name,
        original_file_path,
        row,
    )
    .await
}

async fn episode_relink_fixture_in(
    catalog: RelinkCatalog,
    season_folder: &str,
    file_name: &str,
    original_file_path: Option<&str>,
    row: RelinkRow,
) -> EpisodeRelinkFixture {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Relink Harbor (2026)");
    let season_dir = title_dir.join(season_folder);
    std::fs::create_dir_all(&season_dir).expect("create season folder");
    let episode_path = season_dir.join(file_name);
    std::fs::write(&episode_path, vec![0_u8; 256]).expect("write episode file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            if catalog == RelinkCatalog::AnimeTwoSeasonsWithoutBridge {
                "anime.path"
            } else {
                "series.path"
            },
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    library_scanner
        .set_library_files(build_test_library_files(&[episode_path.as_path()]))
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, _, shows, media_files) =
        bootstrap_with_scan_unmatched_and_metadata_tracking_and_repos(
            settings,
            library_scanner,
            unmatched_items.clone(),
            Arc::new(EmptySearchMetadataGateway),
        );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Relink Harbor".into(),
                facet: if catalog == RelinkCatalog::AnimeTwoSeasonsWithoutBridge {
                    MediaFacet::Anime
                } else {
                    MediaFacet::Series
                },
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season_count = if catalog == RelinkCatalog::AnimeTwoSeasonsWithoutBridge {
        2
    } else {
        1
    };
    let mut episode_ids = Vec::new();
    for season_number in 1..=season_count {
        let season = app
            .services
            .catalog
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type: CollectionType::Season,
                collection_index: season_number.to_string(),
                label: Some(format!("Season {season_number}")),
                ordered_path: None,
                narrative_order: Some(season_number.to_string()),
                first_episode_number: Some("1".to_string()),
                last_episode_number: Some("3".to_string()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create season");
        for number in 1..=3 {
            let absolute_number = (season_number - 1) * 3 + number;
            let episode = app
                .services
                .catalog
                .shows
                .create_episode(Episode {
                    layout: None,
                    id: Id::new().0,
                    title_id: title.id.clone(),
                    collection_id: Some(season.id.clone()),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(number.to_string()),
                    season_number: Some(season_number.to_string()),
                    episode_label: Some(format!("S0{season_number}E0{number}")),
                    title: Some(format!("Tide {absolute_number}")),
                    air_date: None,
                    duration_seconds: Some(420),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: (catalog == RelinkCatalog::AnimeTwoSeasonsWithoutBridge)
                        .then(|| absolute_number.to_string()),
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                })
                .await
                .expect("create episode");
            episode_ids.push(episode.id);
        }
    }

    // Seed the row the way an earlier scan left it: analysed, signed, and
    // linked to the first episode.
    let file_id = if row == RelinkRow::Absent {
        None
    } else {
        let signature = crate::file_source_signature::file_source_signature_from_metadata(
            &std::fs::metadata(&episode_path).expect("stat episode file"),
        )
        .expect("episode file signature");
        let signature_value = if row == RelinkRow::StaleSignature {
            "0:0".to_string()
        } else {
            signature.value
        };
        let file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: episode_path.to_string_lossy().to_string(),
                size_bytes: 256,
                role: MediaFileRole::Primary,
                source_signature_scheme: Some(signature.scheme),
                source_signature_value: Some(signature_value),
                original_file_path: original_file_path.map(str::to_string),
                ..Default::default()
            })
            .await
            .expect("seed episode file");
        media_files
            .update_media_file_analysis(&file_id, test_valid_media_analysis())
            .await
            .expect("seed analysis");
        media_files
            .link_file_to_episode(&file_id, &episode_ids[0])
            .await
            .expect("seed episode link");
        Some(file_id)
    };

    EpisodeRelinkFixture {
        app,
        user,
        shows,
        media_files,
        unmatched_items,
        title_id: title.id,
        file_id,
        episode_path,
        library_root: tempdir.path().to_path_buf(),
        episode_ids,
        _tempdir: tempdir,
    }
}

impl EpisodeRelinkFixture {
    fn file_id(&self) -> &str {
        self.file_id.as_deref().expect("tracked file")
    }

    fn episodes(&self, numbers: &[usize]) -> Vec<String> {
        let mut ids = numbers
            .iter()
            .map(|number| self.episode_ids[number - 1].clone())
            .collect::<Vec<_>>();
        ids.sort();
        ids
    }

    async fn linked_episode_ids(&self) -> Vec<String> {
        self.media_files.linked_episode_ids(self.file_id()).await
    }

    async fn tracked_row(&self) -> TitleMediaFile {
        self.app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title_id)
            .await
            .expect("list media files")
            .into_iter()
            .find(|file| file.file_path == self.episode_path.to_string_lossy())
            .expect("tracked file")
    }

    /// The stored row still describes the file on disk exactly, so the scan's
    /// filename parse short-circuits to the stored link and only the fresh
    /// re-parse can see what the filename names.
    async fn assert_rescan_takes_the_stored_record_path(&self) {
        let row = self.tracked_row().await;
        let signature = crate::file_source_signature::file_source_signature_from_metadata(
            &std::fs::metadata(&self.episode_path).expect("stat episode file"),
        )
        .expect("episode file signature");
        assert_eq!(row.scan_status, crate::MediaFileScanStatus::Scanned);
        assert_eq!(row.size_bytes, 256);
        assert_eq!(row.source_signature_scheme, Some(signature.scheme));
        assert_eq!(row.source_signature_value, Some(signature.value));
        assert!(row.episode_id.is_some());
    }

    async fn rescan(&self) -> LibraryScanSummary {
        self.app
            .scan_title_library(&self.user, &self.title_id)
            .await
            .expect("scan title")
    }

    async fn analyzed_event_episode_ids(&self) -> Vec<Vec<String>> {
        self.app
            .services
            .events
            .domain_events
            .list(&DomainEventFilter {
                event_types: Some(vec![DomainEventType::MediaFileAnalyzed]),
                limit: 0,
                ..DomainEventFilter::default()
            })
            .await
            .expect("list analyzed events")
            .into_iter()
            .filter_map(|event| match event.payload {
                scryer_domain::DomainEventPayload::MediaFileAnalyzed(data) => {
                    let mut ids = data.episode_ids;
                    ids.sort();
                    Some(ids)
                }
                _ => None,
            })
            .collect()
    }
}

#[tokio::test]
async fn title_rescan_keeps_the_stored_link_of_a_known_file_whose_filename_contradicts_it() {
    let fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.mkv", None).await;
    fixture.assert_rescan_takes_the_stored_record_path().await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(summary.matched, 1);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));

    // Repeated rescans do not drift towards the filename either.
    let summary = fixture.rescan().await;
    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn a_file_bound_by_hand_without_an_original_path_keeps_its_episodes_through_a_rescan() {
    // Bindings made by hand before binds recorded an original path look
    // exactly like links a scan placed: no original path, no movie link.
    let fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.mkv", None).await;
    // The person chose the third episode although the filename names the
    // second.
    let bind = fixture
        .media_files
        .replace_file_episode_links(
            fixture.file_id(),
            &fixture.episodes(&[1]),
            &fixture.episodes(&[3]),
        )
        .await
        .expect("bind by hand");
    assert_matches!(bind, crate::EpisodeLinkReplacement::Replaced);
    let row = fixture.tracked_row().await;
    assert!(row.original_file_path.is_none());
    assert!(row.series_movie_link_ids.is_empty());
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[3]));
    fixture.assert_rescan_takes_the_stored_record_path().await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[3]));
}

#[tokio::test]
async fn reassigning_a_file_to_no_episodes_is_refused_with_a_reason() {
    let fixture = episode_relink_fixture("Relink Harbor - S01E01 - Tide 1.mkv", None).await;
    for episode_ids in [Vec::new(), vec!["   ".to_string()]] {
        let error = fixture
            .app
            .reassign_episode_file(&fixture.user, fixture.file_id(), &episode_ids, false)
            .await
            .expect_err("no episodes is refused");
        assert_eq!(
            error.validation_reason(),
            Some(
                crate::episode_file_reassign_refusal::EpisodeFileReassignRefusal::NoEpisodes.code()
            )
        );
    }
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn title_rescan_leaves_a_correctly_linked_file_untouched() {
    let fixture = episode_relink_fixture("Relink Harbor - S01E01 - Tide 1.mkv", None).await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(summary.matched, 1);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn title_rescan_leaves_an_imported_file_on_the_episode_it_was_imported_to() {
    let fixture = episode_relink_fixture(
        "Relink Harbor - S01E02 - Tide 2.mkv",
        Some("/downloads/complete/Relink.Harbor.S01E02.mkv"),
    )
    .await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn title_rescan_keeps_the_stored_link_when_the_filename_names_no_known_episode() {
    for file_name in [
        "Relink Harbor - S01E07 - Tide 7.mkv",
        "Relink Harbor - Harbor Lights Bonus Reel.mkv",
        "Relink Harbor - Season 01 Complete.mkv",
    ] {
        let fixture = episode_relink_fixture(file_name, None).await;

        let summary = fixture.rescan().await;

        assert_eq!(summary.relinked, 0, "{file_name}");
        assert_eq!(
            fixture.linked_episode_ids().await,
            fixture.episodes(&[1]),
            "{file_name}"
        );
    }
}

#[tokio::test]
async fn title_rescan_keeps_stored_links_when_the_catalog_context_fails_to_load() {
    let fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.mkv", None).await;
    *fixture.shows.fail_anime_bridge.lock().await = true;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn title_rescan_keeps_stored_links_when_the_title_collections_fail_to_load() {
    // Without collections the lookup still resolves `S01E02` by the
    // episode's own season, so only the gate keeps the link in place.
    let fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.mkv", None).await;
    *fixture.shows.fail_title_collections.lock().await = true;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn title_rescan_fails_the_title_when_its_stored_files_cannot_be_read() {
    // Without the stored rows every file would look new, and the scan would
    // re-insert them over what it knew about them.
    let fixture = episode_relink_fixture_with(
        "Relink Harbor - S01E02 - Tide 2.mkv",
        Some("/downloads/Relink Harbor - S01E02 - Tide 2.mkv"),
        RelinkRow::StaleSignature,
    )
    .await;
    let rows_before = fixture.media_files.store.lock().await.clone();
    fixture
        .media_files
        .fail_list_media_files_for_title("media file table is locked")
        .await;

    let result = fixture
        .app
        .scan_title_library(&fixture.user, &fixture.title_id)
        .await;

    assert!(result.is_err(), "the title scan fails instead of guessing");
    let rows_after = fixture.media_files.store.lock().await.clone();
    assert_eq!(rows_after.len(), rows_before.len(), "nothing was inserted");
    assert_eq!(
        rows_after
            .iter()
            .map(|row| (row.id.clone(), row.original_file_path.clone()))
            .collect::<Vec<_>>(),
        rows_before
            .iter()
            .map(|row| (row.id.clone(), row.original_file_path.clone()))
            .collect::<Vec<_>>(),
        "the import marker is untouched"
    );
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn anime_title_rescan_without_a_bridge_keeps_links_a_later_season_filename_contradicts() {
    // Without a bridge, `S02E02` may be community numbering for an episode
    // the catalog files under season one, so it never moves a stored link.
    let fixture = episode_relink_fixture_in(
        RelinkCatalog::AnimeTwoSeasonsWithoutBridge,
        "Season 02",
        "Relink Harbor - S02E02 - Tide 5.mkv",
        None,
        RelinkRow::Current,
    )
    .await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn anime_title_rescan_without_a_bridge_keeps_links_an_absolute_named_file_contradicts() {
    let fixture = episode_relink_fixture_in(
        RelinkCatalog::AnimeTwoSeasonsWithoutBridge,
        "Season 02",
        "Relink Harbor - 05.mkv",
        None,
        RelinkRow::Current,
    )
    .await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn title_rescan_keeps_the_stored_links_when_replacing_them_fails() {
    // The filename names another episode, so if relinking were attempted
    // and its failure fell through to the additive path, the filename's
    // episode would be linked.
    let fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.mkv", None).await;
    fixture
        .media_files
        .fail_replace_file_episode_links("episode link table is locked")
        .await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
    for episode_ids in fixture.analyzed_event_episode_ids().await {
        assert_eq!(episode_ids, fixture.episodes(&[1]));
    }
}

#[tokio::test]
async fn title_rescan_keeps_every_stored_link_of_a_multi_episode_file_its_filename_names_fewer_of()
{
    let fixture =
        episode_relink_fixture("Relink Harbor - S01E01E02 - Tide 1 and 2.mkv", None).await;
    for number in [2, 3] {
        fixture
            .media_files
            .link_additional_episode(fixture.file_id(), &fixture.episode_ids[number - 1])
            .await;
    }
    assert_eq!(
        fixture.linked_episode_ids().await,
        fixture.episodes(&[1, 2, 3])
    );

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(
        fixture.linked_episode_ids().await,
        fixture.episodes(&[1, 2, 3])
    );
}

#[tokio::test]
async fn title_rescan_leaves_disc_images_on_their_stored_links() {
    let fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.iso", None).await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn arr_snapshot_scan_skips_backfill_on_an_existing_episodic_disc_image() {
    use crate::arr_file_snapshot::{
        ARR_FILE_SNAPSHOT_READY_CHUNK, ArrSnapshotFile, ArrSnapshotFileOwner, ArrSnapshotLine,
        arr_snapshot_path_key,
    };

    let mut fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.iso", None).await;
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    fixture
        .app
        .services
        .workflow
        .external_import_monitor_snapshots = snapshots.clone();
    let titles = &fixture.app.services.catalog.titles;
    titles
        .replace_match_state(&fixture.title_id, vec![ExternalId::new("tvdb", "900001")])
        .await
        .expect("record series identity");
    titles
        .update_title_hydrated_metadata(
            &fixture.title_id,
            crate::TitleMetadataUpdate {
                metadata_language: Some(fixture.app.metadata_language().await),
                metadata_fetched_at: Some(Utc::now().to_rfc3339()),
                ..Default::default()
            },
        )
        .await
        .expect("mark metadata current");

    let disc = ArrSnapshotFile {
        run_id: "finalized-disc-run".into(),
        path: arr_snapshot_path_key(fixture.episode_path.to_str().expect("disc path"))
            .expect("normalized disc path"),
        size_bytes: Some(256),
        owner: ArrSnapshotFileOwner::Series {
            tvdb_id: "900001".into(),
            episodes: Vec::new(),
        },
        history_enriched: false,
        facts: crate::ArrFileEvidence {
            release_group: Some("HarborGroup".into()),
            ..Default::default()
        },
    };
    let facet = MediaFacet::Series;
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    let snapshot_id = crate::external_import_monitor_apply_session_id_for_library(&library_id);
    for (chunk_index, line) in [
        (0, ArrSnapshotLine::ArrFile(&disc)),
        (
            ARR_FILE_SNAPSHOT_READY_CHUNK,
            ArrSnapshotLine::ArrFilesReady(&disc.run_id),
        ),
    ] {
        snapshots
            .append_external_import_monitor_snapshot_chunk(&ExternalImportMonitorSnapshotChunk {
                session_id: snapshot_id.clone(),
                facet: facet.clone(),
                entry_kind: ExternalImportMonitorSnapshotEntryKind::Series,
                chunk_index,
                payload_ndjson: serde_json::to_string(&line).expect("snapshot line"),
                created_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("stage disc evidence");
    }
    let scan = fixture
        .app
        .trigger_library_scan_by_id(&fixture.user, &library_id)
        .await
        .expect("accept scan");
    let completed = wait_for_projected_library_scan_session_matching(
        &fixture.app,
        &scan.session_id,
        |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        },
    )
    .await;
    let summary = completed.summary.expect("scan summary");
    assert_eq!(summary.arr_files_direct, 0);
    assert_eq!(summary.arr_files_conflicted, 0);
    assert!(snapshots.chunks.lock().await.is_empty());
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
    let row = fixture
        .media_files
        .get_media_file_by_id(fixture.file_id())
        .await
        .expect("read disc")
        .expect("disc");
    assert!(row.arr_file_evidence.is_none());
}

#[tokio::test]
async fn title_rescan_leaves_series_movie_files_on_their_stored_links() {
    let fixture = episode_relink_fixture("Relink Harbor - S01E02 - Tide 2.mkv", None).await;
    fixture
        .media_files
        .link_file_to_series_movie(fixture.file_id(), "series-movie-link-relink")
        .await
        .expect("link series movie");

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.linked_episode_ids().await, fixture.episodes(&[1]));
}

#[tokio::test]
async fn a_pending_import_bound_by_hand_keeps_its_episodes_through_a_rescan() {
    let fixture = episode_relink_fixture_with(
        "Relink Harbor - S01E02 - Tide 2.mkv",
        None,
        RelinkRow::Absent,
    )
    .await;
    let item_path = fixture.episode_path.to_string_lossy().to_string();
    let mut pending = build_test_unmatched_item(
        "relink-pending-bind",
        MediaFacet::Series,
        fixture.library_root.to_string_lossy().as_ref(),
        &item_path,
        "Relink Harbor - S01E02 - Tide 2.mkv",
        "Relink Harbor",
        Some(2026),
    );
    pending.title_id = Some(fixture.title_id.clone());
    fixture
        .unmatched_items
        .upsert_library_scan_unmatched_item(&pending)
        .await
        .expect("seed pending import");

    // The person picks the first episode although the filename names the
    // second.
    fixture
        .app
        .bind_title_bound_pending_import(
            &fixture.user,
            &pending.id,
            None,
            &[fixture.episode_ids[0].clone()],
        )
        .await
        .expect("bind pending import");
    let row = fixture.tracked_row().await;
    assert_eq!(row.original_file_path.as_deref(), Some(item_path.as_str()));
    let bound = fixture.media_files.linked_episode_ids(&row.id).await;
    assert_eq!(bound, fixture.episodes(&[1]));
    // The fixture has no media analyser, so record the analysis a real bind
    // would have persisted. The rescan then reads the row as current and only
    // the fresh filename parse disagrees with the chosen episode.
    fixture
        .media_files
        .update_media_file_analysis(&row.id, test_valid_media_analysis())
        .await
        .expect("record bind analysis");
    fixture.assert_rescan_takes_the_stored_record_path().await;

    let summary = fixture.rescan().await;

    assert_eq!(summary.relinked, 0);
    assert_eq!(fixture.media_files.linked_episode_ids(&row.id).await, bound);
}

/// A title search result known only by the given ids: no TVDB id, as a
/// series SMG knows only from TMDB has none.
fn pending_import_search_result_with_ids(
    name: &str,
    type_hint: &str,
    external_ids: Vec<ExternalId>,
) -> RichMetadataSearchItem {
    RichMetadataSearchItem {
        is_adult: false,
        tvdb_id: String::new(),
        external_ids,
        type_hint: Some(type_hint.to_string()),
        ..pending_import_search_result("", name)
    }
}

/// An app whose title search answers `results`, with one title of `facet`
/// already in the default library carrying `existing_ids`, and one pending
/// import of that facet. Returns the app, the user and the existing title id.
async fn pending_import_identity_fixture(
    facet: MediaFacet,
    results: Vec<RichMetadataSearchItem>,
    existing_ids: Vec<ExternalId>,
) -> (AppUseCase, User, String) {
    let settings = Arc::new(StoredSettingsRepo::default());
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
        settings,
        library_scanner,
        unmatched_items.clone(),
        Arc::new(PendingImportSearchMetadataGateway {
            results,
            ..Default::default()
        }),
    );

    let mut request =
        pending_import_title_request(facet.clone(), "Fixture Owned Title", None, None);
    request.root_folder_id = None;
    request.min_availability = None;
    let existing = app
        .create_title_without_hydration(&user, request)
        .await
        .expect("seed existing title")
        .title;
    {
        let mut store = titles.store.lock().await;
        let stored = store
            .iter_mut()
            .find(|title| title.id == existing.id)
            .expect("seeded title is stored");
        stored.external_ids = existing_ids;
    }

    unmatched_items
        .upsert_library_scan_unmatched_item(&build_test_unmatched_item(
            "identity-pending-import-1",
            facet,
            "/fixture-root",
            "/fixture-root/Fixture.Owned.Title.2020.mkv",
            "Fixture Owned Title",
            "Fixture Owned Title",
            Some(2020),
        ))
        .await
        .expect("seed pending import");
    (app, user, existing.id)
}

async fn annotated_existing_ids(app: &AppUseCase, user: &User) -> Vec<Option<String>> {
    app.pending_import_title_search(user, "identity-pending-import-1", "Fixture", 8, "eng", None)
        .await
        .expect("search pending import titles")
        .into_iter()
        .map(|result| result.existing_title_id)
        .collect()
}

async fn resolve_without_attach(
    app: &AppUseCase,
    user: &User,
    facet: MediaFacet,
    external_ids: Vec<ExternalId>,
) -> AppResult<ResolvePendingImportResult> {
    let mut request = pending_import_title_request(facet, "Fixture Owned Title", None, Some(2020));
    request.external_ids = external_ids;
    app.resolve_pending_import(user, "identity-pending-import-1", request, false)
        .await
}

#[tokio::test]
async fn a_series_candidate_known_only_by_tmdb_is_shown_as_owned_and_resolves_that_way() {
    let owned = ExternalId::with_kind("tmdb", "series", "515001");
    let (app, user, existing_id) = pending_import_identity_fixture(
        MediaFacet::Series,
        vec![
            pending_import_search_result_with_ids(
                "Fixture Owned Series",
                "series",
                vec![owned.clone()],
            ),
            pending_import_search_result_with_ids(
                "Fixture New Series",
                "series",
                vec![ExternalId::with_kind("tmdb", "series", "616001")],
            ),
        ],
        vec![owned.clone()],
    )
    .await;

    assert_eq!(
        annotated_existing_ids(&app, &user).await,
        vec![Some(existing_id), None]
    );

    let error = resolve_without_attach(&app, &user, MediaFacet::Series, vec![owned])
        .await
        .expect_err("the resolver finds the same title");
    assert!(
        error
            .to_string()
            .contains("title already exists in this library")
    );
}

#[tokio::test]
async fn a_movie_kinded_tmdb_id_does_not_mark_a_series_candidate_as_owned() {
    // An anime title carries its mapped film's TMDB id with the movie kind;
    // the same number as a series names a different show.
    let (app, user, _) = pending_import_identity_fixture(
        MediaFacet::Anime,
        vec![pending_import_search_result_with_ids(
            "Fixture Other Show",
            "series",
            vec![ExternalId::with_kind("tmdb", "series", "515002")],
        )],
        vec![
            ExternalId::with_kind("tvdb", "series", "770002"),
            ExternalId::with_kind("tmdb", "movie", "515002"),
        ],
    )
    .await;

    assert_eq!(annotated_existing_ids(&app, &user).await, vec![None]);
}

#[tokio::test]
async fn a_movie_candidate_known_only_by_tmdb_is_shown_as_owned_and_resolves_that_way() {
    let owned = ExternalId::with_kind("tmdb", "movie", "424201");
    let (app, user, existing_id) = pending_import_identity_fixture(
        MediaFacet::Movie,
        vec![pending_import_search_result_with_ids(
            "Fixture Owned Movie",
            "movie",
            vec![owned.clone()],
        )],
        vec![owned.clone()],
    )
    .await;

    assert_eq!(
        annotated_existing_ids(&app, &user).await,
        vec![Some(existing_id)]
    );

    let error = resolve_without_attach(&app, &user, MediaFacet::Movie, vec![owned])
        .await
        .expect_err("the resolver finds the same title");
    assert!(
        error
            .to_string()
            .contains("title already exists in this library")
    );
}

/// What a movie library scan leaves after the tracked Primary leaves the
/// title folder, either deleted externally or sitting outside the folder:
/// the Additional files' roles, in seeding order.
async fn movie_library_scan_roles_after_primary_leaves(
    primary_outside_folder: bool,
    additional_count: usize,
) -> Vec<MediaFileRole> {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Lantern Vale (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let primary_path = if primary_outside_folder {
        let elsewhere = tempdir.path().join("Elsewhere");
        std::fs::create_dir(&elsewhere).expect("create sibling folder");
        let path = elsewhere.join("Lantern.Vale.2026.720p.WEB-DL.mkv");
        std::fs::write(&path, b"outside primary").expect("write outside primary");
        path
    } else {
        title_dir.join("Lantern.Vale.2026.720p.WEB-DL.mkv")
    };
    let additional_paths = Vec::from_fn(additional_count, |index| {
        let path = title_dir.join(format!("Lantern.Vale.2026.1080p.WEB-DL.cut{index}.mkv"));
        std::fs::write(&path, vec![index as u8; 256]).expect("write additional movie file");
        path
    });

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        build_test_library_files(
            &additional_paths
                .iter()
                .map(PathBuf::as_path)
                .collect::<Vec<_>>(),
        ),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Lantern Vale", title_dir.as_path()).await;
    let media_files = &app.services.library.media_files;
    media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: primary_path.to_string_lossy().to_string(),
            size_bytes: 128,
            role: MediaFileRole::Primary,
            quality_label: Some("720p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed primary file");
    for path in &additional_paths {
        media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 256,
                role: MediaFileRole::Additional,
                quality_label: Some("1080p".to_string()),
                ..Default::default()
            })
            .await
            .expect("seed additional file");
    }

    app.scan_library(&user, MediaFacet::Movie)
        .await
        .expect("scan movie library");

    let files = media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after library scan");
    assert!(
        !files
            .iter()
            .any(|file| file.file_path == primary_path.to_string_lossy()),
        "the departed primary's row is retired"
    );
    if primary_outside_folder {
        assert_eq!(
            std::fs::read(&primary_path).expect("detaching leaves the outside file on disk"),
            b"outside primary"
        );
    }
    for (index, path) in additional_paths.iter().enumerate() {
        assert_eq!(
            std::fs::read(path).expect("additional file stays on disk"),
            vec![index as u8; 256]
        );
    }
    additional_paths
        .iter()
        .map(|path| media_file_role_for_path(&files, path))
        .collect()
}

#[tokio::test]
async fn movie_library_scan_leaves_the_sole_additional_file_when_the_primary_vanishes() {
    assert_eq!(
        movie_library_scan_roles_after_primary_leaves(false, 1).await,
        vec![MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn movie_library_scan_leaves_the_sole_additional_file_when_the_primary_is_detached() {
    assert_eq!(
        movie_library_scan_roles_after_primary_leaves(true, 1).await,
        vec![MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn movie_library_scan_leaves_two_additional_files_when_the_primary_vanishes() {
    assert_eq!(
        movie_library_scan_roles_after_primary_leaves(false, 2).await,
        vec![MediaFileRole::Additional, MediaFileRole::Additional]
    );
}

/// The Additional files' roles after a series library scan retires the
/// episode's vanished Primary, plus the role of another episode's file.
async fn series_library_scan_roles_after_primary_vanishes(
    additional_count: usize,
) -> (Vec<MediaFileRole>, MediaFileRole) {
    let (roles, other_role, _) =
        series_library_scan_roles_after_primary_vanishes_for(additional_count, false).await;
    (roles, other_role)
}

/// As above; `series_movie_episode` links a series movie to the episode whose
/// Primary vanishes. Also reports whether that episode's search coverage
/// survived the scan.
async fn series_library_scan_roles_after_primary_vanishes_for(
    additional_count: usize,
    series_movie_episode: bool,
) -> (Vec<MediaFileRole>, MediaFileRole, bool) {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Lantern Vale (2026)");
    std::fs::create_dir(&title_dir).expect("create series folder");
    let primary_path = title_dir.join("Lantern Vale - 1x01 - Pilot WEBDL-720p.mkv");
    let additional_paths = Vec::from_fn(additional_count, |index| {
        let path = title_dir.join(format!(
            "Lantern Vale - 1x01 - Pilot cut{index} WEBDL-1080p.mkv"
        ));
        std::fs::write(&path, vec![index as u8; 256]).expect("write additional episode");
        path
    });
    let other_episode_path = title_dir.join("Lantern Vale - 1x02 - Second WEBDL-1080p.mkv");
    std::fs::write(&other_episode_path, b"second episode").expect("write other episode");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let library_scanner = Arc::new(MutableLibraryScanner::default());
    let mut scanned = additional_paths
        .iter()
        .map(PathBuf::as_path)
        .collect::<Vec<_>>();
    scanned.push(other_episode_path.as_path());
    library_scanner
        .set_library_files(build_test_library_files(&scanned))
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        library_scanner,
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        Arc::new(EmptySearchMetadataGateway),
    );
    let coverage = Arc::new(RecordingScopeIndexerCoverageRepo::default());
    let app = app
        .with_test_overrides(|builder| builder.with_scope_indexer_coverage_store(coverage.clone()));
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Lantern Vale".into(),
                facet: MediaFacet::Series,
                monitored: true,
                year: Some(2026),
                ..Default::default()
            },
        )
        .await
        .expect("create series title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, title_dir.to_string_lossy().as_ref())
        .await
        .expect("set series folder path");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    let mut episode_ids = Vec::new();
    for (number, name) in [("1", "Pilot"), ("2", "Second")] {
        let episode = app
            .services
            .catalog
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(season.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(number.to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some(format!("S01E0{number}")),
                title: Some(name.to_string()),
                air_date: Some("2026-01-01".to_string()),
                duration_seconds: Some(420),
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
                created_at: Utc::now(),
            })
            .await
            .expect("create episode");
        episode_ids.push(episode.id);
    }
    let episode_scope_key = crate::acquisition::convergence::convergence_scope_key(
        &SubmissionScope::Episode {
            episode_id: episode_ids[0].clone(),
        },
        &title.id,
    )
    .expect("episode scope key");
    coverage
        .record_coverage(&episode_scope_key, "series", "indexer-1", "fingerprint")
        .await
        .expect("record coverage");
    if series_movie_episode {
        let mut link =
            test_series_movie_link(&title.id, "Lantern Vale Movie", Some(2026), None, None);
        link.linked_episode_id = Some(episode_ids[0].clone());
        app.services
            .catalog
            .shows
            .upsert_series_movie_link(link)
            .await
            .expect("record series movie link");
    }
    let media_files = &app.services.library.media_files;
    let seed = |path: PathBuf, role: MediaFileRole, episode_id: String| {
        let title_id = title.id.clone();
        let title_id_for_roles = title.id.clone();
        async move {
            let file_id = media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id,
                    file_path: path.to_string_lossy().to_string(),
                    size_bytes: 256,
                    role,
                    quality_label: Some("1080p".to_string()),
                    ..Default::default()
                })
                .await
                .expect("seed episode file");
            media_files
                .link_file_to_episode(&file_id, &episode_id)
                .await
                .expect("link episode file");
            // A new link starts Additional, as in the store.
            if role.is_primary() {
                media_files
                    .set_media_file_roles_for_episode(
                        &title_id_for_roles,
                        &episode_id,
                        &file_id,
                        &[],
                    )
                    .await
                    .expect("make the file the episode's primary");
            }
        }
    };
    seed(
        primary_path.clone(),
        MediaFileRole::Primary,
        episode_ids[0].clone(),
    )
    .await;
    for path in &additional_paths {
        seed(
            path.clone(),
            MediaFileRole::Additional,
            episode_ids[0].clone(),
        )
        .await;
    }
    seed(
        other_episode_path.clone(),
        MediaFileRole::Additional,
        episode_ids[1].clone(),
    )
    .await;

    app.scan_library(&user, MediaFacet::Series)
        .await
        .expect("scan series library");

    let files = media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files after library scan");
    assert!(
        !files
            .iter()
            .any(|file| file.file_path == primary_path.to_string_lossy()),
        "the vanished primary's row is retired"
    );
    for (index, path) in additional_paths.iter().enumerate() {
        assert_eq!(
            std::fs::read(path).expect("additional file stays on disk"),
            vec![index as u8; 256]
        );
    }
    assert_eq!(
        std::fs::read(&other_episode_path).expect("other episode stays on disk"),
        b"second episode"
    );
    (
        additional_paths
            .iter()
            .map(|path| media_file_role_for_path(&files, path))
            .collect(),
        media_file_role_for_path(&files, other_episode_path.as_path()),
        !coverage
            .indexers_for_scope(&episode_scope_key)
            .await
            .is_empty(),
    )
}

#[tokio::test]
async fn series_library_scan_leaves_the_sole_additional_file_when_the_primary_vanishes() {
    assert_eq!(
        series_library_scan_roles_after_primary_vanishes(1).await,
        (vec![MediaFileRole::Additional], MediaFileRole::Additional)
    );
}

#[tokio::test]
async fn series_library_scan_leaves_a_series_movie_additional_file_when_the_primary_vanishes() {
    let (roles, other_role, _) =
        series_library_scan_roles_after_primary_vanishes_for(1, true).await;
    assert_eq!(
        (roles, other_role),
        (vec![MediaFileRole::Additional], MediaFileRole::Additional)
    );
}

#[tokio::test]
async fn series_library_scan_reopens_coverage_when_only_an_additional_file_remains() {
    let (roles, _, coverage_kept) =
        series_library_scan_roles_after_primary_vanishes_for(1, false).await;
    assert_eq!(roles, vec![MediaFileRole::Additional]);
    assert!(
        !coverage_kept,
        "an episode left with only an Additional file has no Primary and is searched again"
    );
}

#[tokio::test]
async fn series_library_scan_reopens_coverage_when_two_additional_files_remain() {
    let (roles, _, coverage_kept) =
        series_library_scan_roles_after_primary_vanishes_for(2, false).await;
    assert_eq!(
        roles,
        vec![MediaFileRole::Additional, MediaFileRole::Additional]
    );
    assert!(!coverage_kept, "the lost Primary reopens the episode");
}

#[tokio::test]
async fn series_library_scan_leaves_two_additional_files_when_the_primary_vanishes() {
    assert_eq!(
        series_library_scan_roles_after_primary_vanishes(2).await,
        (
            vec![MediaFileRole::Additional, MediaFileRole::Additional],
            MediaFileRole::Additional
        )
    );
}

#[tokio::test]
async fn scheduled_library_refresh_defers_until_setup_is_complete() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, _user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    assert!(!app.setup_complete().await.expect("read setup state"));
    app.run_scheduled_job_now(
        crate::JobKey::BackgroundLibraryRefreshSeries,
        crate::JobTriggerSource::ScheduledStartup,
    )
    .await
    .expect("defer first-run refresh before creating any scan");
    assert!(app.active_library_scan_sessions().await.is_empty());
}

#[tokio::test]
async fn scheduled_library_refresh_waits_for_pending_import_after_setup() {
    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        let (mut app, user) = bootstrap_with_scan_unmatched_tracking(
            Arc::new(StoredSettingsRepo::default()),
            Arc::new(MutableLibraryScanner::default()),
            Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
        );
        let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
        let jobs = Arc::new(RecordingJobRunRepo::default());
        app.services.workflow.external_import_monitor_snapshots = snapshots.clone();
        app.services.events.job_runs = jobs.clone();
        app.complete_setup(&user).await.expect("complete setup");
        let library_id = scryer_domain::default_library_id_for_facet(&facet);
        let session_id = crate::external_import_monitor_apply_session_id_for_library(&library_id);
        snapshots
            .append_external_import_monitor_snapshot_chunk(&ExternalImportMonitorSnapshotChunk {
                session_id: session_id.clone(),
                facet: facet.clone(),
                entry_kind: if facet == MediaFacet::Movie {
                    ExternalImportMonitorSnapshotEntryKind::Movie
                } else {
                    ExternalImportMonitorSnapshotEntryKind::Series
                },
                chunk_index: 0,
                payload_ndjson: String::new(),
                created_at: Utc::now().to_rfc3339(),
            })
            .await
            .expect("seed pending source monitoring state");
        let job_key = match facet {
            MediaFacet::Movie => crate::JobKey::BackgroundLibraryRefreshMovies,
            MediaFacet::Series => crate::JobKey::BackgroundLibraryRefreshSeries,
            MediaFacet::Anime => crate::JobKey::BackgroundLibraryRefreshAnime,
        };
        app.run_scheduled_job_now(job_key, crate::JobTriggerSource::ScheduledStartup)
            .await
            .expect("defer automatic scan until hinted scan consumes the snapshot");
        assert!(jobs.runs.lock().await.is_empty());
        assert_eq!(snapshots.chunks.lock().await.len(), 1);
        snapshots
            .delete_external_import_monitor_snapshot_chunks(&session_id, facet.clone())
            .await
            .expect("consume source snapshot");
        assert!(
            !app.has_pending_external_import_monitor_snapshot_for_library(&facet, &library_id)
                .await
                .expect("read consumed snapshot state")
        );
    }
}

#[tokio::test]
async fn arr_snapshot_scan_consumes_evidence_after_movie_insert_failure() {
    scan_arr_movie_fixture(ArrMovieScanFixture::InsertFailure).await;
}

#[tokio::test]
async fn arr_snapshot_scan_ignores_unfinished_file_records() {
    scan_arr_movie_fixture(ArrMovieScanFixture::Unfinished).await;
}

#[tokio::test]
async fn arr_snapshot_scan_rejects_missing_file_size() {
    scan_arr_movie_fixture(ArrMovieScanFixture::MissingSize).await;
}

#[tokio::test]
async fn arr_snapshot_scan_skips_unavailable_file_records() {
    scan_arr_movie_fixture(ArrMovieScanFixture::LookupFailure).await;
}

#[tokio::test]
async fn arr_snapshot_scan_retains_ready_snapshot_until_index_reads_recover() {
    scan_arr_movie_fixture(ArrMovieScanFixture::IndexFailure).await;
}

#[derive(Clone, Copy)]
enum ArrMovieScanFixture {
    Unfinished,
    MissingSize,
    LookupFailure,
    IndexFailure,
    InsertFailure,
}

async fn scan_arr_movie_fixture(fixture: ArrMovieScanFixture) {
    use crate::arr_file_snapshot::{
        ARR_FILE_SNAPSHOT_READY_CHUNK, ArrSnapshotFile, ArrSnapshotFileOwner, ArrSnapshotLine,
        arr_snapshot_path_key,
    };

    let directory = tempfile::tempdir().expect("temporary library");
    let folder = directory.path().join("Harbor Signal (2024)");
    std::fs::create_dir(&folder).expect("create movie folder");
    let file = folder.join("Harbor Signal.mkv");
    let index_failure = matches!(fixture, ArrMovieScanFixture::IndexFailure);
    if !index_failure {
        std::fs::write(&file, b"synthetic media").expect("create movie");
    }
    let (mut app, user, _) = bootstrap_movie_scan_app(
        directory.path(),
        build_test_library_files(&[file.as_path()]),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let files = Arc::new(MockMediaFileRepo::default());
    app.services.library.media_files = files.clone();
    let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
    app.services.workflow.external_import_monitor_snapshots = snapshots.clone();

    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Harbor Signal".into(),
                facet: MediaFacet::Movie,
                year: Some(2024),
                monitored: true,
                external_ids: vec![ExternalId::new("tmdb", "901")],
                ..Default::default()
            },
        )
        .await
        .expect("create movie title");
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, folder.to_str().expect("movie folder path"))
        .await
        .expect("record movie folder");
    app.services
        .catalog
        .titles
        .update_title_hydrated_metadata(
            &title.id,
            crate::TitleMetadataUpdate {
                metadata_language: Some(app.metadata_language().await),
                metadata_fetched_at: Some(Utc::now().to_rfc3339()),
                ..Default::default()
            },
        )
        .await
        .expect("mark movie metadata current");

    let movie = ArrSnapshotFile {
        run_id: "finalized-radarr-run".into(),
        path: arr_snapshot_path_key(file.to_str().expect("movie path")).expect("path key"),
        size_bytes: (!matches!(fixture, ArrMovieScanFixture::MissingSize)).then_some(15),
        owner: ArrSnapshotFileOwner::Movie {
            tmdb_id: Some("901".into()),
            imdb_id: None,
        },
        history_enriched: false,
        facts: crate::ArrFileEvidence {
            origin: crate::ArrFileOrigin::Radarr,
            release_group: Some("HarborGroup".into()),
            ..Default::default()
        },
    };
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let session_id = crate::external_import_monitor_apply_session_id_for_library(&library_id);
    let evidence =
        serde_json::to_string(&ArrSnapshotLine::ArrFile(&movie)).expect("snapshot file record");
    let monitor = serde_json::to_string(&crate::ExternalImportMonitorMovieEntry {
        title: None,
        tmdb_id: Some("901".into()),
        imdb_id: None,
        path: Some(folder.to_str().expect("movie folder path").into()),
        monitored: false,
    })
    .expect("snapshot monitoring record");
    let mut chunks = vec![(0, format!("{evidence}\n{monitor}"))];
    if !matches!(fixture, ArrMovieScanFixture::Unfinished) {
        chunks.push((
            ARR_FILE_SNAPSHOT_READY_CHUNK,
            serde_json::to_string(&ArrSnapshotLine::ArrFilesReady(&movie.run_id))
                .expect("snapshot marker"),
        ));
    }
    for (chunk_index, payload_ndjson) in chunks {
        snapshots
            .append_external_import_monitor_snapshot_chunk(&ExternalImportMonitorSnapshotChunk {
                session_id: session_id.clone(),
                facet: MediaFacet::Movie,
                entry_kind: ExternalImportMonitorSnapshotEntryKind::Movie,
                chunk_index,
                payload_ndjson,
                // Staged before the scan brought the title in.
                created_at: title.created_at.to_rfc3339(),
            })
            .await
            .expect("store finalized snapshot");
    }

    files.fail_verified_scan_insert.store(
        matches!(fixture, ArrMovieScanFixture::InsertFailure),
        Ordering::SeqCst,
    );
    snapshots.fail_arr_file_lookup.store(
        matches!(fixture, ArrMovieScanFixture::LookupFailure),
        Ordering::SeqCst,
    );
    snapshots.fail_arr_index_read_once.store(
        matches!(fixture, ArrMovieScanFixture::IndexFailure),
        Ordering::SeqCst,
    );
    let started = app
        .trigger_library_scan_by_id(&user, &library_id)
        .await
        .expect("accept scan");
    let completed =
        wait_for_projected_library_scan_session_matching(&app, &started.session_id, |session| {
            matches!(
                session.status,
                LibraryScanStatus::Completed | LibraryScanStatus::Warning
            )
        })
        .await;
    let summary = completed.summary.expect("scan summary");
    let expected_chunks = match fixture {
        ArrMovieScanFixture::Unfinished => 1,
        ArrMovieScanFixture::IndexFailure => 2,
        _ => 0,
    };
    assert_eq!(summary.arr_files_direct, 0);
    assert_eq!(
        summary.arr_files_conflicted,
        usize::from(!matches!(
            fixture,
            ArrMovieScanFixture::Unfinished | ArrMovieScanFixture::IndexFailure
        ))
    );
    let rows = files
        .list_media_files_for_title(&title.id)
        .await
        .expect("catalogued movie");
    if matches!(fixture, ArrMovieScanFixture::InsertFailure) {
        assert!(rows.is_empty());
        assert_eq!(summary.skipped, 1);
    } else if index_failure {
        assert!(rows.is_empty());
    } else {
        let [row] = rows.as_slice() else {
            panic!("expected one catalogued movie file")
        };
        assert!(row.arr_file_evidence.is_none());
    }
    assert_eq!(snapshots.chunks.lock().await.len(), expected_chunks);
    let movie = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("read movie")
        .expect("movie");
    assert_eq!(movie.monitored, expected_chunks != 0);
    if index_failure {
        std::fs::write(&file, b"synthetic media").expect("create movie before retry");
        let retry = app
            .trigger_library_scan_by_id(&user, &library_id)
            .await
            .expect("accept retry");
        let completed =
            wait_for_projected_library_scan_session_matching(&app, &retry.session_id, |session| {
                matches!(
                    session.status,
                    LibraryScanStatus::Completed | LibraryScanStatus::Warning
                )
            })
            .await;
        assert_eq!(
            completed
                .summary
                .expect("recovered scan summary")
                .arr_files_direct,
            1
        );
        assert!(snapshots.chunks.lock().await.is_empty());
        let rows = files
            .list_media_files_for_title(&title.id)
            .await
            .expect("catalogued movie");
        let [row] = rows.as_slice() else {
            panic!("expected one catalogued movie file")
        };
        assert!(row.arr_file_evidence.is_some());
        assert!(
            !app.services
                .catalog
                .titles
                .get_by_id(&title.id)
                .await
                .expect("read movie")
                .expect("movie")
                .monitored
        );
    }
}

#[tokio::test]
async fn arr_snapshot_scan_skips_unhydratable_title_and_adopts_healthy_pack() {
    use crate::arr_file_snapshot::{
        ARR_FILE_SNAPSHOT_READY_CHUNK, ArrSnapshotEpisode, ArrSnapshotFile, ArrSnapshotFileOwner,
        ArrSnapshotLine, arr_snapshot_path_key,
    };
    use crate::stored_paths::stored_path_to_path_buf;

    for facet in [MediaFacet::Series, MediaFacet::Anime] {
        let directory = tempfile::tempdir().expect("temporary library");
        let show_folder = directory.path().join("Beacon Signal");
        std::fs::create_dir(&show_folder).expect("create title folder");
        let pack = show_folder.join("Beacon.Signal.S01E01.mkv");
        let unavailable_folder = directory.path().join("Harbor Packet");
        std::fs::create_dir(&unavailable_folder).expect("create title folder");
        let unavailable_file = unavailable_folder.join("Harbor.Packet.S01E01.mkv");
        std::fs::write(&pack, b"synthetic media").expect("create pack media");
        std::fs::write(&unavailable_file, b"synthetic media")
            .expect("create unhydratable title media");

        let (mut app, user, _, _, files) =
            bootstrap_with_scan_unmatched_and_metadata_tracking_and_repos(
                Arc::new(StoredSettingsRepo::default()),
                Arc::new(NestedDiscoveryScanner),
                Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
                Arc::new(EmptySearchMetadataGateway),
            );
        let snapshots = Arc::new(MockExternalImportMonitorSnapshotRepo::default());
        app.services.workflow.external_import_monitor_snapshots = snapshots.clone();
        update_default_library_roots(
            &app,
            &user,
            facet.clone(),
            vec![build_root_folder_entry(directory.path(), true)],
        )
        .await
        .expect("configure the library root");

        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Beacon Signal".into(),
                    facet: facet.clone(),
                    monitored: true,
                    external_ids: vec![ExternalId::new("tvdb", "900001")],
                    ..Default::default()
                },
            )
            .await
            .expect("create the owned title");
        app.services
            .catalog
            .titles
            .set_folder_path(&title.id, show_folder.to_str().expect("title path"))
            .await
            .expect("set title folder");
        app.services
            .catalog
            .titles
            .update_title_hydrated_metadata(
                &title.id,
                crate::TitleMetadataUpdate {
                    metadata_language: Some(app.metadata_language().await),
                    metadata_fetched_at: Some(Utc::now().to_rfc3339()),
                    ..Default::default()
                },
            )
            .await
            .expect("mark healthy catalog metadata current");
        let unavailable = app
            .add_title(
                &user,
                NewTitle {
                    name: "Harbor Packet".into(),
                    facet: facet.clone(),
                    external_ids: vec![ExternalId::new("tvdb", "900002")],
                    ..Default::default()
                },
            )
            .await
            .expect("create title with unavailable metadata");
        app.services
            .catalog
            .titles
            .set_folder_path(
                &unavailable.id,
                unavailable_folder.to_str().expect("title path"),
            )
            .await
            .expect("set unavailable title folder");
        let season = app
            .services
            .catalog
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type: CollectionType::Season,
                collection_index: "1".into(),
                label: Some("Season 1".into()),
                ordered_path: None,
                narrative_order: Some("1".into()),
                first_episode_number: Some("1".into()),
                last_episode_number: Some("2".into()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create season");
        let mut episode_ids = Vec::new();
        for number in 1..=2 {
            let episode = app
                .services
                .catalog
                .shows
                .create_episode(Episode {
                    id: Id::new().0,
                    title_id: title.id.clone(),
                    collection_id: Some(season.id.clone()),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(number.to_string()),
                    season_number: Some("1".into()),
                    episode_label: None,
                    title: None,
                    air_date: None,
                    duration_seconds: None,
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: Some((920000 + number).to_string()),
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                    layout: None,
                })
                .await
                .expect("create episode");
            episode_ids.push(episode.id);
        }

        let file = |path: &Path, tvdb_id: &str, numbers: &[i32]| ArrSnapshotFile {
            run_id: "finalized-arr-run".into(),
            path: arr_snapshot_path_key(path.to_str().expect("media path")).expect("path key"),
            size_bytes: Some(15),
            owner: ArrSnapshotFileOwner::Series {
                tvdb_id: tvdb_id.into(),
                episodes: numbers
                    .iter()
                    .map(|number| ArrSnapshotEpisode {
                        tvdb_id: Some((920000 + number).to_string()),
                        season_number: 1,
                        episode_number: *number,
                    })
                    .collect(),
            },
            history_enriched: false,
            facts: crate::ArrFileEvidence {
                release_group: Some("BeaconGroup".into()),
                ..Default::default()
            },
        };
        let records = [
            file(&pack, "900001", &[1, 2]),
            file(&unavailable_file, "900002", &[1]),
        ];
        let mut data = records
            .iter()
            .map(|record| {
                serde_json::to_string(&ArrSnapshotLine::ArrFile(record)).expect("file record")
            })
            .collect::<Vec<_>>()
            .join("\n");
        data.push('\n');
        data.push_str(
            &serde_json::to_string(&crate::ExternalImportMonitorSeriesEntry {
                title: None,
                tvdb_id: Some("900001".into()),
                path: Some(show_folder.to_str().expect("title path").into()),
                monitored: false,
                seasons: Vec::new(),
                episodes: Vec::new(),
            })
            .expect("monitoring entry"),
        );
        let marker = serde_json::to_string(&ArrSnapshotLine::ArrFilesReady("finalized-arr-run"))
            .expect("generation marker");
        let library_id = scryer_domain::default_library_id_for_facet(&facet);
        let snapshot_id = crate::external_import_monitor_apply_session_id_for_library(&library_id);
        for (index, payload) in [(0, data), (ARR_FILE_SNAPSHOT_READY_CHUNK, marker)] {
            snapshots
                .append_external_import_monitor_snapshot_chunk(
                    &ExternalImportMonitorSnapshotChunk {
                        session_id: snapshot_id.clone(),
                        facet: facet.clone(),
                        entry_kind: ExternalImportMonitorSnapshotEntryKind::Series,
                        chunk_index: index,
                        payload_ndjson: payload,
                        // Staged before the scan brought the title in.
                        created_at: title.created_at.to_rfc3339(),
                    },
                )
                .await
                .expect("store finalized snapshot");
        }

        let started = app
            .trigger_library_scan_by_id(&user, &library_id)
            .await
            .expect("accept scan");
        let completed = wait_for_projected_library_scan_session_matching(
            &app,
            &started.session_id,
            |session| {
                matches!(
                    session.status,
                    LibraryScanStatus::Completed | LibraryScanStatus::Warning
                )
            },
        )
        .await;
        let summary = completed.summary.expect("scan summary");
        assert_eq!(summary.arr_files_direct, 1);
        assert_eq!(summary.arr_files_conflicted, 1);
        assert!(snapshots.chunks.lock().await.is_empty());
        assert!(
            files
                .list_media_files_for_title(&unavailable.id)
                .await
                .expect("unavailable title files")
                .is_empty()
        );
        assert!(
            !app.services
                .catalog
                .titles
                .get_by_id(&title.id)
                .await
                .expect("read healthy title")
                .expect("healthy title")
                .monitored
        );

        let rows = app
            .services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("catalogued files");
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .all(|row| stored_path_to_path_buf(&row.file_path) == pack)
        );
        let linked = rows
            .iter()
            .filter_map(|row| row.episode_id.as_deref())
            .collect::<HashSet<_>>();
        assert_eq!(
            linked,
            HashSet::from([episode_ids[0].as_str(), episode_ids[1].as_str()])
        );
        assert!(rows.iter().all(|row| {
            row.release_group.as_deref() == Some("BeaconGroup") && row.arr_file_evidence.is_some()
        }));
    }
}

#[tokio::test]
async fn cleared_unmatched_rows_are_removed_together_and_failures_are_only_warned() {
    use crate::library_scan_unmatched::{
        ClearedLibraryScanUnmatchedItems, IgnoredLibraryScanItemArgs, LibraryScanReason,
        build_ignored_library_scan_item,
    };

    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, _) = bootstrap_with_scan_unmatched_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let rows = [
        (
            MediaFacet::Series,
            "library-emberfall",
            "/media/Emberfall/S01E01.mkv",
        ),
        (
            MediaFacet::Series,
            "library-emberfall",
            "/media/Emberfall/S01E02.mkv",
        ),
        (
            MediaFacet::Anime,
            "library-cinderwake",
            "/media/Cinderwake/01.mkv",
        ),
        (
            MediaFacet::Series,
            "library-emberfall",
            "/media/Ashgrove/S01E01.mkv",
        ),
        (
            MediaFacet::Anime,
            "library-emberfall",
            "/media/Emberfall/S01E01.mkv",
        ),
    ];
    for (facet, library_id, item_path) in rows {
        let item = build_ignored_library_scan_item(
            &facet,
            library_id,
            IgnoredLibraryScanItemArgs {
                title_id: None,
                session_id: Some("fixture-session"),
                library_path: "/media",
                item_path,
                display_name: item_path,
                query: item_path,
                year_hint: None,
                reason_code: LibraryScanReason::SkippedUnusableTitleEvidence.into(),
                error_message: None,
                size_bytes: None,
            },
        );
        unmatched_items
            .upsert_library_scan_unmatched_item(&item)
            .await
            .expect("seed unmatched item");
    }
    let remaining = |items: Vec<LibraryScanUnmatchedItem>| {
        let mut rows: Vec<_> = items
            .into_iter()
            .map(|item| (item.facet, item.library_id, item.item_path))
            .collect();
        rows.sort_by(|a, b| (a.0.as_str(), &a.1, &a.2).cmp(&(b.0.as_str(), &b.1, &b.2)));
        rows
    };

    // A failing store keeps every row and the walk carries on.
    let failing_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    for item in unmatched_items.items().await {
        failing_items
            .upsert_library_scan_unmatched_item(&item)
            .await
            .expect("seed failing unmatched item");
    }
    let (failing_app, _) = bootstrap_with_scan_unmatched_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        failing_items.clone(),
    );
    let mut failing = ClearedLibraryScanUnmatchedItems::new(&failing_app, "title-emberfall");
    failing.push(
        &MediaFacet::Series,
        "library-emberfall",
        "/media/Emberfall/S01E01.mkv",
    );
    failing_items
        .fail_delete("injected unmatched-item cleanup failure")
        .await;
    failing.clear().await;
    assert_eq!(failing_items.items().await.len(), 5);

    let mut cleared = ClearedLibraryScanUnmatchedItems::new(&app, "title-emberfall");
    cleared.push(
        &MediaFacet::Series,
        "library-emberfall",
        " /media/Emberfall/S01E01.mkv ",
    );
    cleared.push(
        &MediaFacet::Anime,
        "library-cinderwake",
        "/media/Cinderwake/01.mkv",
    );
    cleared.push(
        &MediaFacet::Series,
        "library-emberfall",
        "/media/Emberfall/S01E02.mkv",
    );
    cleared.push(&MediaFacet::Series, "library-emberfall", "   ");
    cleared.clear().await;

    assert_eq!(
        remaining(unmatched_items.items().await),
        vec![
            (
                MediaFacet::Anime,
                "library-emberfall".to_string(),
                "/media/Emberfall/S01E01.mkv".to_string(),
            ),
            (
                MediaFacet::Series,
                "library-emberfall".to_string(),
                "/media/Ashgrove/S01E01.mkv".to_string(),
            ),
        ]
    );

    // A cleared collector is empty, so clearing again removes nothing more.
    cleared.clear().await;
    assert_eq!(unmatched_items.items().await.len(), 2);
}

#[tokio::test]
async fn cleared_unmatched_row_persisted_again_in_the_same_walk_is_kept_as_new() {
    use crate::library_scan_unmatched::{
        ClearedLibraryScanUnmatchedItems, IgnoredLibraryScanItemArgs, LibraryScanReason,
        build_ignored_library_scan_item,
    };

    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, _) = bootstrap_with_scan_unmatched_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let item_path = "/media/Emberfall/S01E03.mkv";
    let row = |created_at: &str| {
        let mut item = build_ignored_library_scan_item(
            &MediaFacet::Series,
            "library-emberfall",
            IgnoredLibraryScanItemArgs {
                title_id: Some("title-emberfall"),
                session_id: Some("fixture-session"),
                library_path: "/media",
                item_path,
                display_name: item_path,
                query: item_path,
                year_hint: None,
                reason_code: LibraryScanReason::SkippedUnusableTitleEvidence.into(),
                error_message: None,
                size_bytes: None,
            },
        );
        item.created_at = created_at.to_string();
        item
    };
    unmatched_items
        .upsert_library_scan_unmatched_item(&row("2026-01-01T00:00:00Z"))
        .await
        .expect("seed unmatched item");

    // The walk clears the row, then records the same path as unmatched again.
    // The earlier clear runs first, as the per-row delete did, so the row is
    // written fresh rather than merged into the old one, and the batch at the
    // end of the walk leaves it in place.
    let mut cleared = ClearedLibraryScanUnmatchedItems::new(&app, "title-emberfall");
    cleared.push(&MediaFacet::Series, "library-emberfall", item_path);
    cleared
        .clear_before_persist(&MediaFacet::Series, "library-emberfall", item_path)
        .await;
    unmatched_items
        .upsert_library_scan_unmatched_item(&row("2026-02-01T00:00:00Z"))
        .await
        .expect("persist unmatched item again");
    cleared.clear().await;

    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].item_path, item_path);
    assert_eq!(items[0].created_at, "2026-02-01T00:00:00Z");
}

#[tokio::test]
async fn cleared_unmatched_rows_of_a_dropped_walk_are_still_removed() {
    use crate::library_scan_unmatched::{
        ClearedLibraryScanUnmatchedItems, IgnoredLibraryScanItemArgs, LibraryScanReason,
        build_ignored_library_scan_item,
    };

    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, _) = bootstrap_with_scan_unmatched_tracking(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    let item_path = "/media/Cinderwake/S01E01.mkv";
    let item = build_ignored_library_scan_item(
        &MediaFacet::Series,
        "library-cinderwake",
        IgnoredLibraryScanItemArgs {
            title_id: Some("title-cinderwake"),
            session_id: Some("fixture-session"),
            library_path: "/media",
            item_path,
            display_name: item_path,
            query: item_path,
            year_hint: None,
            reason_code: LibraryScanReason::SkippedUnusableTitleEvidence.into(),
            error_message: None,
            size_bytes: None,
        },
    );
    unmatched_items
        .upsert_library_scan_unmatched_item(&item)
        .await
        .expect("seed unmatched item");

    // A walk dropped before it ends (its title task aborted) never reaches
    // its own clear; the rows it already cleared are removed anyway.
    let mut cleared = ClearedLibraryScanUnmatchedItems::new(&app, "title-cinderwake");
    cleared.push(&MediaFacet::Series, "library-cinderwake", item_path);
    drop(cleared);

    tokio::time::timeout(std::time::Duration::from_secs(30), async {
        while !unmatched_items.items().await.is_empty() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("dropped walk's cleared rows should be removed");
}

/// Probe store that keeps the last signature per title and counts writes.
#[derive(Default)]
struct RecordingProbeRepo {
    rows: Mutex<HashMap<String, LibraryProbeSignature>>,
    writes: std::sync::atomic::AtomicUsize,
}

#[async_trait]
impl LibraryProbeRepository for RecordingProbeRepo {
    async fn get_probe_signature(
        &self,
        title_id: &str,
    ) -> AppResult<Option<LibraryProbeSignature>> {
        Ok(self.rows.lock().await.get(title_id).cloned())
    }

    async fn upsert_probe_signature(&self, probe: &LibraryProbeSignature) -> AppResult<()> {
        self.writes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.rows
            .lock()
            .await
            .insert(probe.title_id.clone(), probe.clone());
        Ok(())
    }

    async fn delete_probe_signatures_for_title_ids(&self, _: &[String]) -> AppResult<u32> {
        Ok(0)
    }
}

/// A refresh of a folder whose signature has not changed writes no probe row
/// and never walks the folder; a changed folder still records its signature.
#[tokio::test]
async fn an_unchanged_refresh_probe_writes_nothing() {
    use crate::library::discovery::{
        BackgroundRefreshProbeOutcome, run_background_refresh_probe_with_delta,
    };

    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("Lantern Cove (2031).mkv"), b"synthetic").expect("seed file");
    let probes = Arc::new(RecordingProbeRepo::default());
    let (app, _actor) = bootstrap();
    let app =
        app.with_test_overrides(|services| services.with_library_probe_signatures(probes.clone()));

    let first = run_background_refresh_probe_with_delta(&app, "title-lantern", dir.path(), async {
        Ok((
            (),
            HashSet::from(["a".to_string()]),
            HashSet::<String>::new(),
        ))
    })
    .await
    .expect("first probe");
    assert!(matches!(first, BackgroundRefreshProbeOutcome::Changed(())));
    assert_eq!(probes.writes.load(std::sync::atomic::Ordering::SeqCst), 1);
    let recorded = probes
        .rows
        .lock()
        .await
        .get("title-lantern")
        .map(|probe| (probe.probe_signature_value.clone(), probe.last_probed_at));

    let walked = std::sync::atomic::AtomicBool::new(false);
    let second =
        run_background_refresh_probe_with_delta(&app, "title-lantern", dir.path(), async {
            walked.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(((), HashSet::<String>::new(), HashSet::<String>::new()))
        })
        .await
        .expect("second probe");
    assert!(matches!(second, BackgroundRefreshProbeOutcome::Unchanged));
    assert!(!walked.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(
        probes.writes.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "an unchanged folder must not rewrite its probe row"
    );
    assert_eq!(
        probes
            .rows
            .lock()
            .await
            .get("title-lantern")
            .map(|probe| (probe.probe_signature_value.clone(), probe.last_probed_at)),
        recorded
    );
}

/// A background refresh that finds the same refused title boundary as the
/// last one leaves its row as it was: same scan session, same `updated_at`.
#[tokio::test]
async fn a_repeat_refresh_leaves_an_unchanged_refused_boundary_row_alone() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let mixed_parent = tempdir.path().join("L").join("Lantern Cove (2031)");
    let mixed_child = mixed_parent.join("Harbor Lights (2032)");
    std::fs::create_dir_all(&mixed_child).expect("create mixed layout");
    std::fs::write(mixed_parent.join("Lantern Cove (2031).mkv"), b"parent")
        .expect("write parent movie file");
    std::fs::write(mixed_child.join("Harbor Lights (2032).mkv"), b"child")
        .expect("write nested movie file");

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "movies.path",
            tempdir.path().to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
    );
    app.services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            crate::FOLDER_TEMPLATE_KEY,
            Some(MediaFacet::Movie.as_str().to_string()),
            serde_json::to_string("{title_first_character}/{title_with_article} ({year})")
                .expect("serialize template"),
            "test",
            None,
        )
        .await
        .expect("set the nested movie folder template");
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile legacy movie root");

    let refused_row = || async {
        let items = unmatched_items.items().await;
        let rows: Vec<_> = items
            .into_iter()
            .filter(|item| {
                item.item_path == mixed_parent.to_string_lossy()
                    && item
                        .reason_code
                        .is(crate::LibraryScanReason::InvalidTitleBoundary)
            })
            .collect();
        assert_eq!(rows.len(), 1, "{rows:?}");
        rows.into_iter().next().unwrap()
    };

    app.background_library_refresh_with_tracking(&user, MediaFacet::Movie, "refresh-one")
        .await
        .expect("first refresh");
    let first = refused_row().await;
    assert_eq!(first.scan_session_id, "refresh-one");
    assert_eq!(first.status, PendingImportStatus::Ignored);

    app.background_library_refresh_with_tracking(&user, MediaFacet::Movie, "refresh-two")
        .await
        .expect("second refresh");
    let second = refused_row().await;
    assert_eq!(
        second, first,
        "an unchanged refused boundary must not be rewritten"
    );
}

/// An encode keeps the standing of the file it was made from: the bar a
/// candidate must beat, its tier and its revision are the source's, while a
/// file without a source is judged by its own facts as before.
#[tokio::test]
async fn an_encode_is_ranked_by_the_file_it_was_made_from() {
    let harness = bootstrap_media_request_app();
    let title = make_due_hydration_title("encode-movie", MediaFacet::Movie, 9502);
    harness.titles.store.lock().await.push(title.clone());
    let profile = test_quality_profile("4k");
    let context = harness
        .app
        .resolve_canonical_scoring_context(&title, &profile)
        .await;
    let basis = crate::quality_profile::CoverageSizeBasis::default();

    let file_named = |release: &str, size_bytes: i64, width: i32, height: i32| {
        let parsed = crate::release_parser::parse_release_metadata(release);
        TitleMediaFile {
            id: "encode-movie-file".into(),
            title_id: title.id.clone(),
            file_path: "/data/Movies/Quill Harbor (2024)/Quill Harbor (2024).mkv".into(),
            size_bytes,
            role: crate::MediaFileRole::Primary,
            scan_status: crate::MediaFileScanStatus::Scanned,
            created_at: "2026-01-01T00:00:00Z".into(),
            scene_name: Some(release.to_string()),
            quality_label: parsed.quality.clone(),
            resolution: parsed.quality.clone(),
            release_group: parsed.release_group.clone(),
            video_codec: parsed.video_codec,
            video_width: Some(width),
            video_height: Some(height),
            duration_seconds: Some(7_200),
            ..Default::default()
        }
    };
    let source = file_named(
        "Quill.Harbor.2024.2160p.BluRay.REMUX.H.265-SOURCE",
        60_000_000_000,
        3840,
        2160,
    );
    let bare_encode = file_named(
        "Quill.Harbor.2024.720p.WEB-DL.AV1-ENCODE",
        2_000_000_000,
        1280,
        720,
    );
    let encode = TitleMediaFile {
        source: Some(Box::new(crate::MediaFileSourceFacts::of(
            &source,
            crate::MediaFileSourceKind::ExternalEncode,
        ))),
        ..bare_encode.clone()
    };

    let source_bar = harness.app.incumbent_bar(&source, &context, basis);
    let encode_bar = harness.app.incumbent_bar(&encode, &context, basis);
    let bare_bar = harness.app.incumbent_bar(&bare_encode, &context, basis);
    assert_eq!(encode_bar.score, source_bar.score);
    assert_eq!(encode_bar.tier_index, source_bar.tier_index);
    assert_eq!(encode_bar.revision, source_bar.revision);
    assert_ne!(
        (bare_bar.score, bare_bar.tier_index),
        (source_bar.score, source_bar.tier_index),
        "without its source the encode is judged by what it is now"
    );
    assert_eq!(
        crate::canonical_scoring::score_media_file(&encode, &context.view(basis, false)).total,
        crate::canonical_scoring::score_media_file(&source, &context.view(basis, false)).total,
    );
}

/// A scan ranks an added quality profile's files under that profile and its
/// key, so a rule reading `input.profile.main` scores a file exactly as the
/// import that landed it did; main's files score as they always have.
#[tokio::test]
async fn a_scan_ranks_an_added_profiles_files_as_their_import_judged_them() {
    use crate::null_repositories::InMemoryQualityProfileSlotRepository;
    use crate::ports::QualityProfileSlotRepository;

    let mut harness = bootstrap_media_request_app();
    let slots = Arc::new(InMemoryQualityProfileSlotRepository::default());
    harness.app = harness
        .app
        .with_test_overrides(|builder| builder.with_quality_profile_slot_store(slots.clone()));
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let added =
        scryer_domain::ProfileSlot::parse_added("q00000000000000b1").expect("generated form");
    slots
        .upsert_library_profile_slot(&scryer_domain::LibraryProfileSlot {
            library_id: library_id.clone(),
            profile_slot: added.clone(),
            quality_profile_id: "4k".to_string(),
            position: 1,
            placement: scryer_domain::ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("the library adds the 4K profile");
    let title = make_due_hydration_title("scan-movie", MediaFacet::Movie, 9501);
    harness.titles.store.lock().await.push(title.clone());
    slots.place_title(&title.id, &library_id);
    *harness
        .app
        .services
        .customization
        .user_rules
        .write()
        .unwrap() = scryer_rules::UserRulesEngine::build(&[scryer_rules::UserPolicy {
        id: "added_bonus".to_string(),
        name: "added_bonus".to_string(),
        rego_source: scryer_rules::rewrite_package_declaration(
            "import rego.v1\nscore_entry[\"added\"] := 250 if { not input.profile.main }\n",
            "added_bonus",
        ),
        origin: scryer_rules::PolicyOrigin::User,
        applied_facets: vec!["movie".to_string()],
    }])
    .expect("rule builds");

    let release = "Quill.Harbor.2024.2160p.WEB-DL.H.265-MARKED";
    let parsed = crate::release_parser::parse_release_metadata(release);
    let file_under = |profile_slot: &scryer_domain::ProfileSlot| TitleMediaFile {
        id: "scan-movie-file".into(),
        title_id: title.id.clone(),
        file_path: "/data/Movies/Quill Harbor (2024)/Quill Harbor (2024).mkv".into(),
        size_bytes: 20_000_000_000,
        role: crate::MediaFileRole::Primary,
        scan_status: crate::MediaFileScanStatus::Imported,
        created_at: "2026-01-01T00:00:00Z".into(),
        scene_name: Some(release.to_string()),
        quality_label: parsed.quality.clone(),
        resolution: parsed.quality.clone(),
        release_group: parsed.release_group.clone(),
        profile_slot: profile_slot.clone(),
        ..Default::default()
    };
    let basis = crate::quality_profile::CoverageSizeBasis::default();

    // Import judges an added profile's file under that profile and its key.
    let added_profile = harness
        .app
        .resolve_quality_profile_for_title_in_slot(&title, Some("movie"), &added)
        .await
        .expect("the title has the 4K profile");
    let imported = harness
        .app
        .resolve_canonical_scoring_context(&title, &added_profile)
        .await
        .for_profile_slot(added.clone());
    let scanned =
        crate::library::workflow::movie_role_scoring_context(&harness.app, &title, &added).await;
    let file = file_under(&added);
    assert!(!scanned.view(basis, false).profile_main);
    assert_eq!(scanned.profile().id, added_profile.id);
    assert_eq!(
        harness.app.incumbent_bar(&file, &scanned, basis).score,
        harness.app.incumbent_bar(&file, &imported, basis).score,
        "scan and import score the added profile's file alike"
    );
    let as_main = harness
        .app
        .resolve_canonical_scoring_context(&title, &added_profile)
        .await;
    assert_eq!(
        harness.app.incumbent_bar(&file, &scanned, basis).score,
        harness.app.incumbent_bar(&file, &as_main, basis).score + 250,
        "the rule's added-profile bonus applies"
    );

    // A main file is ranked as before: main's key, no bonus.
    let main = scryer_domain::ProfileSlot::main();
    let scanned_main =
        crate::library::workflow::movie_role_scoring_context(&harness.app, &title, &main).await;
    assert!(scanned_main.view(basis, false).profile_main);
    let main_file = file_under(&main);
    let unkeyed = harness
        .app
        .resolve_canonical_scoring_context(&title, scanned_main.profile())
        .await;
    assert_eq!(
        harness
            .app
            .incumbent_bar(&main_file, &scanned_main, basis)
            .score,
        harness.app.incumbent_bar(&main_file, &unkeyed, basis).score
    );
}

/// A movie library root, and a folder outside it, for linked folder tests.
#[cfg(unix)]
struct LinkedLibraryFixture {
    _dirs: (tempfile::TempDir, tempfile::TempDir),
    root: PathBuf,
    outside: PathBuf,
}

#[cfg(unix)]
impl LinkedLibraryFixture {
    fn new() -> Self {
        let root_dir = tempfile::tempdir().expect("library tempdir");
        let outside_dir = tempfile::tempdir().expect("outside tempdir");
        let root = std::fs::canonicalize(root_dir.path()).expect("canonical root");
        let outside = std::fs::canonicalize(outside_dir.path()).expect("canonical outside");
        Self {
            _dirs: (root_dir, outside_dir),
            root,
            outside,
        }
    }

    /// `Example Film Alpha (2026)` kept outside the library, linked into it.
    fn linked_film(&self) -> (PathBuf, PathBuf) {
        let target = self.outside.join("store/Example Film Alpha (2026)");
        std::fs::create_dir_all(&target).expect("create film folder");
        std::fs::write(
            target.join("Example.Film.Alpha.2026.1080p.mkv"),
            b"example film alpha",
        )
        .expect("write film");
        let link = self.root.join("Example Film Alpha (2026)");
        std::os::unix::fs::symlink(&target, &link).expect("link film folder");
        (link, target)
    }

    async fn app(&self) -> (AppUseCase, User, Arc<TrackingLibraryScanUnmatchedItemRepo>) {
        let file = self
            .root
            .join("Example Film Alpha (2026)/Example.Film.Alpha.2026.1080p.mkv");
        bootstrap_movie_scan_app(
            &self.root,
            build_test_library_files(&[file.as_path()]),
            Arc::new(FixedBatchSearchMetadataGateway {
                results: vec![MetadataSearchItem {
                    is_adult: false,
                    tvdb_id: "778899".to_string(),
                    smg_id: None,
                    primary_source: None,
                    external_ids: vec![],
                    name: "Example Film Alpha".to_string(),
                    year: Some(2026),
                    auto_match_safe: true,
                    auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
                }],
            }),
        )
        .await
    }

    /// Every entry outside the library, never followed.
    fn outside_tree(&self) -> Vec<(PathBuf, String)> {
        let mut entries = Vec::new();
        let mut pending = vec![self.outside.clone()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder).expect("list outside folder") {
                let path = entry.expect("outside entry").path();
                let kind = std::fs::symlink_metadata(&path).expect("lstat").file_type();
                let described = if kind.is_symlink() {
                    format!("link {}", std::fs::read_link(&path).unwrap().display())
                } else if kind.is_dir() {
                    pending.push(path.clone());
                    "folder".to_owned()
                } else {
                    format!("file {:?}", std::fs::read(&path).unwrap())
                };
                entries.push((path, described));
            }
        }
        entries.sort();
        entries
    }

    /// The library root's own entries, never followed.
    fn root_entries(&self) -> Vec<String> {
        let mut names = std::fs::read_dir(&self.root)
            .expect("list root")
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        names
    }
}

#[cfg(unix)]
#[tokio::test]
async fn movie_full_scan_converts_a_linked_title_folder_into_a_folder_of_links() {
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let before = fixture.outside_tree();
    let (app, user, unmatched_items) = fixture.app().await;

    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("scan movie library");

    assert_eq!(summary.unmatched, 0, "{:?}", unmatched_items.items().await);
    assert!(std::fs::symlink_metadata(&link).unwrap().is_dir());
    let film = link.join("Example.Film.Alpha.2026.1080p.mkv");
    assert_eq!(
        std::fs::read_link(&film).unwrap(),
        target.join("Example.Film.Alpha.2026.1080p.mkv")
    );
    assert_eq!(std::fs::read(&film).unwrap(), b"example film alpha");
    assert_eq!(fixture.outside_tree(), before);
    assert_eq!(fixture.root_entries(), vec!["Example Film Alpha (2026)"]);
    let titles = app
        .services
        .catalog
        .titles
        .list(Some(MediaFacet::Movie), None)
        .await
        .expect("list titles");
    assert_eq!(titles.len(), 1);
    assert_eq!(
        titles[0].folder_path.as_deref(),
        Some(link.to_string_lossy().as_ref())
    );
}

/// Which scan passes over a title that already records a linked folder.
#[cfg(unix)]
#[derive(Clone, Copy, Debug)]
enum OwnedLinkScan {
    Full,
    Refresh,
}

/// A title records a folder that is still a link, as one left by a
/// conversion that failed after the title recorded it. A later scan of any
/// kind converts it under the same checks.
#[cfg(unix)]
#[tokio::test]
async fn a_later_scan_converts_a_linked_folder_its_title_already_records() {
    for scan in [OwnedLinkScan::Refresh, OwnedLinkScan::Full] {
        let fixture = LinkedLibraryFixture::new();
        let (link, target) = fixture.linked_film();
        let before = fixture.outside_tree();
        let (app, user, _) = fixture.app().await;
        create_movie_title_with_folder(&app, &user, "Example Film Alpha", &link).await;

        match scan {
            OwnedLinkScan::Full => {
                app.scan_library(&user, MediaFacet::Movie)
                    .await
                    .expect("scan movie library");
            }
            OwnedLinkScan::Refresh => {
                app.background_library_refresh_with_tracking(&user, MediaFacet::Movie, "refresh")
                    .await
                    .expect("refresh movie library");
            }
        }

        assert!(
            std::fs::symlink_metadata(&link).unwrap().is_dir(),
            "{scan:?}: the folder is converted"
        );
        assert_eq!(
            std::fs::read_link(link.join("Example.Film.Alpha.2026.1080p.mkv")).unwrap(),
            target.join("Example.Film.Alpha.2026.1080p.mkv"),
            "{scan:?}"
        );
        assert_eq!(fixture.outside_tree(), before, "{scan:?}");
    }
}

/// A series that records a title folder still a link: a later full scan or
/// refresh converts it.
#[cfg(unix)]
#[tokio::test]
async fn a_later_scan_converts_a_linked_series_folder_its_title_already_records() {
    for scan in [OwnedLinkScan::Full, OwnedLinkScan::Refresh] {
        let root_dir = tempfile::tempdir().expect("library tempdir");
        let outside_dir = tempfile::tempdir().expect("outside tempdir");
        let root = std::fs::canonicalize(root_dir.path()).unwrap();
        let outside = std::fs::canonicalize(outside_dir.path()).unwrap();
        let target = outside.join("store/Fixture Show");
        std::fs::create_dir_all(target.join("Season 01")).unwrap();
        std::fs::write(target.join("Season 01/Fixture.Show.S01E01.mkv"), b"one").unwrap();
        let show = root.join("Fixture Show");
        std::os::unix::fs::symlink(&target, &show).unwrap();

        let settings = Arc::new(StoredSettingsRepo::default());
        settings
            .set_value(
                SETTINGS_SCOPE_MEDIA,
                "series.path",
                root.to_string_lossy().as_ref(),
            )
            .await;
        let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
            settings,
            Arc::new(MutableLibraryScanner::default()),
            Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
            Arc::new(EmptySearchMetadataGateway),
        );
        app.reconcile_default_library_roots()
            .await
            .expect("reconcile series root");
        create_series_title_owning(&app, &user, "Fixture Show", &show).await;

        match scan {
            OwnedLinkScan::Full => {
                app.scan_library(&user, MediaFacet::Series)
                    .await
                    .expect("scan series library");
            }
            OwnedLinkScan::Refresh => {
                app.background_library_refresh_with_tracking(&user, MediaFacet::Series, "refresh")
                    .await
                    .expect("refresh series library");
            }
        }

        assert!(
            std::fs::symlink_metadata(&show).unwrap().is_dir(),
            "{scan:?}: the folder is converted"
        );
        assert_eq!(
            std::fs::read_link(show.join("Season 01/Fixture.Show.S01E01.mkv")).unwrap(),
            target.join("Season 01/Fixture.Show.S01E01.mkv"),
            "{scan:?}"
        );
        assert_eq!(
            std::fs::read(target.join("Season 01/Fixture.Show.S01E01.mkv")).unwrap(),
            b"one"
        );
    }
}

/// What a linked title folder points at when its conversion is refused.
#[cfg(unix)]
#[derive(Clone, Copy, Debug)]
enum RefusedTarget {
    LibraryRoot,
    InsideLibraryRoot,
    RecordedTitleFolder,
    InsideRecordedTitleFolder,
    Unreadable,
}

#[cfg(unix)]
#[tokio::test]
async fn a_refused_linked_title_folder_is_left_as_it_is() {
    for refused in [
        RefusedTarget::LibraryRoot,
        RefusedTarget::InsideLibraryRoot,
        RefusedTarget::RecordedTitleFolder,
        RefusedTarget::InsideRecordedTitleFolder,
        RefusedTarget::Unreadable,
    ] {
        let fixture = LinkedLibraryFixture::new();
        let (app, user, _) = fixture.app().await;
        let recorded = fixture.outside.join("Owned Film (2020)");
        std::fs::create_dir_all(recorded.join("Extras")).unwrap();
        std::fs::write(recorded.join("Owned.Film.2020.mkv"), b"owned").unwrap();
        create_movie_title_with_folder(&app, &user, "Owned Film", &recorded).await;
        std::fs::create_dir_all(fixture.root.join("Neighbour Film (2021)")).unwrap();
        let target = match refused {
            RefusedTarget::LibraryRoot => fixture.root.clone(),
            RefusedTarget::InsideLibraryRoot => fixture.root.join("Neighbour Film (2021)"),
            RefusedTarget::RecordedTitleFolder => recorded.clone(),
            RefusedTarget::InsideRecordedTitleFolder => recorded.join("Extras"),
            RefusedTarget::Unreadable => fixture.outside.join("gone"),
        };
        let link = fixture.root.join("Example Film Alpha (2026)");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let before = fixture.outside_tree();
        let root_before = fixture.root_entries();

        let error = crate::library::linked_adoption::adopting(
            vec![crate::library::linked_adoption::LinkedFolder::unresolved(
                link.clone(),
            )],
            &Default::default(),
            crate::library::linked_adoption::adopt_pending(&app, None),
        )
        .await
        .0
        .expect_err("the conversion is refused");

        let expected = match refused {
            RefusedTarget::LibraryRoot | RefusedTarget::InsideLibraryRoot => {
                crate::LinkedFolderReason::TargetInLibrary.code()
            }
            RefusedTarget::RecordedTitleFolder | RefusedTarget::InsideRecordedTitleFolder => {
                crate::LinkedFolderReason::TargetInTitleFolder.code()
            }
            RefusedTarget::Unreadable => crate::LinkedFolderReason::TargetUnavailable.code(),
        };
        assert_eq!(error.validation_reason(), Some(expected), "{refused:?}");
        assert_eq!(std::fs::read_link(&link).unwrap(), target, "{refused:?}");
        assert_eq!(fixture.root_entries(), root_before, "{refused:?}");
        assert_eq!(fixture.outside_tree(), before, "{refused:?}");
    }
}

/// Convert the linked folder at `link` as a scan that matched it would.
#[cfg(unix)]
async fn adopt_linked(app: &AppUseCase, link: &Path) -> AppResult<()> {
    crate::library::linked_adoption::adopting(
        vec![crate::library::linked_adoption::LinkedFolder::unresolved(
            link.to_path_buf(),
        )],
        &Default::default(),
        async {
            crate::library::linked_adoption::adopt_pending(app, None).await?;
            crate::library::linked_adoption::convert_adopted(None).await
        },
    )
    .await
    .0
}

/// A linked folder inside a linked title folder that leads into the library
/// or a recorded title's folder refuses the whole conversion: the title
/// folder stays the link it is.
#[cfg(unix)]
#[tokio::test]
async fn a_refused_nested_link_refuses_the_whole_conversion() {
    for (nested, expected) in [
        ("Library", crate::LinkedFolderReason::TargetInLibrary.code()),
        (
            "Owned",
            crate::LinkedFolderReason::TargetInTitleFolder.code(),
        ),
    ] {
        let fixture = LinkedLibraryFixture::new();
        let (app, user, _) = fixture.app().await;
        let recorded = fixture.outside.join("Owned Film (2020)");
        std::fs::create_dir_all(&recorded).unwrap();
        std::fs::write(recorded.join("Owned.Film.2020.mkv"), b"owned").unwrap();
        create_movie_title_with_folder(&app, &user, "Owned Film", &recorded).await;
        std::fs::create_dir_all(fixture.root.join("Neighbour Film (2021)")).unwrap();
        std::fs::write(
            fixture
                .root
                .join("Neighbour Film (2021)/Neighbour.Film.2021.mkv"),
            b"neighbour",
        )
        .unwrap();
        let (link, target) = fixture.linked_film();
        let into = match nested {
            "Library" => fixture.root.join("Neighbour Film (2021)"),
            _ => recorded.clone(),
        };
        std::os::unix::fs::symlink(&into, target.join(nested)).unwrap();
        let before = fixture.outside_tree();
        let root_before = fixture.root_entries();

        let error = adopt_linked(&app, &link)
            .await
            .expect_err("the conversion is refused");

        assert_eq!(error.validation_reason(), Some(expected), "{nested}");
        assert_eq!(std::fs::read_link(&link).unwrap(), target, "{nested}");
        assert_eq!(fixture.root_entries(), root_before, "{nested}");
        assert_eq!(fixture.outside_tree(), before, "{nested}");
    }
}

/// A linked title folder whose target is a mount point, a folder that is the
/// top of its own volume, converts like any other. A temporary folder stands
/// in for the mount point where no mount can be made: the conversion treats
/// both the same, as a folder reached through a link.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_folder_that_leads_to_a_mount_point_is_converted() {
    let fixture = LinkedLibraryFixture::new();
    let (app, _, _) = fixture.app().await;
    let mount = tempfile::tempdir().expect("mount stand-in");
    let mount_path = std::fs::canonicalize(mount.path()).unwrap();
    std::fs::write(mount_path.join("Example.Film.Alpha.2026.mkv"), b"film").unwrap();
    let link = fixture.root.join("Example Film Alpha (2026)");
    std::os::unix::fs::symlink(&mount_path, &link).unwrap();

    adopt_linked(&app, &link)
        .await
        .expect("the conversion runs");

    assert!(std::fs::symlink_metadata(&link).unwrap().is_dir());
    assert_eq!(
        std::fs::read_link(link.join("Example.Film.Alpha.2026.mkv")).unwrap(),
        mount_path.join("Example.Film.Alpha.2026.mkv")
    );
    assert_eq!(
        std::fs::read(mount_path.join("Example.Film.Alpha.2026.mkv")).unwrap(),
        b"film"
    );
}

#[cfg(unix)]
impl LinkedLibraryFixture {
    /// The fixture's app with its title store, so a test can make folder
    /// writes fail.
    async fn app_with_titles(&self) -> (AppUseCase, User, Arc<MockTitleRepo>) {
        let settings = Arc::new(StoredSettingsRepo::default());
        settings
            .set_value(
                SETTINGS_SCOPE_MEDIA,
                "movies.path",
                self.root.to_string_lossy().as_ref(),
            )
            .await;
        let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
            settings,
            Arc::new(MutableLibraryScanner::default()),
            Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
            Arc::new(EmptySearchMetadataGateway),
        );
        set_test_app_permissions(&app, &user.id, user.authorization.app)
            .await
            .expect("persist fixture administrator permissions");
        app.reconcile_default_library_roots()
            .await
            .expect("reconcile movie root");
        (app, user, titles)
    }
}

/// A movie title with no folder, for claim tests.
#[cfg(unix)]
async fn folderless_movie_title(app: &AppUseCase, user: &User, name: &str) -> Title {
    app.add_title(
        user,
        NewTitle {
            name: name.into(),
            facet: MediaFacet::Movie,
            monitored: true,
            external_ids: vec![ExternalId {
                source: "tvdb".into(),
                kind: None,
                value: "778899".into(),
            }],
            ..Default::default()
        },
    )
    .await
    .expect("create movie title")
}

/// Run `work` with `link` as the scan candidate's linked folder, and check
/// that the link is left exactly as it was, whatever `work` returned.
#[cfg(unix)]
async fn leaves_the_link<T>(
    fixture: &LinkedLibraryFixture,
    link: &Path,
    target: &Path,
    work: impl std::future::Future<Output = T>,
) -> T {
    let root_before = fixture.root_entries();
    let outside_before = fixture.outside_tree();
    let (output, adopted) = crate::library::linked_adoption::adopting(
        vec![crate::library::linked_adoption::LinkedFolder::unresolved(
            link.to_path_buf(),
        )],
        &Default::default(),
        work,
    )
    .await;
    assert!(!adopted.converted);
    assert_eq!(std::fs::read_link(link).unwrap(), target);
    assert_eq!(fixture.root_entries(), root_before);
    assert_eq!(fixture.outside_tree(), outside_before);
    output
}

/// A claim whose folder write fails leaves the linked folder a link.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_folder_stays_a_link_when_the_claim_write_fails() {
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let (app, user, titles) = fixture.app_with_titles().await;
    let mut title = folderless_movie_title(&app, &user, "Example Film Alpha").await;
    titles
        .fail_folder_path_writes_for(&title.id, "injected folder write failure")
        .await;

    let result = leaves_the_link(
        &fixture,
        &link,
        &target,
        crate::folder_ownership::claim_title_folder_for_scan_if_missing(&app, &mut title, &link),
    )
    .await;

    let error = result.expect_err("the claim write fails");
    assert!(
        matches!(&error, AppError::Repository(message) if message == "injected folder write failure"),
        "{error:?}"
    );
    assert_eq!(title.folder_path, None);
}

/// A reclaim whose folder write fails leaves the linked folder a link.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_folder_stays_a_link_when_the_reclaim_write_fails() {
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let (app, user, titles) = fixture.app_with_titles().await;
    let mut title = folderless_movie_title(&app, &user, "Example Film Alpha").await;
    let stale = fixture.root.join("Stale Folder");
    titles
        .set_folder_path(&title.id, stale.to_string_lossy().as_ref())
        .await
        .unwrap();
    title.folder_path = Some(stale.to_string_lossy().into_owned());
    titles
        .fail_folder_path_writes_for(&title.id, "injected folder write failure")
        .await;

    let result = leaves_the_link(
        &fixture,
        &link,
        &target,
        crate::folder_ownership::reclaim_stale_title_folder(&app, &mut title, &link),
    )
    .await;

    let error = result.expect_err("the reclaim write fails");
    assert!(
        matches!(&error, AppError::Repository(message) if message == "injected folder write failure"),
        "{error:?}"
    );
}

/// A reclaim that loses its folder to another writer after its checks leaves
/// the linked folder a link.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_folder_stays_a_link_when_the_reclaim_write_is_lost() {
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let (app, user, titles) = fixture.app_with_titles().await;
    let mut title = folderless_movie_title(&app, &user, "Example Film Alpha").await;
    let stale = fixture.root.join("Stale Folder");
    titles
        .set_folder_path(&title.id, stale.to_string_lossy().as_ref())
        .await
        .unwrap();
    title.folder_path = Some(stale.to_string_lossy().into_owned());
    titles
        .lose_folder_claim
        .store(true, std::sync::atomic::Ordering::SeqCst);

    let reclaimed = leaves_the_link(
        &fixture,
        &link,
        &target,
        crate::folder_ownership::reclaim_stale_title_folder(&app, &mut title, &link),
    )
    .await
    .expect("a lost write is not an error");

    assert!(!reclaimed);
}

/// A title the scan would create that turns out to exist already, recording
/// a folder elsewhere, does not take the linked folder: it stays a link.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_folder_stays_a_link_when_the_created_title_already_existed() {
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let (app, user, titles) = fixture.app_with_titles().await;
    let existing = folderless_movie_title(&app, &user, "Example Film Alpha").await;
    let elsewhere = fixture.root.join("Example Film Alpha (Elsewhere)");
    titles
        .set_folder_path(&existing.id, elsewhere.to_string_lossy().as_ref())
        .await
        .unwrap();

    let created = leaves_the_link(
        &fixture,
        &link,
        &target,
        crate::library::workflow::create_title_without_hydration_for_library_scan(
            &app,
            &user,
            &existing.library_id,
            fixture.root.to_string_lossy().as_ref(),
            NewTitle {
                name: "Example Film Alpha".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                external_ids: existing.external_ids.clone(),
                ..Default::default()
            },
        ),
    )
    .await
    .expect("the existing title is reused");

    assert!(created.reused_existing);
    assert_eq!(created.title.id, existing.id);
}

/// A title the scan would create whose write fails leaves the linked folder
/// a link.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_folder_stays_a_link_when_the_title_write_fails() {
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let (app, user, titles) = fixture.app_with_titles().await;
    let library_id = folderless_movie_title(&app, &user, "Owned Film")
        .await
        .library_id;
    titles
        .fail_create_or_get_existing("injected title write failure")
        .await;

    let result = leaves_the_link(
        &fixture,
        &link,
        &target,
        crate::library::workflow::create_title_without_hydration_for_library_scan(
            &app,
            &user,
            &library_id,
            fixture.root.to_string_lossy().as_ref(),
            NewTitle {
                name: "Example Film Alpha".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        ),
    )
    .await;

    let error = result.expect_err("the title write fails");
    assert!(
        matches!(&error, AppError::Repository(message) if message == "injected title write failure"),
        "{error:?}"
    );
}

/// A candidate with two linked folders, the second refused, converts
/// neither: the check stops before anything is kept for conversion.
#[cfg(unix)]
#[tokio::test]
async fn a_refusal_partway_through_a_candidate_s_linked_folders_converts_none() {
    let fixture = LinkedLibraryFixture::new();
    let (app, _, _) = fixture.app().await;
    let (first, first_target) = fixture.linked_film();
    std::fs::create_dir_all(fixture.root.join("Neighbour Film (2021)")).unwrap();
    let second = fixture.root.join("Example Film Beta (2026)");
    std::os::unix::fs::symlink(fixture.root.join("Neighbour Film (2021)"), &second).unwrap();
    let root_before = fixture.root_entries();
    let outside_before = fixture.outside_tree();

    let (result, adopted) = crate::library::linked_adoption::adopting(
        vec![
            crate::library::linked_adoption::LinkedFolder::unresolved(first.clone()),
            crate::library::linked_adoption::LinkedFolder::unresolved(second.clone()),
        ],
        &Default::default(),
        async {
            let refused = crate::library::linked_adoption::adopt_pending(&app, None).await;
            // Even a conversion asked for after the refusal has nothing to do.
            crate::library::linked_adoption::convert_adopted(None)
                .await
                .expect("nothing to convert");
            refused
        },
    )
    .await;

    assert_eq!(
        result
            .expect_err("the second folder is refused")
            .validation_reason(),
        Some(crate::LinkedFolderReason::TargetInLibrary.code())
    );
    assert!(!adopted.converted);
    assert_eq!(std::fs::read_link(&first).unwrap(), first_target);
    assert_eq!(
        std::fs::read_link(&second).unwrap(),
        fixture.root.join("Neighbour Film (2021)")
    );
    assert_eq!(fixture.root_entries(), root_before);
    assert_eq!(fixture.outside_tree(), outside_before);
}

#[cfg(unix)]
#[tokio::test]
async fn a_linked_folder_whose_name_is_too_long_to_convert_is_left_as_it_is() {
    let fixture = LinkedLibraryFixture::new();
    let (app, _, _) = fixture.app().await;
    let target = fixture.outside.join("store/Example Film Alpha (2026)");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("Example.Film.Alpha.2026.mkv"), b"film").unwrap();
    let link = fixture.root.join("F".repeat(240));
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let root_before = fixture.root_entries();

    let error = adopt_linked(&app, &link)
        .await
        .expect_err("the conversion is refused");

    assert_eq!(
        error.validation_reason(),
        Some(crate::LinkedFolderReason::ConversionFailed.code())
    );
    assert_eq!(std::fs::read_link(&link).unwrap(), target);
    assert_eq!(fixture.root_entries(), root_before);
}

/// A background refresh does not try again a conversion it recorded as
/// refused while the link still leads where it did, and tries again once
/// the link leads somewhere else.
#[cfg(unix)]
#[tokio::test]
async fn a_refresh_retries_a_recorded_linked_folder_refusal_only_after_a_retarget() {
    let fixture = LinkedLibraryFixture::new();
    let (app, user, unmatched_items) = fixture.app().await;
    let recorded = fixture.outside.join("Owned Film (2020)");
    std::fs::create_dir_all(&recorded).unwrap();
    std::fs::write(recorded.join("Example.Film.Alpha.2026.1080p.mkv"), b"owned").unwrap();
    create_movie_title_with_folder(&app, &user, "Owned Film", &recorded).await;
    let link = fixture.root.join("Example Film Alpha (2026)");
    std::os::unix::fs::symlink(&recorded, &link).unwrap();

    app.background_library_refresh_with_tracking(&user, MediaFacet::Movie, "refresh-one")
        .await
        .expect("first refresh");
    let first = unmatched_items.items().await;
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(first[0].status, PendingImportStatus::Ignored);
    assert_eq!(
        first[0].reason_code.code(),
        crate::LinkedFolderReason::TargetInTitleFolder.code()
    );
    assert!(first[0].linked_target.is_some(), "{first:?}");

    let summary = app
        .background_library_refresh_with_tracking(&user, MediaFacet::Movie, "refresh-two")
        .await
        .expect("second refresh");
    assert_eq!(std::fs::read_link(&link).unwrap(), recorded);
    assert_eq!(unmatched_items.items().await, first);
    assert!(summary.skipped >= 1, "{summary:?}");

    let elsewhere = fixture.outside.join("store/Example Film Alpha (2026)");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("Example.Film.Alpha.2026.1080p.mkv"), b"film").unwrap();
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &link).unwrap();

    app.background_library_refresh_with_tracking(&user, MediaFacet::Movie, "refresh-three")
        .await
        .expect("third refresh");

    assert!(
        std::fs::symlink_metadata(&link).unwrap().is_dir(),
        "the retargeted link is converted"
    );
    assert_eq!(
        std::fs::read_link(link.join("Example.Film.Alpha.2026.1080p.mkv")).unwrap(),
        elsewhere.join("Example.Film.Alpha.2026.1080p.mkv")
    );
    let after = unmatched_items.items().await;
    assert!(after.is_empty(), "{after:?}");
}

#[cfg(unix)]
#[tokio::test]
async fn movie_full_scan_records_a_refused_linked_title_folder_under_its_code() {
    let fixture = LinkedLibraryFixture::new();
    let (app, user, unmatched_items) = fixture.app().await;
    let recorded = fixture.outside.join("Owned Film (2020)");
    std::fs::create_dir_all(&recorded).unwrap();
    std::fs::write(recorded.join("Example.Film.Alpha.2026.1080p.mkv"), b"owned").unwrap();
    create_movie_title_with_folder(&app, &user, "Owned Film", &recorded).await;
    let link = fixture.root.join("Example Film Alpha (2026)");
    std::os::unix::fs::symlink(&recorded, &link).unwrap();
    let before = fixture.outside_tree();

    let summary = app
        .scan_library(&user, MediaFacet::Movie)
        .await
        .expect("scan movie library");

    // A refused conversion is an ignored item under its code, as for series.
    assert_eq!(summary.unmatched, 0);
    assert!(summary.skipped >= 1, "{summary:?}");
    let unmatched = unmatched_items.items().await;
    assert_eq!(unmatched.len(), 1, "{unmatched:?}");
    assert_eq!(unmatched[0].status, PendingImportStatus::Ignored);
    assert_eq!(
        unmatched[0].reason_code.code(),
        crate::LinkedFolderReason::TargetInTitleFolder.code()
    );
    assert_eq!(std::fs::read_link(&link).unwrap(), recorded);
    assert_eq!(fixture.outside_tree(), before);
    let titles = app
        .services
        .catalog
        .titles
        .list(Some(MediaFacet::Movie), None)
        .await
        .expect("list titles");
    assert_eq!(
        titles
            .iter()
            .map(|title| title.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Owned Film"]
    );
}

/// A series whose linked season folder leads into another recorded series'
/// folder is recorded as a movie's would be: an ignored item under its code.
#[cfg(unix)]
#[tokio::test]
async fn series_full_scan_records_a_refused_linked_season_folder_under_its_code() {
    let root_dir = tempfile::tempdir().expect("library tempdir");
    let outside_dir = tempfile::tempdir().expect("outside tempdir");
    let root = std::fs::canonicalize(root_dir.path()).unwrap();
    let outside = std::fs::canonicalize(outside_dir.path()).unwrap();
    let show = root.join("Fixture Show");
    std::fs::create_dir_all(show.join("Season 01")).unwrap();
    std::fs::write(show.join("Season 01/Fixture.Show.S01E01.mkv"), b"one").unwrap();
    let other = outside.join("Other Show");
    std::fs::create_dir_all(other.join("Season 02")).unwrap();
    std::fs::write(other.join("Season 02/Other.Show.S02E01.mkv"), b"two").unwrap();
    std::os::unix::fs::symlink(other.join("Season 02"), show.join("Season 02")).unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            root.to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    for (name, folder) in [("Other Show", Some(&other)), ("Fixture Show", None)] {
        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: name.into(),
                    facet: MediaFacet::Series,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create series title");
        if let Some(folder) = folder {
            app.services
                .catalog
                .titles
                .set_folder_path(&title.id, folder.to_string_lossy().as_ref())
                .await
                .expect("set series folder path");
        }
    }

    let summary = app
        .scan_library(&user, MediaFacet::Series)
        .await
        .expect("scan series library");

    assert_eq!(summary.unmatched, 0, "{:?}", unmatched_items.items().await);
    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0].status, PendingImportStatus::Ignored);
    assert_eq!(
        items[0].reason_code.code(),
        crate::LinkedFolderReason::TargetInTitleFolder.code()
    );
    assert_eq!(
        std::fs::read_link(show.join("Season 02")).unwrap(),
        other.join("Season 02")
    );
}

#[cfg(unix)]
#[tokio::test]
async fn series_full_scan_converts_a_linked_season_folder_of_a_real_title_folder() {
    let root_dir = tempfile::tempdir().expect("library tempdir");
    let outside_dir = tempfile::tempdir().expect("outside tempdir");
    let root = std::fs::canonicalize(root_dir.path()).unwrap();
    let outside = std::fs::canonicalize(outside_dir.path()).unwrap();
    let show = root.join("Fixture Show");
    std::fs::create_dir_all(show.join("Season 01")).unwrap();
    std::fs::write(show.join("Season 01/Fixture.Show.S01E01.mkv"), b"one").unwrap();
    let season = outside.join("Fixture Show Season 02");
    std::fs::create_dir_all(&season).unwrap();
    std::fs::write(season.join("Fixture.Show.S02E01.mkv"), b"two").unwrap();
    std::os::unix::fs::symlink(&season, show.join("Season 02")).unwrap();

    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            root.to_string_lossy().as_ref(),
        )
        .await;
    let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
    let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        unmatched_items.clone(),
        Arc::new(EmptySearchMetadataGateway),
    );
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Fixture Show".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create series title");

    let summary = app
        .scan_library(&user, MediaFacet::Series)
        .await
        .expect("scan series library");

    assert_eq!(summary.unmatched, 0, "{:?}", unmatched_items.items().await);
    let linked_season = show.join("Season 02");
    assert!(std::fs::symlink_metadata(&linked_season).unwrap().is_dir());
    assert_eq!(
        std::fs::read_link(linked_season.join("Fixture.Show.S02E01.mkv")).unwrap(),
        season.join("Fixture.Show.S02E01.mkv")
    );
    assert_eq!(
        std::fs::read(season.join("Fixture.Show.S02E01.mkv")).unwrap(),
        b"two"
    );
    assert_eq!(
        std::fs::read(show.join("Season 01/Fixture.Show.S01E01.mkv")).unwrap(),
        b"one"
    );
    let claimed = app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    assert_eq!(
        claimed.folder_path.as_deref(),
        Some(show.to_string_lossy().as_ref())
    );
}

/// A scanner that walks the real folders, following links as the
/// filesystem scanner does, and says which listed folders were links. Its
/// walks with metrics decide files by name, as the filesystem scanner's do.
#[cfg(unix)]
#[derive(Default)]
struct WalkingLibraryScanner;

#[cfg(unix)]
impl WalkingLibraryScanner {
    fn walk(root: &str) -> AppResult<LibraryDirectoryScanResult> {
        Self::walk_as(root, false)
    }

    fn walk_as(root: &str, by_name: bool) -> AppResult<LibraryDirectoryScanResult> {
        let mut linked = crate::filesystem_walk::LinkedSubdirs::default();
        let mut paths = Vec::new();
        let walker = crate::filesystem_walk::FilesystemWalker::new().supported_video_files_only();
        let walker = if by_name {
            walker.decide_files_by_name()
        } else {
            walker
        };
        walker.walk_with(Path::new(root), |walked| {
            linked.note(&walked);
            paths.extend(walked.files.iter().cloned());
            Ok(true)
        })?;
        paths.sort();
        let paths = paths.iter().map(PathBuf::as_path).collect::<Vec<_>>();
        Ok(LibraryDirectoryScanResult {
            files: build_test_library_files(&paths),
            linked_folders: linked.into_outermost(),
            ..Default::default()
        })
    }
}

#[cfg(unix)]
#[async_trait]
impl LibraryScanner for WalkingLibraryScanner {
    async fn scan_library(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        Ok(Self::walk(root)?.files)
    }

    async fn scan_library_with_metrics(&self, root: &str) -> AppResult<LibraryDirectoryScanResult> {
        Self::walk_as(root, true)
    }

    async fn scan_directory_with_metrics(
        &self,
        root: &str,
    ) -> AppResult<LibraryDirectoryScanResult> {
        Self::walk_as(root, true)
    }

    async fn scan_library_batched(
        &self,
        root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let files = Self::walk(root)?.files;
        let (tx, rx) = tokio::sync::mpsc::channel(1);
        tx.send(Ok(files))
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        Ok(rx)
    }

    async fn scan_directory_batched(
        &self,
        root: &str,
        batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        self.scan_library_batched(root, batch_size).await
    }
}

/// `app` walking the real folders, with in-memory media rows and an
/// analyzer that reads every file as valid.
#[cfg(unix)]
fn walking(app: AppUseCase) -> AppUseCase {
    app.with_test_overrides(|services| {
        services
            .with_library_scanner(Arc::new(WalkingLibraryScanner))
            .with_media_files(Arc::new(MockMediaFileRepo::default()))
            .with_media_analyzer(Arc::new(CountingValidMediaAnalyzer::default()))
    })
}

/// A series library root and a folder outside it.
#[cfg(unix)]
struct LinkedSeriesFixture {
    _dirs: (tempfile::TempDir, tempfile::TempDir),
    root: PathBuf,
    outside: PathBuf,
    app: AppUseCase,
    user: User,
    unmatched_items: Arc<TrackingLibraryScanUnmatchedItemRepo>,
}

#[cfg(unix)]
impl LinkedSeriesFixture {
    async fn new() -> Self {
        let root_dir = tempfile::tempdir().expect("library tempdir");
        let outside_dir = tempfile::tempdir().expect("outside tempdir");
        let root = std::fs::canonicalize(root_dir.path()).unwrap();
        let outside = std::fs::canonicalize(outside_dir.path()).unwrap();
        let settings = Arc::new(StoredSettingsRepo::default());
        settings
            .set_value(
                SETTINGS_SCOPE_MEDIA,
                "series.path",
                root.to_string_lossy().as_ref(),
            )
            .await;
        let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
        let (app, user) = bootstrap_with_scan_unmatched_and_metadata_tracking(
            settings,
            Arc::new(MutableLibraryScanner::default()),
            unmatched_items.clone(),
            Arc::new(EmptySearchMetadataGateway),
        );
        app.reconcile_default_library_roots()
            .await
            .expect("reconcile series root");
        Self {
            _dirs: (root_dir, outside_dir),
            root,
            outside,
            app: walking(app),
            user,
            unmatched_items,
        }
    }

    /// `Fixture Show` with a real `Season 01` in the library and `Season 02`
    /// kept outside it, linked in.
    fn show_with_linked_season(&self) -> (PathBuf, PathBuf) {
        let show = self.root.join("Fixture Show");
        std::fs::create_dir_all(show.join("Season 01")).unwrap();
        std::fs::write(show.join("Season 01/Fixture.Show.S01E01.mkv"), b"one").unwrap();
        let season = self.outside.join("Fixture Show Season 02");
        std::fs::create_dir_all(&season).unwrap();
        std::fs::write(season.join("Fixture.Show.S02E01.mkv"), b"two").unwrap();
        std::os::unix::fs::symlink(&season, show.join("Season 02")).unwrap();
        (show, season)
    }
}

/// What a linked folder's target holds, never followed: each entry's path
/// below `folder` and its bytes or link.
#[cfg(unix)]
fn tree_below(folder: &Path) -> Vec<(PathBuf, String)> {
    let mut entries = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            let kind = std::fs::symlink_metadata(&path).unwrap().file_type();
            let described = if kind.is_symlink() {
                format!("link {}", std::fs::read_link(&path).unwrap().display())
            } else if kind.is_dir() {
                pending.push(path.clone());
                "folder".to_owned()
            } else {
                format!("file {:?}", std::fs::read(&path).unwrap())
            };
            entries.push((path.strip_prefix(folder).unwrap().to_path_buf(), described));
        }
    }
    entries.sort();
    entries
}

/// The media rows of `title_id`, by path.
#[cfg(unix)]
async fn tracked_paths(app: &AppUseCase, title_id: &str) -> Vec<String> {
    let mut paths = app
        .services
        .library
        .media_files
        .list_media_files_for_title(title_id)
        .await
        .expect("list media files")
        .into_iter()
        .map(|file| file.file_path)
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

/// A movie scan of its own converts the linked folder its title records
/// before reading through it, and an import into it afterwards is placed.
#[cfg(unix)]
#[tokio::test]
async fn a_title_scan_converts_the_linked_movie_folder_its_title_records() {
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let incoming = fixture.outside.join("incoming");
    std::fs::create_dir_all(&incoming).unwrap();
    std::fs::write(
        incoming.join("Example.Film.Alpha.2026.2160p.mkv"),
        b"upgrade",
    )
    .unwrap();
    let target_before = tree_below(&target);
    let (app, user, unmatched_items) = fixture.app().await;
    let app = walking(app);
    app.install_disk_volumes().await;
    let title = create_movie_title_with_folder(&app, &user, "Example Film Alpha", &link).await;
    let upgrade = link.join("Example.Film.Alpha.2026.2160p.mkv");
    // Behind the link, an import is refused before it writes.
    crate::disk::Disk::process()
        .place(
            incoming.join("Example.Film.Alpha.2026.2160p.mkv"),
            upgrade.clone(),
            crate::disk::placement::library_rename(),
        )
        .await
        .expect_err("behind the link");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan the title");

    assert!(std::fs::symlink_metadata(&link).unwrap().is_dir());
    let film = link.join("Example.Film.Alpha.2026.1080p.mkv");
    assert_eq!(
        std::fs::read_link(&film).unwrap(),
        target.join("Example.Film.Alpha.2026.1080p.mkv")
    );
    assert_eq!(tree_below(&target), target_before);
    assert_eq!(
        tracked_paths(&app, &title.id).await,
        vec![film.to_string_lossy().into_owned()]
    );
    assert!(unmatched_items.items().await.is_empty());

    crate::disk::Disk::process()
        .place(
            incoming.join("Example.Film.Alpha.2026.2160p.mkv"),
            upgrade.clone(),
            crate::disk::placement::library_rename(),
        )
        .await
        .expect("an import into the converted folder");
    assert_eq!(std::fs::read(&upgrade).unwrap(), b"upgrade");
    assert_eq!(tree_below(&target), target_before);
}

/// A series scan of its own converts the linked folder its title records.
#[cfg(unix)]
#[tokio::test]
async fn a_title_scan_converts_the_linked_series_folder_its_title_records() {
    let fixture = LinkedSeriesFixture::new().await;
    let target = fixture.outside.join("store/Fixture Show");
    std::fs::create_dir_all(target.join("Season 01")).unwrap();
    std::fs::write(target.join("Season 01/Fixture.Show.S01E01.mkv"), b"one").unwrap();
    let show = fixture.root.join("Fixture Show");
    std::os::unix::fs::symlink(&target, &show).unwrap();
    let target_before = tree_below(&target);
    fixture.app.install_disk_volumes().await;
    let title =
        create_series_title_owning(&fixture.app, &fixture.user, "Fixture Show", &show).await;

    fixture
        .app
        .scan_title_library(&fixture.user, &title.id)
        .await
        .expect("scan the title");

    assert!(std::fs::symlink_metadata(&show).unwrap().is_dir());
    assert!(
        std::fs::symlink_metadata(show.join("Season 01"))
            .unwrap()
            .is_dir()
    );
    assert_eq!(
        std::fs::read_link(show.join("Season 01/Fixture.Show.S01E01.mkv")).unwrap(),
        target.join("Season 01/Fixture.Show.S01E01.mkv")
    );
    assert_eq!(tree_below(&target), target_before);
    for path in tracked_paths(&fixture.app, &title.id).await {
        assert!(Path::new(&path).starts_with(&show), "{path}");
    }
    let refusals = fixture
        .unmatched_items
        .items()
        .await
        .into_iter()
        .filter(|item| {
            matches!(
                item.reason_code.known(),
                Some(crate::PendingImportReason::LinkedFolder(_))
            )
        })
        .collect::<Vec<_>>();
    assert!(refusals.is_empty(), "{refusals:?}");

    let incoming = fixture.outside.join("incoming");
    std::fs::create_dir_all(&incoming).unwrap();
    std::fs::write(incoming.join("Fixture.Show.S01E02.mkv"), b"two").unwrap();
    crate::disk::Disk::process()
        .place(
            incoming.join("Fixture.Show.S01E02.mkv"),
            show.join("Season 01/Fixture.Show.S01E02.mkv"),
            crate::disk::placement::library_rename(),
        )
        .await
        .expect("an import into the converted folder");
    assert_eq!(tree_below(&target), target_before);
}

/// A title scan whose conversion is refused records the refusal, leaves the
/// link, and scans the title through it.
#[cfg(unix)]
#[tokio::test]
async fn a_title_scan_records_a_refused_linked_folder_and_leaves_the_link() {
    let fixture = LinkedLibraryFixture::new();
    let (app, user, unmatched_items) = fixture.app().await;
    let app = walking(app);
    let neighbour = fixture.root.join("Neighbour Film (2021)");
    std::fs::create_dir_all(&neighbour).unwrap();
    std::fs::write(neighbour.join("Example.Film.Alpha.2026.1080p.mkv"), b"n").unwrap();
    let link = fixture.root.join("Example Film Alpha (2026)");
    std::os::unix::fs::symlink(&neighbour, &link).unwrap();
    let title = create_movie_title_with_folder(&app, &user, "Example Film Alpha", &link).await;

    app.scan_title_library(&user, &title.id)
        .await
        .expect("scan the title");

    assert_eq!(std::fs::read_link(&link).unwrap(), neighbour);
    assert_eq!(
        std::fs::read(neighbour.join("Example.Film.Alpha.2026.1080p.mkv")).unwrap(),
        b"n"
    );
    let items = unmatched_items.items().await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0].status, PendingImportStatus::Ignored);
    assert_eq!(
        items[0].reason_code.code(),
        crate::LinkedFolderReason::TargetInLibrary.code()
    );
    assert_eq!(
        tracked_paths(&app, &title.id).await,
        vec![
            link.join("Example.Film.Alpha.2026.1080p.mkv")
                .to_string_lossy()
                .into_owned()
        ]
    );
}

/// Mark a series title's metadata current, with one episode, as a refresh
/// requires before it probes the title.
#[cfg(unix)]
async fn ready_for_refresh(app: &AppUseCase, title_id: &str) {
    app.services
        .catalog
        .titles
        .update_title_hydrated_metadata(
            title_id,
            crate::TitleMetadataUpdate {
                metadata_language: Some(app.metadata_language().await),
                metadata_fetched_at: Some(Utc::now().to_rfc3339()),
                ..Default::default()
            },
        )
        .await
        .expect("mark series metadata current");
    app.services
        .catalog
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title_id.to_string(),
            collection_id: None,
            episode_type: EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Episode 1".to_string()),
            air_date: Some("2024-01-01".to_string()),
            duration_seconds: Some(1_800),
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
            created_at: Utc::now(),
        })
        .await
        .expect("create episode");
}

/// Which pass meets a linked season folder in a series folder its title
/// owns.
#[cfg(unix)]
#[derive(Clone, Copy, Debug)]
enum OwnedSeasonScan {
    Title,
    Full,
    Refresh,
}

/// A linked season folder in a real series folder its title records is
/// converted by every scan that walks the title.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_season_folder_of_an_owned_series_folder_is_converted() {
    for scan in [
        OwnedSeasonScan::Title,
        OwnedSeasonScan::Full,
        OwnedSeasonScan::Refresh,
    ] {
        let fixture = LinkedSeriesFixture::new().await;
        let (show, season) = fixture.show_with_linked_season();
        let season_before = tree_below(&season);
        let title =
            create_series_title_owning(&fixture.app, &fixture.user, "Fixture Show", &show).await;

        match scan {
            OwnedSeasonScan::Title => {
                fixture
                    .app
                    .scan_title_library(&fixture.user, &title.id)
                    .await
                    .expect("scan the title");
            }
            OwnedSeasonScan::Full => {
                fixture
                    .app
                    .scan_library(&fixture.user, MediaFacet::Series)
                    .await
                    .expect("scan series library");
            }
            OwnedSeasonScan::Refresh => {
                // A refresh probes only titles whose metadata is current.
                ready_for_refresh(&fixture.app, &title.id).await;
                fixture
                    .app
                    .background_library_refresh_with_tracking(
                        &fixture.user,
                        MediaFacet::Series,
                        "refresh",
                    )
                    .await
                    .expect("refresh series library");
            }
        }

        let linked_season = show.join("Season 02");
        assert!(
            std::fs::symlink_metadata(&linked_season).unwrap().is_dir(),
            "{scan:?}: the season folder is converted"
        );
        assert_eq!(
            std::fs::read_link(linked_season.join("Fixture.Show.S02E01.mkv")).unwrap(),
            season.join("Fixture.Show.S02E01.mkv"),
            "{scan:?}"
        );
        assert_eq!(tree_below(&season), season_before, "{scan:?}");
        assert_eq!(
            std::fs::read(show.join("Season 01/Fixture.Show.S01E01.mkv")).unwrap(),
            b"one",
            "{scan:?}"
        );
        let items = fixture.unmatched_items.items().await;
        assert!(
            items.iter().all(|item| {
                !matches!(
                    item.reason_code.known(),
                    Some(crate::PendingImportReason::LinkedFolder(_))
                )
            }),
            "{scan:?}: {items:?}"
        );
    }
}

/// A title scan reads a real title folder once without following it, as it
/// read it once following it before, and reads a linked one through the
/// link once more, before converting it.
#[cfg(unix)]
#[tokio::test]
async fn a_title_scan_follows_its_title_folder_only_when_it_is_a_link() {
    use crate::library::discovery::boundary_probes_for;
    let fixture = LinkedSeriesFixture::new().await;
    let real = fixture.root.join("Real Show");
    std::fs::create_dir_all(real.join("Season 01")).unwrap();
    std::fs::write(real.join("Season 01/Real.Show.S01E01.mkv"), b"one").unwrap();
    let target = fixture.outside.join("store/Linked Show");
    std::fs::create_dir_all(target.join("Season 01")).unwrap();
    std::fs::write(target.join("Season 01/Linked.Show.S01E01.mkv"), b"one").unwrap();
    let linked = fixture.root.join("Linked Show");
    std::os::unix::fs::symlink(&target, &linked).unwrap();
    let real_title =
        create_series_title_owning(&fixture.app, &fixture.user, "Real Show", &real).await;
    let linked_title =
        create_series_title_owning(&fixture.app, &fixture.user, "Linked Show", &linked).await;

    for title in [&real_title, &linked_title] {
        fixture
            .app
            .scan_title_library(&fixture.user, &title.id)
            .await
            .expect("scan the title");
    }

    // [lstat, open, read_dir, canonicalize, follow]
    let real_probes = boundary_probes_for(&real);
    assert_eq!(real_probes[4], 0, "{real_probes:?}");
    assert!(real_probes[0] >= 1, "{real_probes:?}");
    assert_eq!(real_probes[1..4], [0, 0, 0], "{real_probes:?}");
    let linked_probes = boundary_probes_for(&linked);
    assert_eq!(linked_probes[4], 1, "{linked_probes:?}");
    assert_eq!(linked_probes[0], real_probes[0], "{linked_probes:?}");
    assert!(std::fs::symlink_metadata(&linked).unwrap().is_dir());
}

/// Two scans over the same linked folder convert it once, and the one that
/// finds the work done or under way records nothing.
#[cfg(unix)]
#[tokio::test]
async fn overlapping_scans_convert_a_linked_folder_once_and_record_no_refusal() {
    // A scan while another conversion of the folder is under way leaves it.
    let fixture = LinkedLibraryFixture::new();
    let (link, target) = fixture.linked_film();
    let (app, user, unmatched_items) = fixture.app().await;
    let app = walking(app);
    let title = create_movie_title_with_folder(&app, &user, "Example Film Alpha", &link).await;
    {
        let _converting = crate::library::linked_adoption::hold_converting_for_test(&link);
        app.scan_title_library(&user, &title.id)
            .await
            .expect("scan while converting");
        assert_eq!(std::fs::read_link(&link).unwrap(), target);
        assert!(unmatched_items.items().await.is_empty());
    }

    // A conversion checked before another scan converted the folder finds
    // it done and does nothing.
    let (result, adopted) = crate::library::linked_adoption::adopting(
        vec![crate::library::linked_adoption::LinkedFolder::unresolved(
            link.clone(),
        )],
        &Default::default(),
        async {
            crate::library::linked_adoption::adopt_pending(&app, None).await?;
            app.scan_title_library(&user, &title.id).await?;
            assert!(std::fs::symlink_metadata(&link).unwrap().is_dir());
            crate::library::linked_adoption::convert_adopted(None).await
        },
    )
    .await;
    result.expect("the stale conversion is a quiet no-op");
    assert!(!adopted.converted);
    assert!(adopted.refused.is_none(), "{:?}", adopted.refused);
    assert_eq!(
        std::fs::read_link(link.join("Example.Film.Alpha.2026.1080p.mkv")).unwrap(),
        target.join("Example.Film.Alpha.2026.1080p.mkv")
    );
    assert!(unmatched_items.items().await.is_empty());
}

/// `Fixture Show/Season 01` with a real episode file and two links to files
/// gone from a folder still holding others, on a series root whose listings
/// show links as regular files.
#[cfg(unix)]
struct SharedDeadLinks {
    fixture: LinkedSeriesFixture,
    show: PathBuf,
    tracked: PathBuf,
    untracked: PathBuf,
    reads: crate::disk::test_support::RootReads,
}

#[cfg(unix)]
impl SharedDeadLinks {
    async fn new() -> Self {
        let fixture = LinkedSeriesFixture::new().await;
        let show = fixture.root.join("Fixture Show");
        let season = show.join("Season 01");
        std::fs::create_dir_all(&season).unwrap();
        std::fs::write(season.join("Fixture.Show.S01E01.mkv"), b"one").unwrap();
        let seeding = fixture.outside.join("Seeding");
        std::fs::create_dir_all(&seeding).unwrap();
        std::fs::write(seeding.join("Other.Release.mkv"), b"other").unwrap();
        let tracked = season.join("Fixture.Show.S01E02.mkv");
        std::os::unix::fs::symlink(seeding.join("Fixture.Show.S01E02.mkv"), &tracked).unwrap();
        let untracked = season.join("Fixture.Show.S01E03.mkv");
        std::os::unix::fs::symlink(seeding.join("Fixture.Show.S01E03.mkv"), &untracked).unwrap();
        fixture.app.install_disk_volumes().await;
        let reads = crate::disk::test_support::list_links_as_files(
            &crate::disk::Disk::process(),
            &fixture.root,
        )
        .expect("the series root");
        Self {
            fixture,
            show,
            tracked,
            untracked,
            reads,
        }
    }

    /// The ignored items left for files whose metadata could not be read.
    async fn unreadable_items(&self) -> Vec<String> {
        self.fixture
            .unmatched_items
            .items()
            .await
            .into_iter()
            .filter(|item| {
                item.reason_code
                    .is(crate::LibraryScanReason::SkippedFileMetadataUnreadable)
            })
            .map(|item| item.item_path)
            .collect()
    }
}

/// A title scan on such a root judges a tracked dead link as a scan on a
/// filesystem that shows links does: retired when its target is gone from
/// the volume it was seen on, kept otherwise. An untracked dead link leaves
/// nothing behind, and no listed name is read.
#[cfg(unix)]
async fn shared_series_dead_link_scan(seen: SeenOn) -> bool {
    let shared = SharedDeadLinks::new().await;
    let app = &shared.fixture.app;
    let title =
        create_series_title_owning(app, &shared.fixture.user, "Fixture Show", &shared.show).await;
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: shared.tracked.to_string_lossy().to_string(),
            size_bytes: 3,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed episode file");
    if let Some(volume) = seen_on_token(seen, &shared.fixture.outside).await {
        app.services
            .library
            .media_files
            .record_media_file_link_volumes(&[(file_id, volume)])
            .await
            .expect("seed the volume the file was seen on");
    }

    app.scan_title_library(&shared.fixture.user, &title.id)
        .await
        .expect("series title scan should succeed");

    assert!(shared.unreadable_items().await.is_empty());
    assert_eq!(shared.reads.own_kind_reads(), 0);
    for link in [&shared.tracked, &shared.untracked] {
        assert!(std::fs::symlink_metadata(link).unwrap().is_symlink());
    }
    tracked_paths(app, &title.id)
        .await
        .contains(&shared.tracked.to_string_lossy().to_string())
}

#[cfg(unix)]
#[tokio::test]
async fn a_title_scan_where_listings_hide_links_retires_a_dead_link_gone_from_its_volume() {
    assert!(!shared_series_dead_link_scan(SeenOn::ItsVolume).await);
}

#[cfg(unix)]
#[tokio::test]
async fn a_title_scan_where_listings_hide_links_keeps_a_dead_link_out_of_reach() {
    assert!(shared_series_dead_link_scan(SeenOn::AnotherVolume).await);
    assert!(shared_series_dead_link_scan(SeenOn::Never).await);
}

/// A library scan on such a root completes its file progress with dead
/// links among the files it listed.
#[cfg(unix)]
#[tokio::test]
async fn a_library_scan_where_listings_hide_links_completes_with_dead_links_listed() {
    let shared = SharedDeadLinks::new().await;
    let app = &shared.fixture.app;
    create_series_title_owning(app, &shared.fixture.user, "Fixture Show", &shared.show).await;

    let session = app
        .trigger_library_scan_by_id(
            &shared.fixture.user,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
        )
        .await
        .expect("trigger series scan");
    let completed =
        wait_for_projected_library_scan_session_matching(app, &session.session_id, |session| {
            session.status.is_terminal()
        })
        .await;

    assert!(completed.file_total_known);
    assert_eq!(completed.file_progress.total, 3);
    assert_eq!(
        completed.file_progress.completed + completed.file_progress.failed,
        completed.file_progress.total
    );
    assert!(shared.unreadable_items().await.is_empty());
}

/// A movie scan on such a root retires a tracked dead link gone from its
/// volume, leaves nothing for an untracked one, and keeps the live file.
#[cfg(unix)]
#[tokio::test]
async fn a_movie_scan_where_listings_hide_links_judges_dead_links_as_files_not_found() {
    let fixture = LinkedLibraryFixture::new();
    let (app, user, unmatched_items) = fixture.app().await;
    let app = walking(app);
    let folder = fixture.root.join("Example Film Alpha (2026)");
    std::fs::create_dir_all(&folder).unwrap();
    let live = folder.join("Example.Film.Alpha.2026.1080p.mkv");
    std::fs::write(&live, b"film").unwrap();
    let seeding = fixture.outside.join("Seeding");
    std::fs::create_dir_all(&seeding).unwrap();
    std::fs::write(seeding.join("Other.Release.mkv"), b"other").unwrap();
    let tracked = folder.join("Example.Film.Alpha.2026.2160p.mkv");
    std::os::unix::fs::symlink(seeding.join("Example.Film.Alpha.2026.2160p.mkv"), &tracked)
        .unwrap();
    let untracked = folder.join("Example.Film.Alpha.2026.720p.mkv");
    std::os::unix::fs::symlink(seeding.join("Example.Film.Alpha.2026.720p.mkv"), &untracked)
        .unwrap();
    app.install_disk_volumes().await;
    let reads = crate::disk::test_support::list_links_as_files(
        &crate::disk::Disk::process(),
        &fixture.root,
    )
    .expect("the movie root");
    let title = create_movie_title_with_folder(&app, &user, "Example Film Alpha", &folder).await;
    let file_id = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: tracked.to_string_lossy().to_string(),
            size_bytes: 3,
            quality_label: Some("2160p".to_string()),
            ..Default::default()
        })
        .await
        .expect("seed movie media file");
    let volume = seen_on_token(SeenOn::ItsVolume, &fixture.outside)
        .await
        .expect("the outside volume");
    app.services
        .library
        .media_files
        .record_media_file_link_volumes(&[(file_id, volume)])
        .await
        .expect("seed the volume the file was seen on");

    app.scan_title_library(&user, &title.id)
        .await
        .expect("movie title scan should succeed");

    assert_eq!(
        tracked_paths(&app, &title.id).await,
        vec![live.to_string_lossy().to_string()]
    );
    let unreadable = unmatched_items
        .items()
        .await
        .into_iter()
        .filter(|item| {
            item.reason_code
                .is(crate::LibraryScanReason::SkippedFileMetadataUnreadable)
        })
        .count();
    assert_eq!(unreadable, 0);
    assert_eq!(reads.own_kind_reads(), 0);
    for link in [&tracked, &untracked] {
        assert!(std::fs::symlink_metadata(link).unwrap().is_symlink());
    }
}

/// A rescan of tracked files with no volume recorded records the volume of
/// each from the scan's own read of it: it reads through links no more than
/// a rescan of the same files with their volumes recorded.
#[cfg(unix)]
#[tokio::test]
async fn a_rescan_records_the_volume_of_tracked_files_from_its_own_read() {
    let fixture = LinkedSeriesFixture::new().await;
    let show = fixture.root.join("Fixture Show");
    let season = show.join("Season 01");
    std::fs::create_dir_all(&season).unwrap();
    let files =
        ["Fixture.Show.S01E01.mkv", "Fixture.Show.S01E02.mkv"].map(|name| season.join(name));
    for file in &files {
        std::fs::write(file, b"episode").unwrap();
    }
    fixture.app.install_disk_volumes().await;
    let title =
        create_series_title_owning(&fixture.app, &fixture.user, "Fixture Show", &show).await;
    let mut ids = Vec::new();
    for file in &files {
        ids.push(
            fixture
                .app
                .services
                .library
                .media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: file.to_string_lossy().to_string(),
                    size_bytes: 7,
                    quality_label: Some("1080p".to_string()),
                    ..Default::default()
                })
                .await
                .expect("seed episode file"),
        );
    }
    let recorded = || async {
        fixture
            .app
            .services
            .library
            .media_files
            .media_file_link_volumes(&ids)
            .await
            .expect("read volumes")
    };
    assert!(recorded().await.is_empty());

    let mut followed = Vec::new();
    for _ in 0..2 {
        let reads =
            crate::disk::test_support::count_reads(&crate::disk::Disk::process(), &fixture.root)
                .expect("the series root");
        let before = reads.followed_reads();
        fixture
            .app
            .scan_title_library(&fixture.user, &title.id)
            .await
            .expect("series title scan should succeed");
        followed.push(reads.followed_reads() - before);
    }

    let volume = seen_on_token(SeenOn::ItsVolume, &fixture.root).await;
    let recorded = recorded().await;
    for id in &ids {
        assert_eq!(recorded.get(id).cloned(), volume);
    }
    assert_eq!(followed[0], followed[1], "no read for the volumes");
    // The count sees a read for a volume.
    let reads =
        crate::disk::test_support::count_reads(&crate::disk::Disk::process(), &fixture.root)
            .expect("the series root");
    let before = reads.followed_reads();
    crate::disk::Disk::process()
        .follow_with_volume(&files[0])
        .await;
    assert_eq!(reads.followed_reads(), before + 1);
}
