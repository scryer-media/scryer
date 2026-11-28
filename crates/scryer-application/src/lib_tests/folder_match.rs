//! Folder-match correction (US1): the acceptance scenarios that live below the
//! API boundary.
//!
//! Every test here works against real directories and real files, because the
//! whole point of the workflow is that catalog ownership moves and the
//! filesystem does not (FR-002, SC-001).

use super::*;
use crate::location::folder_match::{
    FolderMatchOutcome, FolderMatchOwnership, FolderMatchResolution,
};

#[derive(Default)]
struct FolderMatchAnalyzer {
    calls: AtomicUsize,
}

#[async_trait]
impl MediaAnalyzer for FolderMatchAnalyzer {
    async fn analyze_file(&self, _path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(MediaAnalysisOutcome::Valid(Box::new(MediaFileAnalysis {
            video_width: Some(1920),
            video_height: Some(1080),
            duration_seconds: Some(60),
            container_format: Some("Matroska".into()),
            ..Default::default()
        })))
    }
}

#[derive(Default)]
struct FolderMatchMetadataGateway {
    calls: AtomicUsize,
}

#[async_trait]
impl MetadataGateway for FolderMatchMetadataGateway {
    async fn search_tvdb(
        &self,
        query: &str,
        type_hint: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        EmptySearchMetadataGateway
            .search_tvdb(query, type_hint, year)
            .await
    }
    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        EmptySearchMetadataGateway
            .search_tvdb_batch(queries, language)
            .await
    }
    async fn search_tvdb_rich(
        &self,
        query: &str,
        type_hint: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        EmptySearchMetadataGateway
            .search_tvdb_rich(query, type_hint, limit, language, year)
            .await
    }
    async fn search_tvdb_multi(
        &self,
        query: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        EmptySearchMetadataGateway
            .search_tvdb_multi(query, limit, language)
            .await
    }
    async fn get_movie(&self, id: i64, language: &str) -> AppResult<MovieMetadata> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        EmptySearchMetadataGateway.get_movie(id, language).await
    }
    async fn get_metadata_bulk(
        &self,
        movies: &[i64],
        series: &[i64],
        language: &str,
    ) -> AppResult<BulkMetadataResult> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        EmptySearchMetadataGateway
            .get_metadata_bulk(movies, series, language)
            .await
    }
}

/// A scanner that answers per directory, so a title-scoped rescan sees the files
/// under the folder the title now owns and nothing else. The shared
/// `MutableLibraryScanner` returns one fixed list for every root, which cannot
/// tell "rebuilt from the new folder" apart from "never rebuilt".
#[derive(Default, Clone)]
struct FolderScopedLibraryScanner {
    files: Arc<Mutex<Vec<LibraryFile>>>,
    roots: Arc<Mutex<Vec<String>>>,
    /// `(folder, remaining_failures)`: make scans of one folder fail a bounded
    /// number of times. Bounded because the compensating transaction rescans the
    /// folders the titles are restored to, and a permanently broken scanner would
    /// only prove the restore's rescan is best-effort, not that the restore
    /// itself rebuilds anything (FR-008).
    scan_failure: Arc<Mutex<Option<(String, usize)>>>,
}

impl FolderScopedLibraryScanner {
    async fn set_files(&self, paths: &[&Path]) {
        *self.files.lock().await = build_test_library_files(paths);
    }

    /// Fail the next `times` scans that walk `folder`.
    async fn fail_scans_of(&self, folder: &Path, times: usize) {
        *self.scan_failure.lock().await = Some((folder.to_string_lossy().to_string(), times));
    }

    /// How many injected scan failures are still owed; `0` once every one the
    /// test armed has actually fired.
    async fn remaining_scan_failures(&self) -> usize {
        self.scan_failure
            .lock()
            .await
            .as_ref()
            .map(|(_, remaining)| *remaining)
            .unwrap_or_default()
    }

    async fn fail_if_armed(&self, root: &str) -> AppResult<()> {
        let mut failure = self.scan_failure.lock().await;
        let Some((folder, remaining)) = failure.as_mut() else {
            return Ok(());
        };
        if *remaining == 0 || !Path::new(root).starts_with(Path::new(folder)) {
            return Ok(());
        }
        *remaining -= 1;
        Err(AppError::Repository(format!(
            "injected scan failure for {root}"
        )))
    }

    async fn files_under(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        self.roots.lock().await.push(root.to_string());
        self.fail_if_armed(root).await?;
        let root = Path::new(root).to_path_buf();
        Ok(self
            .files
            .lock()
            .await
            .iter()
            .filter(|file| Path::new(&file.path).starts_with(&root))
            .cloned()
            .collect())
    }
}

#[async_trait]
impl LibraryScanner for FolderScopedLibraryScanner {
    async fn scan_library(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        self.files_under(root).await
    }

    async fn scan_library_batched(
        &self,
        root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let files = self.files_under(root).await?;
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tx.send(Ok(files))
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        Ok(rx)
    }

    async fn scan_directory_batched(
        &self,
        root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let files = self.files_under(root).await?;
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tx.send(Ok(files))
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        Ok(rx)
    }
}

struct FolderMatchFixture {
    app: AppUseCase,
    user: User,
    facet: MediaFacet,
    unmatched_items: Arc<TrackingLibraryScanUnmatchedItemRepo>,
    titles: Arc<MockTitleRepo>,
    media_files: Arc<MockMediaFileRepo>,
    scanner: Arc<FolderScopedLibraryScanner>,
    analyzer: Arc<FolderMatchAnalyzer>,
    metadata: Arc<FolderMatchMetadataGateway>,
    root: tempfile::TempDir,
}

impl FolderMatchFixture {
    async fn new() -> Self {
        Self::for_facet(MediaFacet::Movie).await
    }

    async fn new_series() -> Self {
        Self::for_facet(MediaFacet::Series).await
    }

    /// Assembled here rather than through `bootstrap_movie_scan_app` because the
    /// series scenario needs the series root and the atomicity scenarios need a
    /// handle on the title repository to fail one ownership commit.
    async fn for_facet(facet: MediaFacet) -> Self {
        let root = tempfile::tempdir().expect("library root tempdir");
        let settings = Arc::new(StoredSettingsRepo::default());
        let path_key = match facet {
            MediaFacet::Series => "series.path",
            MediaFacet::Anime => "anime.path",
            _ => "movies.path",
        };
        settings
            .set_value(
                SETTINGS_SCOPE_MEDIA,
                path_key,
                root.path().to_string_lossy().as_ref(),
            )
            .await;
        let unmatched_items = Arc::new(TrackingLibraryScanUnmatchedItemRepo::default());
        let metadata = Arc::new(FolderMatchMetadataGateway::default());
        let (app, user, titles) = bootstrap_with_scan_unmatched_and_metadata_tracking_and_titles(
            settings,
            Arc::new(MutableLibraryScanner::default()),
            unmatched_items.clone(),
            metadata.clone(),
        );
        app.reconcile_default_library_roots()
            .await
            .expect("reconcile library root");
        let scanner = Arc::new(FolderScopedLibraryScanner::default());
        let media_files = Arc::new(MockMediaFileRepo::default());
        let analyzer = Arc::new(FolderMatchAnalyzer::default());
        let app = app.with_test_overrides({
            let scanner = scanner.clone();
            let media_files = media_files.clone();
            let analyzer = analyzer.clone();
            move |services| {
                services
                    .with_library_scanner(scanner)
                    .with_media_files(media_files)
                    .with_media_analyzer(analyzer)
            }
        });
        Self {
            app,
            user,
            facet,
            unmatched_items,
            titles,
            media_files,
            scanner,
            analyzer,
            metadata,
            root,
        }
    }

    async fn create_title_with_folder(&self, name: &str, folder_path: &Path) -> Title {
        self.create_tagged_title_with_folder(name, folder_path, &[])
            .await
    }

    async fn create_tagged_title_with_folder(
        &self,
        name: &str,
        folder_path: &Path,
        tags: &[&str],
    ) -> Title {
        // Creation is registry-gated, so whatever user labels a case asks for
        // have to be defined before the title can be born carrying them.
        // Reserved `scryer:` entries are settings and are not gated.
        for tag in tags {
            if crate::is_reserved_title_tag(tag) {
                continue;
            }
            let _ = self
                .app
                .create_title_tag_definition(&self.user, tag, None)
                .await;
        }
        let title = self
            .app
            .add_title(
                &self.user,
                NewTitle {
                    name: name.into(),
                    facet: self.facet.clone(),
                    monitored: true,
                    tags: tags.iter().map(|tag| tag.to_string()).collect(),
                    ..Default::default()
                },
            )
            .await
            .expect("create title");
        self.app
            .services
            .catalog
            .titles
            .set_folder_path(&title.id, folder_path.to_string_lossy().as_ref())
            .await
            .expect("set title folder path");
        self.app
            .services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await
            .expect("load title")
            .expect("title exists")
    }

    /// Seed one season and `episode_numbers` episodes so a series rescan has
    /// episode records to associate the files it finds with.
    async fn seed_season_with_episodes(&self, title_id: &str, episode_numbers: &[u32]) {
        let season = self
            .app
            .services
            .catalog
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title_id.to_string(),
                collection_type: CollectionType::Season,
                collection_index: "1".to_string(),
                label: Some("Season 1".to_string()),
                ordered_path: None,
                narrative_order: Some("1".to_string()),
                first_episode_number: episode_numbers.first().map(|number| number.to_string()),
                last_episode_number: episode_numbers.last().map(|number| number.to_string()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create season");
        for number in episode_numbers {
            self.app
                .services
                .catalog
                .shows
                .create_episode(Episode {
                    layout: None,
                    id: Id::new().0,
                    title_id: title_id.to_string(),
                    collection_id: Some(season.id.clone()),
                    episode_type: EpisodeType::Standard,
                    episode_number: Some(number.to_string()),
                    season_number: Some("1".to_string()),
                    episode_label: Some(format!("S01E{number:02}")),
                    title: Some(format!("Episode {number}")),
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
    }

    fn folder(&self, name: &str) -> std::path::PathBuf {
        let folder = self.root.path().join(name);
        std::fs::create_dir_all(&folder).expect("create title folder");
        folder
    }

    fn write_media(&self, folder: &Path, file_name: &str) -> std::path::PathBuf {
        let path = folder.join(file_name);
        std::fs::write(&path, vec![7_u8; 512]).expect("write media file");
        path
    }

    async fn seed_media_row(&self, title_id: &str, path: &Path) {
        self.app
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title_id.to_string(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 512,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("seed media file row");
    }

    /// `(file_path, episode_id)` for every media row of the title, sorted by
    /// path — the shape the series scenario cares about (US1.2).
    async fn media_episode_links(&self, title_id: &str) -> Vec<(String, Option<String>)> {
        let mut rows = self
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(title_id)
            .await
            .expect("list media files")
            .into_iter()
            .map(|file| (file.file_path, file.episode_id))
            .collect::<Vec<_>>();
        rows.sort();
        rows
    }

    async fn media_paths(&self, title_id: &str) -> Vec<String> {
        let mut paths = self
            .app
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

    async fn folder_path_of(&self, title_id: &str) -> Option<String> {
        self.app
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .expect("load title")
            .expect("title exists")
            .folder_path
    }
}

#[tokio::test]
async fn nested_title_folder_match_rejects_bucket_and_preserves_files_and_associations() {
    let fixture = FolderMatchFixture::new().await;
    let original = fixture.folder("Original");
    let original_file = fixture.write_media(&original, "original.mkv");
    let title = fixture.create_title_with_folder("Example", &original).await;
    fixture.seed_media_row(&title.id, &original_file).await;
    let selected = fixture.folder("E/Example");
    fixture.write_media(&selected, "example.mkv");
    let sibling = fixture.folder("E/Echo");
    fixture.write_media(&sibling, "echo.mkv");
    let before = snapshot_tree(fixture.root.path());
    let rows = fixture.media_paths(&title.id).await;
    assert!(
        fixture
            .app
            .change_title_folder_preview(
                &fixture.user,
                &title.id,
                &fixture.root.path().join("E").to_string_lossy()
            )
            .await
            .is_err()
    );
    fixture
        .app
        .change_title_folder_preview(&fixture.user, &title.id, &selected.to_string_lossy())
        .await
        .unwrap();
    assert_eq!(snapshot_tree(fixture.root.path()), before);
    assert_eq!(fixture.media_paths(&title.id).await, rows);
}

#[tokio::test]
async fn nested_title_claim_keeps_nonempty_bucket_and_invalid_path_guards() {
    let fixture = FolderMatchFixture::new().await;
    let original = fixture.folder("Original");
    let mut title = fixture.create_title_with_folder("Example", &original).await;
    fixture
        .app
        .services
        .catalog
        .titles
        .clear_folder_path(&title.id)
        .await
        .unwrap();
    title.folder_path = None;
    let child = fixture.folder("E/Echo");
    fixture.write_media(&child, "echo.mkv");
    let plain_file = fixture.root.path().join("not-a-directory");
    std::fs::write(&plain_file, b"preserve").unwrap();
    let before = snapshot_tree(fixture.root.path());
    for path in [fixture.root.path().join("E"), plain_file] {
        assert!(
            crate::folder_ownership::claim_title_folder_if_missing(&fixture.app, &mut title, &path)
                .await
                .is_err()
        );
        assert!(title.folder_path.is_none());
        assert!(fixture.folder_path_of(&title.id).await.is_none());
    }
    assert_eq!(snapshot_tree(fixture.root.path()), before);
    assert!(fixture.media_paths(&title.id).await.is_empty());
}

#[tokio::test]
async fn nested_title_destination_guard_allows_empty_siblings_but_refuses_overlaps() {
    let fixture = FolderMatchFixture::new().await;
    let owned = fixture.folder("E/Example");
    let media = fixture.write_media(&owned, "example.mkv");
    let owner = fixture.create_title_with_folder("Example", &owned).await;
    fixture.seed_media_row(&owner.id, &media).await;
    let current = fixture.folder("Original");
    let title = fixture.create_title_with_folder("Echo", &current).await;
    let before = snapshot_tree(fixture.root.path());
    for rejected in [
        owned.clone(),
        owned.join("New"),
        fixture.root.path().join("E"),
    ] {
        assert!(
            crate::folder_ownership::ensure_folder_move_available_to_title(
                &fixture.app,
                &title,
                &rejected
            )
            .await
            .is_err()
        );
    }
    crate::folder_ownership::ensure_folder_move_available_to_title(
        &fixture.app,
        &title,
        &fixture.root.path().join("E/Echo"),
    )
    .await
    .unwrap();
    assert_eq!(snapshot_tree(fixture.root.path()), before);
    assert_eq!(
        fixture.media_paths(&owner.id).await,
        vec![media.to_string_lossy().to_string()]
    );
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        current.to_str()
    );
}

#[cfg(unix)]
#[tokio::test]
async fn nested_title_destination_guard_refuses_linked_owner_aliases() {
    let fixture = FolderMatchFixture::new().await;
    // A title owns a linked folder whose target lies elsewhere in the root.
    let target = fixture.folder("Store/Linked Target");
    let link = fixture.root.path().join("Linked Owner");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let owner = fixture.create_title_with_folder("Linked", &link).await;
    // Another title owns a folder spelled through a linked organizing folder.
    let real = fixture.folder("Real Bucket");
    let alias = fixture.root.path().join("Alias Bucket");
    std::os::unix::fs::symlink(&real, &alias).unwrap();
    let aliased = fixture
        .create_title_with_folder("Aliased", &alias.join("Aliased Title"))
        .await;
    let title = fixture
        .create_title_with_folder("Mover", &fixture.folder("Original"))
        .await;
    for rejected in [
        target.clone(),
        target.join("Season 1"),
        fixture.root.path().join("Store"),
        real.join("Aliased Title"),
    ] {
        let error = crate::folder_ownership::ensure_folder_move_available_to_title(
            &fixture.app,
            &title,
            &rejected,
        )
        .await
        .expect_err("overlapping destination must be refused");
        assert!(
            error.to_string().contains(&owner.id) || error.to_string().contains(&aliased.id),
            "{error}"
        );
    }
    crate::folder_ownership::ensure_folder_move_available_to_title(
        &fixture.app,
        &title,
        &fixture.root.path().join("Store/Other Title"),
    )
    .await
    .unwrap();
    assert!(target.is_dir());
    assert!(real.is_dir());
}

#[tokio::test]
async fn nested_title_restore_guard_preserves_siblings_and_refuses_changed_ownership() {
    let fixture = FolderMatchFixture::new().await;
    let owned = fixture.folder("E/Example");
    let media = fixture.write_media(&owned, "example.mkv");
    let owner = fixture.create_title_with_folder("Example", &owned).await;
    fixture.seed_media_row(&owner.id, &media).await;
    let recycled = fixture.folder(".scryer-recycle/entry");
    fixture.write_media(&recycled, "original.mkv");
    let before = snapshot_tree(fixture.root.path());
    crate::folder_ownership::ensure_restore_ownership(
        &fixture.app,
        None,
        &fixture.root.path().join("E/Echo/original.mkv"),
    )
    .await
    .unwrap();
    crate::folder_ownership::ensure_restore_ownership(
        &fixture.app,
        Some(&owner.id),
        &owned.join("original.mkv"),
    )
    .await
    .unwrap();
    assert!(
        crate::folder_ownership::ensure_restore_ownership(
            &fixture.app,
            None,
            &owned.join("original.mkv")
        )
        .await
        .is_err()
    );
    assert!(
        crate::folder_ownership::ensure_restore_ownership(
            &fixture.app,
            Some(&owner.id),
            &fixture.root.path().join("E/Echo/original.mkv")
        )
        .await
        .is_err()
    );
    assert_eq!(snapshot_tree(fixture.root.path()), before);
    assert_eq!(
        fixture.media_paths(&owner.id).await,
        vec![media.to_string_lossy().to_string()]
    );
}

/// Directory snapshot used to prove the filesystem never changed (SC-001).
fn snapshot_tree(root: &Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    fn walk(dir: &Path, out: &mut Vec<(String, Vec<u8>, std::time::SystemTime)>) {
        let mut entries = std::fs::read_dir(dir)
            .expect("read directory")
            .map(|entry| entry.expect("directory entry").path())
            .collect::<Vec<_>>();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(&path, out);
            } else {
                let metadata = std::fs::metadata(&path).expect("file metadata");
                out.push((
                    path.to_string_lossy().to_string(),
                    std::fs::read(&path).expect("read file"),
                    metadata.modified().expect("file mtime"),
                ));
            }
        }
    }

    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

/// US1.1 — an unowned folder is claimed, old-folder associations are detached,
/// the new folder is scanned, and no byte on disk changes (FR-003, SC-001).
#[tokio::test]
async fn correcting_a_match_to_an_unowned_folder_reassigns_and_rescans_without_touching_files() {
    let fixture = FolderMatchFixture::new().await;
    let wrong_folder = fixture.folder("Wrong Match (2019)");
    let right_folder = fixture.folder("Right Match (2024)");
    let wrong_file = fixture.write_media(&wrong_folder, "Wrong.Match.2019.1080p.mkv");
    let right_file = fixture.write_media(&right_folder, "Right.Match.2024.1080p.mkv");
    fixture
        .scanner
        .set_files(&[wrong_file.as_path(), right_file.as_path()])
        .await;

    let title = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Right Match",
        wrong_folder.as_path(),
    )
    .await;
    fixture.seed_media_row(&title.id, &wrong_file).await;

    let before = snapshot_tree(fixture.root.path());

    let preview = fixture
        .app
        .change_title_folder_preview(
            &fixture.user,
            &title.id,
            right_folder.to_string_lossy().as_ref(),
        )
        .await
        .expect("preview folder change");
    assert_eq!(preview.ownership, FolderMatchOwnership::Unowned);
    assert!(!preview.no_op);
    assert!(!preview.files_will_move);
    assert_eq!(preview.current_folder_tracked_media_count, 1);
    assert_eq!(preview.selected_folder_tracked_media_count, 0);
    assert_eq!(
        preview.available_resolutions,
        vec![FolderMatchResolution::Assign]
    );
    assert_eq!(
        preview.selected_root_path,
        fixture.root.path().to_string_lossy()
    );

    let result = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            right_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect("apply folder change");

    assert_eq!(result.outcome, FolderMatchOutcome::Assigned);
    assert_eq!(result.detached_media_file_count, 1);
    assert_eq!(
        result.previous_folder_path.as_deref(),
        Some(wrong_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        Some(right_folder.to_string_lossy().as_ref())
    );
    // Associations were rebuilt from the new folder: nothing left pointing at
    // the folder the title gave up.
    let paths = fixture.media_paths(&title.id).await;
    assert!(
        paths
            .iter()
            .all(|path| !path.starts_with(&*wrong_folder.to_string_lossy())),
        "old-folder associations should be detached, got {paths:?}"
    );

    // SC-001: byte-for-byte, mtime-for-mtime.
    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

/// US1.1's tail — the folder the title gave up comes back in front of unmatched
/// discovery.
///
/// The assignment itself writes no repair row for it: `apply_folder_assignment`
/// only *clears* the unmatched item for the folder it claimed, and leaves the
/// abandoned folder unowned so discovery picks it up. The return trip is
/// therefore a property of the next scan, and that is what is asserted here —
/// both halves, so a future change that started emitting a repair row at apply
/// time would be visible rather than silently redundant.
#[tokio::test]
async fn the_folder_a_corrected_title_gave_up_returns_to_unmatched_discovery() {
    let fixture = FolderMatchFixture::new().await;
    let wrong_folder = fixture.folder("Wrong Match (2019)");
    let right_folder = fixture.folder("Right Match (2024)");
    let wrong_file = fixture.write_media(&wrong_folder, "Wrong.Match.2019.1080p.mkv");
    let right_file = fixture.write_media(&right_folder, "Right.Match.2024.1080p.mkv");
    fixture
        .scanner
        .set_files(&[wrong_file.as_path(), right_file.as_path()])
        .await;

    let title = fixture
        .create_title_with_folder("Right Match", wrong_folder.as_path())
        .await;
    fixture.seed_media_row(&title.id, &wrong_file).await;

    fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            right_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect("apply folder change");

    // Nothing is queued for repair by the correction itself; the folder is
    // simply unowned again.
    assert!(
        fixture
            .unmatched_items
            .items()
            .await
            .iter()
            .all(|item| !Path::new(&item.item_path).starts_with(&wrong_folder)),
        "assignment should not write a repair row for the abandoned folder"
    );

    fixture
        .app
        .scan_library(&fixture.user, MediaFacet::Movie)
        .await
        .expect("rescan the library");

    let unmatched = fixture.unmatched_items.items().await;
    assert!(
        unmatched
            .iter()
            .any(|item| Path::new(&item.item_path).starts_with(&wrong_folder)),
        "the abandoned folder should be back in unmatched discovery, got {:?}",
        unmatched
            .iter()
            .map(|item| item.item_path.as_str())
            .collect::<Vec<_>>()
    );
    // The folder the title now owns is matched, so it is not offered for repair.
    assert!(
        unmatched
            .iter()
            .all(|item| !Path::new(&item.item_path).starts_with(&right_folder)),
        "the newly owned folder should not be unmatched"
    );
}

/// An assignment first changes folder ownership, then detaches the media from
/// the previous folder. If the final unmatched-item cleanup fails, that partial
/// work must be compensated so a retry still starts from the original folder.
#[tokio::test]
async fn assignment_cleanup_failure_restores_the_previous_folder_and_its_media() {
    let fixture = FolderMatchFixture::new().await;
    let previous_folder = fixture.folder("Previous Match (2019)");
    let selected_folder = fixture.folder("Selected Match (2024)");
    let previous_file = fixture.write_media(&previous_folder, "Previous.Match.2019.1080p.mkv");
    let selected_file = fixture.write_media(&selected_folder, "Selected.Match.2024.1080p.mkv");
    fixture
        .scanner
        .set_files(&[previous_file.as_path(), selected_file.as_path()])
        .await;

    let title = fixture
        .create_title_with_folder("Selected Match", previous_folder.as_path())
        .await;
    fixture.seed_media_row(&title.id, &previous_file).await;
    fixture
        .unmatched_items
        .fail_delete("injected unmatched-item cleanup failure")
        .await;

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            selected_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect_err("cleanup failure should abort the assignment");
    assert!(
        matches!(&error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. }
            if message.contains("injected unmatched-item cleanup failure")),
        "the cleanup error should reach the caller, got {error:?}"
    );
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        Some(previous_folder.to_string_lossy().as_ref()),
        "the title should keep its previous folder after compensation"
    );
    assert_eq!(
        fixture.media_paths(&title.id).await,
        vec![previous_file.to_string_lossy().to_string()],
        "the compensating rescan should rebuild the detached association"
    );
}

#[tokio::test]
async fn assignment_detach_failure_restores_the_previous_folder() {
    let fixture = FolderMatchFixture::new().await;
    let previous_folder = fixture.folder("Previous Match (2019)");
    let selected_folder = fixture.folder("Selected Match (2024)");
    fixture.write_media(&selected_folder, "Selected.Match.2024.mkv");
    let previous_file = fixture.write_media(&previous_folder, "Previous.Match.2019.1080p.mkv");
    fixture.scanner.set_files(&[previous_file.as_path()]).await;

    let title = fixture
        .create_title_with_folder("Selected Match", previous_folder.as_path())
        .await;
    fixture.seed_media_row(&title.id, &previous_file).await;
    fixture
        .media_files
        .fail_delete_media_file("injected media detach failure")
        .await;

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            selected_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect_err("detach failure should abort the assignment");
    assert!(
        matches!(&error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. }
            if message.contains("injected media detach failure")),
        "the detach error should reach the caller, got {error:?}"
    );
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        Some(previous_folder.to_string_lossy().as_ref()),
        "the title should retain its previous folder after a detach error"
    );
    assert_eq!(
        fixture.media_paths(&title.id).await,
        vec![previous_file.to_string_lossy().to_string()],
        "the failed detach must leave its original association intact"
    );
}

/// US1.2 — a series' episode associations are rebuilt from the new folder while
/// identity, monitoring, quality settings, and tags survive (FR-004).
#[tokio::test]
async fn correcting_a_series_match_rebuilds_episode_associations_from_the_new_folder() {
    let fixture = FolderMatchFixture::new_series().await;
    let wrong_folder = fixture.folder("Wrong Show (2019)");
    let right_folder = fixture.folder("Right Show (2024)");
    let wrong_episode = fixture.write_media(&wrong_folder, "Wrong Show - S01E01.mkv");
    let right_episode_one = fixture.write_media(&right_folder, "Right Show - S01E01.mkv");
    let right_episode_two = fixture.write_media(&right_folder, "Right Show - S01E02.mkv");
    fixture
        .scanner
        .set_files(&[
            wrong_episode.as_path(),
            right_episode_one.as_path(),
            right_episode_two.as_path(),
        ])
        .await;

    let title = fixture
        .create_tagged_title_with_folder("Right Show", wrong_folder.as_path(), &["favourites"])
        .await;
    fixture.seed_season_with_episodes(&title.id, &[1, 2]).await;
    fixture.seed_media_row(&title.id, &wrong_episode).await;

    let before = snapshot_tree(fixture.root.path());

    let result = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            right_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect("apply folder change");
    assert_eq!(result.outcome, FolderMatchOutcome::Assigned);

    // Rebuilt from the new folder: both episode files there are associated, and
    // the file under the old folder is not.
    let rows = fixture.media_episode_links(&title.id).await;
    let paths = rows
        .iter()
        .map(|(path, _)| path.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        vec![
            &*right_episode_one.to_string_lossy(),
            &*right_episode_two.to_string_lossy(),
        ],
        "episode associations should be rebuilt from the new folder"
    );

    // The associations are episode-bound, not just title-bound: each seeded
    // episode picked up its file from the new folder.
    let episodes = fixture
        .app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await
        .expect("list episodes");
    assert_eq!(episodes.len(), 2);
    for episode in &episodes {
        assert!(
            rows.iter()
                .any(|(_, episode_id)| episode_id.as_deref() == Some(episode.id.as_str())),
            "episode {:?} should be associated with a file in the new folder, got {rows:?}",
            episode.episode_label
        );
    }

    // FR-004: nothing but folder ownership and the derived associations moved.
    let after = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    assert_eq!(after.name, title.name);
    assert_eq!(after.facet, MediaFacet::Series);
    assert_eq!(after.monitored, title.monitored);
    // Every tag the user set survives. The series scan additionally records the
    // folder layout it observed as a `scryer:`-namespaced structured tag when
    // that layout disagrees with the resolved season-folder setting
    // (`merge_title_scan_option_tags`). That is derived state written by every
    // series scan — not an edit to the title's tags — so it is filtered out
    // here rather than asserted away.
    let user_tags = |tags: &[String]| {
        tags.iter()
            .filter(|tag| !tag.starts_with("scryer:"))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(user_tags(&after.tags), user_tags(&title.tags));
    assert!(
        after.tags.iter().any(|tag| tag == "favourites"),
        "the user's tag should survive the correction, got {:?}",
        after.tags
    );
    assert_eq!(after.external_ids, title.external_ids);
    assert_eq!(after.canonical_tags, title.canonical_tags);
    assert_eq!(after.min_availability, title.min_availability);
    assert_eq!(after.metadata_language, title.metadata_language);
    assert_eq!(after.library_id, title.library_id);
    assert_eq!(after.root_folder_id, title.root_folder_id);
    // The season and its episodes are untouched records; only their file
    // associations were rebuilt.
    assert!(
        episodes.iter().all(|episode| episode.monitored),
        "episode monitoring should survive the correction"
    );

    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

/// US1.2 — identity, monitoring, tags, and the catalog record survive the
/// correction untouched (FR-004).
#[tokio::test]
async fn correcting_a_match_leaves_identity_monitoring_and_tags_untouched() {
    let fixture = FolderMatchFixture::new().await;
    let wrong_folder = fixture.folder("Wrong Series (2019)");
    let right_folder = fixture.folder("Right Series (2024)");
    let right_file = fixture.write_media(&right_folder, "Right.Series.2024.1080p.mkv");
    fixture.scanner.set_files(&[right_file.as_path()]).await;

    let title = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Right Series",
        wrong_folder.as_path(),
    )
    .await;

    fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            right_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect("apply folder change");

    let after = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists");
    assert_eq!(after.name, title.name);
    assert_eq!(after.monitored, title.monitored);
    assert_eq!(after.tags, title.tags);
    assert_eq!(after.external_ids, title.external_ids);
    assert_eq!(after.library_id, title.library_id);
    assert_eq!(after.root_folder_id, title.root_folder_id);
    assert_eq!(after.year, title.year);
}

/// US1.3 — selecting the folder the title already owns explains itself and
/// submits nothing (FR-005).
#[tokio::test]
async fn selecting_the_currently_owned_folder_is_an_explicit_no_op() {
    let fixture = FolderMatchFixture::new().await;
    let folder = fixture.folder("Already Mine (2024)");

    let title = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Already Mine",
        folder.as_path(),
    )
    .await;

    let preview = fixture
        .app
        .change_title_folder_preview(&fixture.user, &title.id, folder.to_string_lossy().as_ref())
        .await
        .expect("preview folder change");
    assert_eq!(preview.ownership, FolderMatchOwnership::OwnedByThisTitle);
    assert!(preview.no_op);
    assert!(preview.available_resolutions.is_empty());

    let result = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect("apply folder change");
    assert_eq!(result.outcome, FolderMatchOutcome::AlreadyOwned);
    assert!(result.scan.is_none());
    assert_eq!(result.detached_media_file_count, 0);
}

/// US1.4 — two titles trade folders and both are rescanned (FR-006).
#[tokio::test]
async fn swapping_folders_gives_each_title_the_other_folder() {
    let fixture = FolderMatchFixture::new().await;
    let first_folder = fixture.folder("First Title (2020)");
    let second_folder = fixture.folder("Second Title (2021)");
    let first_file = fixture.write_media(&first_folder, "First.Title.2020.1080p.mkv");
    let second_file = fixture.write_media(&second_folder, "Second.Title.2021.1080p.mkv");
    fixture
        .scanner
        .set_files(&[first_file.as_path(), second_file.as_path()])
        .await;

    let first = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "First Title",
        first_folder.as_path(),
    )
    .await;
    let second = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Second Title",
        second_folder.as_path(),
    )
    .await;
    fixture.seed_media_row(&first.id, &first_file).await;
    fixture.seed_media_row(&second.id, &second_file).await;

    let before = snapshot_tree(fixture.root.path());

    let preview = fixture
        .app
        .change_title_folder_preview(
            &fixture.user,
            &first.id,
            second_folder.to_string_lossy().as_ref(),
        )
        .await
        .expect("preview folder change");
    assert_eq!(preview.ownership, FolderMatchOwnership::OwnedByAnotherTitle);
    assert_eq!(
        preview
            .current_owner
            .as_ref()
            .map(|owner| owner.title_id.as_str()),
        Some(second.id.as_str())
    );
    assert_eq!(
        preview.available_resolutions,
        vec![FolderMatchResolution::Swap, FolderMatchResolution::TakeOver]
    );

    let result = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &first.id,
            second_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Swap,
        )
        .await
        .expect("apply folder swap");

    assert_eq!(result.outcome, FolderMatchOutcome::Swapped);
    assert_eq!(
        fixture.folder_path_of(&first.id).await.as_deref(),
        Some(second_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.folder_path_of(&second.id).await.as_deref(),
        Some(first_folder.to_string_lossy().as_ref())
    );
    assert!(result.swapped_title_scan.is_some());
    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

/// A title recorded at the library root has no folder to trade. Swapping would
/// hand the root to the other title, and its rescan would read every file in
/// the library as its own.
#[tokio::test]
async fn reconciling_a_title_recorded_at_the_library_root_is_refused() {
    let fixture = FolderMatchFixture::new().await;
    let bystander_folder = fixture.folder("Bystander Title (2022)");
    let bystander_file = fixture.write_media(&bystander_folder, "Bystander.Title.2022.1080p.mkv");
    fixture.scanner.set_files(&[bystander_file.as_path()]).await;
    let rooted = fixture
        .create_title_with_folder("Rooted Title", fixture.root.path())
        .await;
    let bystander = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Bystander Title",
        bystander_folder.as_path(),
    )
    .await;
    fixture.seed_media_row(&bystander.id, &bystander_file).await;

    let error = fixture
        .app
        .reconcile_title_folder(&fixture.user, &rooted.id)
        .await
        .expect_err("a root record is refused");
    assert!(
        matches!(
            error,
            AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }
        ),
        "unexpected error: {error}"
    );
    assert!(
        fixture
            .media_files
            .list_media_files_for_title(&rooted.id)
            .await
            .unwrap()
            .is_empty(),
        "nothing is attached to the rooted title"
    );
    assert_eq!(
        fixture
            .media_files
            .list_media_files_for_title(&bystander.id)
            .await
            .unwrap()
            .len(),
        1,
        "the bystander keeps its file"
    );
}

/// A movie title recorded above the library root, with a bystander title in
/// the library and a row of its own for a file that is no longer on disk.
struct AncestorRecordedMovie {
    rooted: Title,
    bystander: Title,
    bystander_file: std::path::PathBuf,
    missing_row: String,
    ancestor: std::path::PathBuf,
}

impl AncestorRecordedMovie {
    async fn seed(fixture: &FolderMatchFixture) -> Self {
        let ancestor = fixture
            .root
            .path()
            .parent()
            .expect("library root has a parent")
            .to_path_buf();
        let bystander_folder = fixture.folder("Bystander Title (2022)");
        let bystander_file =
            fixture.write_media(&bystander_folder, "Bystander.Title.2022.1080p.mkv");
        fixture.scanner.set_files(&[bystander_file.as_path()]).await;
        let rooted = fixture
            .create_title_with_folder("Rooted Title", ancestor.as_path())
            .await;
        let missing = bystander_folder.join("Rooted.Title.2020.1080p.mkv");
        fixture.seed_media_row(&rooted.id, &missing).await;
        let bystander = create_movie_title_with_folder(
            &fixture.app,
            &fixture.user,
            "Bystander Title",
            bystander_folder.as_path(),
        )
        .await;
        fixture.seed_media_row(&bystander.id, &bystander_file).await;
        Self {
            rooted,
            bystander,
            bystander_file,
            missing_row: missing.to_string_lossy().to_string(),
            ancestor,
        }
    }

    async fn assert_untouched(&self, fixture: &FolderMatchFixture) {
        assert_eq!(
            fixture.media_paths(&self.rooted.id).await,
            vec![self.missing_row.clone()],
            "the rooted title gains nothing and keeps its existing row"
        );
        assert_eq!(
            fixture.media_paths(&self.bystander.id).await,
            vec![self.bystander_file.to_string_lossy().to_string()],
            "the bystander keeps its file"
        );
        assert!(
            fixture
                .scanner
                .roots
                .lock()
                .await
                .iter()
                .all(|root| Path::new(root) != self.ancestor.as_path()),
            "the folder above the library root is never walked"
        );
    }
}

#[tokio::test]
async fn a_scan_of_a_movie_recorded_above_the_library_root_is_refused() {
    let fixture = FolderMatchFixture::new().await;
    let seeded = AncestorRecordedMovie::seed(&fixture).await;
    let before = snapshot_tree(fixture.root.path());

    let error = fixture
        .app
        .scan_title_library(&fixture.user, &seeded.rooted.id)
        .await
        .expect_err("a record above the library root is refused");

    assert!(
        matches!(
            error,
            AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }
        ),
        "unexpected error: {error}"
    );
    seeded.assert_untouched(&fixture).await;
    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

#[tokio::test]
async fn a_library_scan_walks_nothing_for_a_movie_recorded_above_the_library_root() {
    let fixture = FolderMatchFixture::new().await;
    let seeded = AncestorRecordedMovie::seed(&fixture).await;
    let before = snapshot_tree(fixture.root.path());

    let summary = fixture
        .app
        .walk_movie_title_as_full_library_scan(
            &fixture.user,
            seeded.rooted.clone(),
            build_test_library_files(&[seeded.bystander_file.as_path()]),
        )
        .await
        .expect("the walk skips the title");

    assert_eq!(summary.imported, 0);
    seeded.assert_untouched(&fixture).await;
    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

#[tokio::test]
async fn a_library_scan_of_a_movie_in_its_own_folder_still_attaches_and_retires() {
    let fixture = FolderMatchFixture::new().await;
    let folder = fixture.folder("Own Folder Title (2023)");
    let file = fixture.write_media(&folder, "Own.Folder.Title.2023.1080p.mkv");
    let missing = folder.join("Own.Folder.Title.2023.720p.mkv");
    let title = fixture
        .create_title_with_folder("Own Folder Title", folder.as_path())
        .await;
    fixture.seed_media_row(&title.id, &missing).await;
    let before = snapshot_tree(fixture.root.path());

    fixture
        .app
        .walk_movie_title_as_full_library_scan(
            &fixture.user,
            title.clone(),
            build_test_library_files(&[file.as_path()]),
        )
        .await
        .expect("walk the title folder");

    assert_eq!(
        fixture.media_paths(&title.id).await,
        vec![file.to_string_lossy().to_string()],
        "the file on disk is attached and the row for the missing one is retired"
    );
    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

#[tokio::test]
async fn a_title_recorded_at_the_library_root_cannot_swap_its_record_away() {
    let fixture = FolderMatchFixture::new().await;
    let owned_folder = fixture.folder("Holder Title (2021)");
    let bystander_folder = fixture.folder("Bystander Title (2022)");
    let owned_file = fixture.write_media(&owned_folder, "Holder.Title.2021.1080p.mkv");
    let bystander_file = fixture.write_media(&bystander_folder, "Bystander.Title.2022.1080p.mkv");
    fixture
        .scanner
        .set_files(&[owned_file.as_path(), bystander_file.as_path()])
        .await;

    let rooted = fixture
        .create_title_with_folder("Rooted Title", fixture.root.path())
        .await;
    let holder = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Holder Title",
        owned_folder.as_path(),
    )
    .await;
    let bystander = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Bystander Title",
        bystander_folder.as_path(),
    )
    .await;
    fixture.seed_media_row(&holder.id, &owned_file).await;
    fixture.seed_media_row(&bystander.id, &bystander_file).await;

    let preview = fixture
        .app
        .change_title_folder_preview(
            &fixture.user,
            &rooted.id,
            owned_folder.to_string_lossy().as_ref(),
        )
        .await
        .expect("preview folder change");
    assert_eq!(
        preview.available_resolutions,
        vec![FolderMatchResolution::TakeOver]
    );

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &rooted.id,
            owned_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Swap,
        )
        .await
        .expect_err("a library root is not a folder to swap");
    assert!(
        matches!(
            error,
            AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }
        ),
        "unexpected error: {error}"
    );
    assert_eq!(
        fixture.folder_path_of(&rooted.id).await.as_deref(),
        Some(fixture.root.path().to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.folder_path_of(&holder.id).await.as_deref(),
        Some(owned_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.media_paths(&holder.id).await,
        vec![owned_file.to_string_lossy().to_string()]
    );
    assert_eq!(
        fixture.media_paths(&bystander.id).await,
        vec![bystander_file.to_string_lossy().to_string()]
    );
}

/// FR-006 — the default resolution never takes an owned folder; it names the
/// owner instead.
#[tokio::test]
async fn assigning_an_owned_folder_is_refused_and_names_the_owner() {
    let fixture = FolderMatchFixture::new().await;
    let first_folder = fixture.folder("Requester (2020)");
    let owned_folder = fixture.folder("Owner (2021)");
    fixture.write_media(&owned_folder, "Owner.2021.mkv");

    let first = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Requester",
        first_folder.as_path(),
    )
    .await;
    let owner = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Owner",
        owned_folder.as_path(),
    )
    .await;

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &first.id,
            owned_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect_err("assigning an owned folder should be refused");
    assert!(
        matches!(&error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains(&owner.name)),
        "expected a validation error naming the owner, got {error:?}"
    );
    // Nothing moved: both titles still own what they owned.
    assert_eq!(
        fixture.folder_path_of(&first.id).await.as_deref(),
        Some(first_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.folder_path_of(&owner.id).await.as_deref(),
        Some(owned_folder.to_string_lossy().as_ref())
    );
}

/// US1.5 — takeover leaves the former owner unmatched, discoverable in repair
/// with the documented reason (FR-007, SC-008).
#[tokio::test]
async fn taking_over_a_folder_surfaces_the_displaced_title_for_repair() {
    let fixture = FolderMatchFixture::new().await;
    let taker_folder = fixture.folder("Taker (2020)");
    let owned_folder = fixture.folder("Displaced (2021)");
    let owned_file = fixture.write_media(&owned_folder, "Displaced.2021.1080p.mkv");
    fixture.scanner.set_files(&[owned_file.as_path()]).await;

    let taker = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Taker",
        taker_folder.as_path(),
    )
    .await;
    let displaced = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Displaced",
        owned_folder.as_path(),
    )
    .await;
    fixture.seed_media_row(&displaced.id, &owned_file).await;

    let before = snapshot_tree(fixture.root.path());

    let result = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &taker.id,
            owned_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::TakeOver,
        )
        .await
        .expect("apply folder takeover");

    assert_eq!(result.outcome, FolderMatchOutcome::TakenOver);
    assert_eq!(
        fixture.folder_path_of(&taker.id).await.as_deref(),
        Some(owned_folder.to_string_lossy().as_ref())
    );
    // The displaced title owns nothing and keeps no association to the folder it
    // lost.
    assert!(
        fixture
            .folder_path_of(&displaced.id)
            .await
            .is_none_or(|folder| folder.is_empty())
    );
    assert!(fixture.media_paths(&displaced.id).await.is_empty());

    let repair = result.displaced_title.expect("displaced title reported");
    assert_eq!(repair.title_id, displaced.id);
    assert_eq!(
        repair.repair_reason_code,
        crate::library_scan_unmatched::LIBRARY_SCAN_FOLDER_OWNERSHIP_CHANGED_BY_USER
    );

    let unmatched = fixture.unmatched_items.items().await;
    let item = unmatched
        .iter()
        .find(|item| item.title_id.as_deref() == Some(displaced.id.as_str()))
        .expect("displaced title surfaces in unmatched discovery");
    assert_eq!(
        item.reason_code,
        crate::library_scan_unmatched::LIBRARY_SCAN_FOLDER_OWNERSHIP_CHANGED_BY_USER
    );
    assert_eq!(item.item_path, owned_folder.to_string_lossy());
    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

/// FR-001 — candidates outside the title's library roots are refused outright,
/// preview and apply alike.
#[tokio::test]
async fn folders_outside_the_titles_library_roots_are_rejected() {
    let fixture = FolderMatchFixture::new().await;
    let folder = fixture.folder("Inside Root (2024)");
    let outside = tempfile::tempdir().expect("outside tempdir");

    let title = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Inside Root",
        folder.as_path(),
    )
    .await;

    let error = fixture
        .app
        .change_title_folder_preview(
            &fixture.user,
            &title.id,
            outside.path().to_string_lossy().as_ref(),
        )
        .await
        .expect_err("a folder outside the library roots should be refused");
    assert!(
        matches!(&error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("is not inside a root")),
        "expected a root-scope validation error, got {error:?}"
    );

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            outside.path().to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect_err("a folder outside the library roots should be refused");
    assert!(matches!(
        error,
        AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. }
    ));
}

/// A title recorded outside every root of its library, as a root change can
/// leave it, with no files and an empty folder waiting for it in the root.
struct StaleRecordedTitle {
    fixture: FolderMatchFixture,
    title: Title,
    stale_folder: std::path::PathBuf,
    empty_folder: std::path::PathBuf,
    _outside: tempfile::TempDir,
}

impl StaleRecordedTitle {
    async fn seed() -> Self {
        let fixture = FolderMatchFixture::new().await;
        let outside = tempfile::tempdir().expect("outside tempdir");
        let stale_folder = outside.path().join("Stale Record Title (2020)");
        let title = fixture
            .create_title_with_folder("Stale Record Title", &stale_folder)
            .await;
        let empty_folder = fixture.folder("Stale Record Title (2020)");
        Self {
            fixture,
            title,
            stale_folder,
            empty_folder,
            _outside: outside,
        }
    }

    async fn assign(
        &self,
        folder: &Path,
    ) -> AppResult<crate::location::folder_match::ChangeTitleFolderResult> {
        self.fixture
            .app
            .apply_title_folder_change(
                &self.fixture.user,
                &self.title.id,
                &folder.to_string_lossy(),
                FolderMatchResolution::Assign,
            )
            .await
    }

    async fn assert_refused_and_unchanged(&self, folder: &Path, reason: &str) {
        let before = snapshot_tree(self.fixture.root.path());
        let error = self
            .assign(folder)
            .await
            .expect_err("the folder change is refused");
        assert_eq!(error.validation_reason(), Some(reason), "{error:?}");
        let error = self
            .fixture
            .app
            .change_title_folder_preview(
                &self.fixture.user,
                &self.title.id,
                &folder.to_string_lossy(),
            )
            .await
            .expect_err("the preview is refused");
        assert_eq!(error.validation_reason(), Some(reason), "{error:?}");
        assert_eq!(
            self.fixture.folder_path_of(&self.title.id).await.as_deref(),
            Some(self.stale_folder.to_string_lossy().as_ref()),
            "the recorded folder is unchanged"
        );
        assert_eq!(snapshot_tree(self.fixture.root.path()), before);
    }
}

#[tokio::test]
async fn a_title_recorded_outside_its_library_with_no_files_can_take_an_empty_folder() {
    let seeded = StaleRecordedTitle::seed().await;
    let fixture = &seeded.fixture;
    let refused = crate::folder_ownership::ensure_title_folder_is_not_a_library_root(
        &fixture.app,
        &seeded.title,
    )
    .await
    .expect_err("imports refuse the stale record");
    assert_eq!(
        refused.validation_reason(),
        Some(crate::error_reasons::folder_ownership::PATH_OUTSIDE_LIBRARY_ROOT)
    );
    let before = snapshot_tree(fixture.root.path());

    let preview = fixture
        .app
        .change_title_folder_preview(
            &fixture.user,
            &seeded.title.id,
            &seeded.empty_folder.to_string_lossy(),
        )
        .await
        .expect("the empty folder can be previewed");
    assert_eq!(preview.ownership, FolderMatchOwnership::Unowned);
    assert_eq!(
        preview.available_resolutions,
        vec![FolderMatchResolution::Assign]
    );
    assert!(!preview.files_will_move);

    let result = seeded
        .assign(&seeded.empty_folder)
        .await
        .expect("the empty folder is assigned");
    assert_eq!(result.outcome, FolderMatchOutcome::Assigned);
    assert_eq!(
        result.previous_folder_path.as_deref(),
        Some(seeded.stale_folder.to_string_lossy().as_ref())
    );
    assert_eq!(result.detached_media_file_count, 0);
    let recorded = fixture.folder_path_of(&seeded.title.id).await;
    assert_eq!(
        recorded.as_deref(),
        Some(seeded.empty_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        snapshot_tree(fixture.root.path()),
        before,
        "nothing on disk changes"
    );
    assert!(
        !seeded.stale_folder.exists(),
        "the stale folder is not created"
    );

    let repaired = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&seeded.title.id)
        .await
        .unwrap()
        .unwrap();
    crate::folder_ownership::ensure_title_folder_is_not_a_library_root(&fixture.app, &repaired)
        .await
        .expect("imports accept the repaired record");
}

#[tokio::test]
async fn a_title_with_tracked_files_cannot_take_an_empty_folder() {
    let seeded = StaleRecordedTitle::seed().await;
    seeded
        .fixture
        .seed_media_row(
            &seeded.title.id,
            &seeded
                .stale_folder
                .join("Stale.Record.Title.2020.1080p.mkv"),
        )
        .await;
    seeded
        .assert_refused_and_unchanged(
            &seeded.empty_folder,
            crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT,
        )
        .await;
}

#[tokio::test]
async fn a_title_recorded_inside_its_library_cannot_take_an_empty_folder() {
    let fixture = FolderMatchFixture::new().await;
    let current = fixture.folder("Current Record Title (2020)");
    let title = fixture
        .create_title_with_folder("Current Record Title", &current)
        .await;
    let empty = fixture.folder("Current Record Title (2020) Elsewhere");
    let before = snapshot_tree(fixture.root.path());
    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            &empty.to_string_lossy(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect_err("an empty folder is refused");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT)
    );
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        Some(current.to_string_lossy().as_ref())
    );
    assert_eq!(snapshot_tree(fixture.root.path()), before);
}

#[tokio::test]
async fn a_title_recorded_outside_its_library_cannot_take_a_folder_outside_it() {
    let seeded = StaleRecordedTitle::seed().await;
    let elsewhere = tempfile::tempdir().expect("elsewhere tempdir");
    seeded
        .assert_refused_and_unchanged(
            elsewhere.path(),
            crate::error_reasons::location::FOLDER_NOT_INSIDE_ROOT_LIBRARY,
        )
        .await;
}

#[tokio::test]
async fn an_empty_folder_another_title_owns_is_never_taken() {
    let seeded = StaleRecordedTitle::seed().await;
    let fixture = &seeded.fixture;
    let owned = fixture.folder("Owner Record Title (2021)");
    let owner = fixture
        .create_title_with_folder("Owner Record Title", &owned)
        .await;
    seeded
        .assert_refused_and_unchanged(
            &owned,
            crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT,
        )
        .await;
    for resolution in [FolderMatchResolution::TakeOver, FolderMatchResolution::Swap] {
        let error = fixture
            .app
            .apply_title_folder_change(
                &fixture.user,
                &seeded.title.id,
                &owned.to_string_lossy(),
                resolution,
            )
            .await
            .expect_err("the owned folder is not taken");
        assert_eq!(
            error.validation_reason(),
            Some(
                crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT
            )
        );
    }
    assert_eq!(
        fixture.folder_path_of(&owner.id).await.as_deref(),
        Some(owned.to_string_lossy().as_ref()),
        "the owner keeps its folder"
    );
    assert!(fixture.unmatched_items.items().await.is_empty());
}

#[tokio::test]
async fn an_empty_folder_inside_or_around_another_titles_folder_is_never_taken() {
    let seeded = StaleRecordedTitle::seed().await;
    let fixture = &seeded.fixture;
    let owned = fixture.folder("Owner Record Title (2021)");
    let owner = fixture
        .create_title_with_folder("Owner Record Title", &owned)
        .await;
    let nested = fixture.folder("Owner Record Title (2021)/Nested");
    seeded
        .assert_refused_and_unchanged(
            &nested,
            crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT,
        )
        .await;

    let around = fixture.folder("Around");
    let inner = fixture.folder("Around/Inner Record Title (2022)");
    let inner_owner = fixture
        .create_title_with_folder("Inner Record Title", &inner)
        .await;
    seeded
        .assert_refused_and_unchanged(
            &around,
            crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT,
        )
        .await;
    assert_eq!(
        fixture.folder_path_of(&owner.id).await.as_deref(),
        Some(owned.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.folder_path_of(&inner_owner.id).await.as_deref(),
        Some(inner.to_string_lossy().as_ref())
    );
}

#[tokio::test]
async fn a_folder_holding_only_a_stray_file_is_not_taken_as_empty() {
    let seeded = StaleRecordedTitle::seed().await;
    std::fs::write(seeded.empty_folder.join("notes.txt"), b"stray").expect("write stray file");
    seeded
        .assert_refused_and_unchanged(
            &seeded.empty_folder,
            crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT,
        )
        .await;
}

#[tokio::test]
async fn a_folder_with_media_two_levels_down_is_not_taken_as_empty() {
    let seeded = StaleRecordedTitle::seed().await;
    let fixture = &seeded.fixture;
    let selection = fixture.folder("Selection");
    let film = fixture.folder("Selection/Group/Nested Record Film (2008)");
    std::fs::write(film.join("Nested Record Film (2008).mkv"), b"video").expect("write media");
    seeded
        .assert_refused_and_unchanged(
            &selection,
            crate::error_reasons::library::SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT,
        )
        .await;
}

#[tokio::test]
async fn a_truly_empty_folder_is_still_taken() {
    let seeded = StaleRecordedTitle::seed().await;
    assert_eq!(
        std::fs::read_dir(&seeded.empty_folder)
            .expect("read empty folder")
            .count(),
        0
    );
    seeded
        .assign(&seeded.empty_folder)
        .await
        .expect("the empty folder is taken");
    assert_eq!(
        seeded
            .fixture
            .folder_path_of(&seeded.title.id)
            .await
            .as_deref(),
        Some(seeded.empty_folder.to_string_lossy().as_ref())
    );
}

/// A folder spelled with `..` can read as inside a root while naming somewhere
/// else entirely, so dotted spellings are refused before any root check.
#[tokio::test]
async fn folders_spelled_with_dot_components_are_rejected() {
    let fixture = FolderMatchFixture::new().await;
    let folder = fixture.folder("Dotted Spelling (2024)");
    let title = create_movie_title_with_folder(
        &fixture.app,
        &fixture.user,
        "Dotted Spelling",
        folder.as_path(),
    )
    .await;

    for spelled in [
        folder.join("..").join("..").join("Elsewhere"),
        folder.join(".."),
        fixture.root.path().join(".").join("Dotted Spelling (2024)"),
    ] {
        let error = fixture
            .app
            .change_title_folder_preview(&fixture.user, &title.id, &spelled.to_string_lossy())
            .await
            .expect_err("a dotted folder should be refused");
        assert!(
            matches!(&error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains(". or .. components")),
            "expected a dot-component validation error, got {error:?}"
        );
    }
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        Some(folder.to_string_lossy().as_ref())
    );
}

/// FR-083 — the workflow needs management permission on the title's library.
#[tokio::test]
async fn changing_a_folder_match_requires_library_management_permission() {
    let fixture = FolderMatchFixture::new().await;
    let folder = fixture.folder("Guarded (2024)");
    let other_folder = fixture.folder("Guarded Target (2024)");

    let title =
        create_movie_title_with_folder(&fixture.app, &fixture.user, "Guarded", folder.as_path())
            .await;

    let viewer = test_user_with_app_permissions("viewer", AppPermissionMask::NONE);

    let error = fixture
        .app
        .change_title_folder_preview(&viewer, &title.id, other_folder.to_string_lossy().as_ref())
        .await
        .expect_err("preview should require management permission");
    assert!(matches!(
        error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
    ));

    let error = fixture
        .app
        .apply_title_folder_change(
            &viewer,
            &title.id,
            other_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect_err("apply should require management permission");
    assert!(matches!(
        error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
    ));
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        Some(folder.to_string_lossy().as_ref())
    );
}

/// A pair of titles each owning a folder with one media file in it — the shape
/// every atomicity scenario below starts from.
struct SwapPair {
    first: Title,
    first_folder: std::path::PathBuf,
    first_file: std::path::PathBuf,
    second: Title,
    second_folder: std::path::PathBuf,
    second_file: std::path::PathBuf,
}

impl SwapPair {
    async fn seed(fixture: &FolderMatchFixture) -> Self {
        let first_folder = fixture.folder("First Title (2020)");
        let second_folder = fixture.folder("Second Title (2021)");
        let first_file = fixture.write_media(&first_folder, "First.Title.2020.1080p.mkv");
        let second_file = fixture.write_media(&second_folder, "Second.Title.2021.1080p.mkv");
        fixture
            .scanner
            .set_files(&[first_file.as_path(), second_file.as_path()])
            .await;

        let first = fixture
            .create_title_with_folder("First Title", first_folder.as_path())
            .await;
        let second = fixture
            .create_title_with_folder("Second Title", second_folder.as_path())
            .await;
        fixture.seed_media_row(&first.id, &first_file).await;
        fixture.seed_media_row(&second.id, &second_file).await;

        Self {
            first,
            first_folder,
            first_file,
            second,
            second_folder,
            second_file,
        }
    }

    /// Both titles own what they started with and still point at the files in
    /// those folders.
    async fn assert_unchanged(&self, fixture: &FolderMatchFixture) {
        assert_eq!(
            fixture.folder_path_of(&self.first.id).await.as_deref(),
            Some(self.first_folder.to_string_lossy().as_ref()),
            "the edited title should still own its original folder"
        );
        assert_eq!(
            fixture.folder_path_of(&self.second.id).await.as_deref(),
            Some(self.second_folder.to_string_lossy().as_ref()),
            "the other title should still own its original folder"
        );
        assert_eq!(
            fixture.media_paths(&self.first.id).await,
            vec![self.first_file.to_string_lossy().to_string()],
            "the edited title's associations should point back at its own folder"
        );
        assert_eq!(
            fixture.media_paths(&self.second.id).await,
            vec![self.second_file.to_string_lossy().to_string()],
            "the other title's associations should point back at its own folder"
        );
    }
}

/// US1.6 — a swap whose *second* ownership commit fails leaves neither title
/// holding the other's folder (FR-008).
///
/// The first commit already landed when the second one fails, so this is the
/// case the compensating transaction exists for: without it the edited title
/// would be squatting on a folder the other title still claims.
#[tokio::test]
async fn a_swap_whose_second_ownership_commit_fails_leaves_both_titles_on_their_original_folders() {
    let fixture = FolderMatchFixture::new().await;
    let pair = SwapPair::seed(&fixture).await;

    fixture
        .titles
        .fail_folder_path_writes_for(&pair.second.id, "injected ownership commit failure")
        .await;

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &pair.first.id,
            pair.second_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Swap,
        )
        .await
        .expect_err("the swap should fail when the second ownership commit fails");
    assert!(
        matches!(&error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. }
            if message.contains("injected ownership commit failure")),
        "the original cause should reach the caller, got {error:?}"
    );

    pair.assert_unchanged(&fixture).await;
}

/// US1.6 — a swap that fails while rebuilding, after both ownership commits
/// landed, restores both titles and the associations the rebuild detached
/// (FR-008).
#[tokio::test]
async fn a_swap_that_fails_while_rescanning_restores_both_titles_and_their_associations() {
    let fixture = FolderMatchFixture::new().await;
    let pair = SwapPair::seed(&fixture).await;

    // The edited title's rescan is the first one the rebuild runs, and it walks
    // the folder it just received. Failing it once puts the workflow in the
    // worst state it can reach: both commits applied, both titles' old
    // associations already detached.
    fixture.scanner.fail_scans_of(&pair.second_folder, 1).await;

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &pair.first.id,
            pair.second_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::Swap,
        )
        .await
        .expect_err("the swap should fail when the new folder cannot be scanned");
    assert!(
        matches!(&error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. } if message.contains("injected scan failure")),
        "the scan failure should reach the caller, got {error:?}"
    );
    assert_eq!(
        fixture.scanner.remaining_scan_failures().await,
        0,
        "the injected scan failure should actually have fired"
    );

    pair.assert_unchanged(&fixture).await;
}

/// US1.6 — a takeover that fails while rescanning restores the taker *and* the
/// title it displaced, and queues nothing for repair (FR-007, FR-008).
#[tokio::test]
async fn a_takeover_that_fails_while_rescanning_restores_both_titles_and_queues_no_repair() {
    let fixture = FolderMatchFixture::new().await;
    let taker_folder = fixture.folder("Taker (2020)");
    let owned_folder = fixture.folder("Displaced (2021)");
    let taker_file = fixture.write_media(&taker_folder, "Taker.2020.1080p.mkv");
    let owned_file = fixture.write_media(&owned_folder, "Displaced.2021.1080p.mkv");
    fixture
        .scanner
        .set_files(&[taker_file.as_path(), owned_file.as_path()])
        .await;

    let taker = fixture
        .create_title_with_folder("Taker", taker_folder.as_path())
        .await;
    let displaced = fixture
        .create_title_with_folder("Displaced", owned_folder.as_path())
        .await;
    fixture.seed_media_row(&taker.id, &taker_file).await;
    fixture.seed_media_row(&displaced.id, &owned_file).await;

    // Both ownership commits land; the taker's rescan of the folder it took is
    // what fails.
    fixture.scanner.fail_scans_of(&owned_folder, 1).await;

    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &taker.id,
            owned_folder.to_string_lossy().as_ref(),
            FolderMatchResolution::TakeOver,
        )
        .await
        .expect_err("the takeover should fail when the taken folder cannot be scanned");
    assert!(
        matches!(&error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. } if message.contains("injected scan failure")),
        "the scan failure should reach the caller, got {error:?}"
    );
    assert_eq!(
        fixture.scanner.remaining_scan_failures().await,
        0,
        "the injected scan failure should actually have fired"
    );

    // Ownership is back where it started: the taker never kept the folder, and
    // the displaced title was not left folderless.
    assert_eq!(
        fixture.folder_path_of(&taker.id).await.as_deref(),
        Some(taker_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.folder_path_of(&displaced.id).await.as_deref(),
        Some(owned_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.media_paths(&taker.id).await,
        vec![taker_file.to_string_lossy().to_string()]
    );
    assert_eq!(
        fixture.media_paths(&displaced.id).await,
        vec![owned_file.to_string_lossy().to_string()]
    );

    // Nothing was displaced, so nothing should be asking the user to repair it.
    let unmatched = fixture.unmatched_items.items().await;
    assert!(
        unmatched.iter().all(|item| item.reason_code
            != crate::library_scan_unmatched::LIBRARY_SCAN_FOLDER_OWNERSHIP_CHANGED_BY_USER),
        "a failed takeover should queue no repair item, got {unmatched:?}"
    );
}

#[tokio::test]
async fn folder_reconciliation_defers_analysis_and_metadata_until_refresh() {
    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        let fixture = FolderMatchFixture::for_facet(facet.clone()).await;
        let old = fixture.folder("Old");
        let selected = fixture.folder("Selected");
        let file = fixture.write_media(&selected, "Selected.S01E01.1080p.mkv");
        fixture.scanner.set_files(&[&file]).await;
        let title = fixture.create_title_with_folder("Selected", &old).await;
        if facet != MediaFacet::Movie {
            fixture.seed_season_with_episodes(&title.id, &[1]).await;
        }
        {
            let mut titles = fixture.titles.store.lock().await;
            let stored = titles.iter_mut().find(|row| row.id == title.id).unwrap();
            stored.external_ids = vec![ExternalId::new("tvdb", "12345")];
            stored.metadata_fetched_at = None;
        }
        let before = snapshot_tree(fixture.root.path());
        fixture
            .app
            .apply_title_folder_change(
                &fixture.user,
                &title.id,
                selected.to_str().unwrap(),
                FolderMatchResolution::Assign,
            )
            .await
            .unwrap();
        assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 0);
        assert_eq!(fixture.metadata.calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            *fixture.scanner.roots.lock().await,
            vec![selected.to_str().unwrap()]
        );
        let files = fixture
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].video_width, None);
        assert_eq!(snapshot_tree(fixture.root.path()), before);
        // The due external ID above proves folder reconciliation never hydrates.
        // Remove it for the media-enrichment check: this fixture's gateway has
        // no remote metadata, while the local episode catalogue is complete.
        fixture
            .titles
            .store
            .lock()
            .await
            .iter_mut()
            .find(|stored| stored.id == title.id)
            .unwrap()
            .external_ids
            .clear();
        fixture
            .app
            .scan_title_library(&fixture.user, &title.id)
            .await
            .unwrap();
        assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 1);
        let files = fixture
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap();
        assert_eq!(files[0].video_width, Some(1920));
    }
}

#[tokio::test]
async fn folder_reconciliation_preserves_cached_analysis_on_swap_and_takeover() {
    for resolution in [FolderMatchResolution::Swap, FolderMatchResolution::TakeOver] {
        let fixture = FolderMatchFixture::new().await;
        let first_folder = fixture.folder("First");
        let second_folder = fixture.folder("Second");
        let first_file = fixture.write_media(&first_folder, "First.2024.mkv");
        let second_file = fixture.write_media(&second_folder, "Second.2024.mkv");
        fixture
            .scanner
            .set_files(&[&first_file, &second_file])
            .await;
        let first = fixture
            .create_title_with_folder("First", &first_folder)
            .await;
        let second = fixture
            .create_title_with_folder("Second", &second_folder)
            .await;
        fixture
            .app
            .scan_title_library(&fixture.user, &first.id)
            .await
            .unwrap();
        fixture
            .app
            .scan_title_library(&fixture.user, &second.id)
            .await
            .unwrap();
        fixture.analyzer.calls.store(0, Ordering::SeqCst);
        let before = snapshot_tree(fixture.root.path());
        fixture
            .app
            .apply_title_folder_change(
                &fixture.user,
                &first.id,
                second_folder.to_str().unwrap(),
                resolution,
            )
            .await
            .unwrap();
        let files = fixture
            .media_files
            .list_media_files_for_title(&first.id)
            .await
            .unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].video_width, Some(1920));
        assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 0);
        assert_eq!(snapshot_tree(fixture.root.path()), before);
    }
}

#[tokio::test]
async fn folder_reconciliation_leaves_unknown_episodes_unmatched() {
    let fixture = FolderMatchFixture::new_series().await;
    let old = fixture.folder("Old");
    let selected = fixture.folder("Unknown");
    let file = fixture.write_media(&selected, "Unknown.S01E01.mkv");
    fixture.scanner.set_files(&[&file]).await;
    let title = fixture.create_title_with_folder("Unknown", &old).await;
    let result = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            selected.to_str().unwrap(),
            FolderMatchResolution::Assign,
        )
        .await
        .unwrap();
    assert_eq!(result.scan.unwrap().unmatched, 1);
    assert!(fixture.media_paths(&title.id).await.is_empty());
    assert!(!fixture.unmatched_items.items().await.is_empty());
    assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 0);
    assert_eq!(fixture.metadata.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn folder_reconciliation_work_is_scoped_to_the_selected_folder() {
    for (file_count, unrelated_count) in [(24, 0), (24, 10_000), (1000, 10_000)] {
        let fixture = FolderMatchFixture::new_series().await;
        let old = fixture.folder("Old");
        let selected = fixture.folder("Selected");
        let title = fixture.create_title_with_folder("Selected", &old).await;
        let episodes = (1..=file_count).collect::<Vec<u32>>();
        fixture
            .seed_season_with_episodes(&title.id, &episodes)
            .await;
        let files = episodes
            .iter()
            .map(|episode| {
                fixture.write_media(&selected, &format!("Selected.S01E{episode:02}.mkv"))
            })
            .collect::<Vec<_>>();
        fixture
            .scanner
            .set_files(&files.iter().map(|file| file.as_path()).collect::<Vec<_>>())
            .await;
        {
            let mut titles = fixture.titles.store.lock().await;
            for index in 0..unrelated_count {
                let mut unrelated = title.clone();
                unrelated.id = format!("unrelated-{index}");
                unrelated.folder_path = Some(format!("/synthetic/unrelated/{index}"));
                titles.push(unrelated);
            }
        }
        let started = std::time::Instant::now();
        let result = fixture
            .app
            .apply_title_folder_change(
                &fixture.user,
                &title.id,
                selected.to_str().unwrap(),
                FolderMatchResolution::Assign,
            )
            .await
            .unwrap();
        eprintln!(
            "folder reconciliation: files={file_count} unrelated={unrelated_count} elapsed={:?}",
            started.elapsed()
        );
        assert_eq!(result.scan.unwrap().scanned, file_count as usize);
        assert_eq!(
            *fixture.scanner.roots.lock().await,
            vec![selected.to_str().unwrap()]
        );
        assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 0);
        assert_eq!(fixture.metadata.calls.load(Ordering::SeqCst), 0);
    }
}

#[tokio::test]
async fn folder_reconciliation_handles_empty_and_unavailable_folders() {
    let fixture = FolderMatchFixture::new_series().await;
    let old = fixture.folder("Old");
    let empty = fixture.folder("Empty");
    let title = fixture.create_title_with_folder("Selected", &old).await;
    let before = snapshot_tree(fixture.root.path());
    let error = fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &title.id,
            empty.to_str().unwrap(),
            FolderMatchResolution::Assign,
        )
        .await
        .expect_err("empty directories do not establish ownership");
    assert!(error.to_string().contains("organizing folder"));
    let unavailable = fixture.root.path().join("Unavailable");
    assert!(
        fixture
            .app
            .apply_title_folder_change(
                &fixture.user,
                &title.id,
                unavailable.to_str().unwrap(),
                FolderMatchResolution::Assign
            )
            .await
            .is_err()
    );
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        old.to_str()
    );
    assert!(!unavailable.exists());
    assert_eq!(snapshot_tree(fixture.root.path()), before);
    assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 0);
    assert_eq!(fixture.metadata.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn folder_reconciliation_does_not_reuse_analysis_for_changed_bytes() {
    let fixture = FolderMatchFixture::new().await;
    let old = fixture.folder("Old");
    let selected = fixture.folder("Selected");
    let file = fixture.write_media(&selected, "Selected.2024.mkv");
    fixture.scanner.set_files(&[&file]).await;
    let first = fixture.create_title_with_folder("First", &old).await;
    let owner = fixture.create_title_with_folder("Owner", &selected).await;
    fixture
        .app
        .scan_title_library(&fixture.user, &owner.id)
        .await
        .unwrap();
    std::fs::write(&file, vec![9_u8; 1024]).unwrap();
    fixture.scanner.set_files(&[&file]).await;
    fixture.analyzer.calls.store(0, Ordering::SeqCst);
    fixture
        .app
        .apply_title_folder_change(
            &fixture.user,
            &first.id,
            selected.to_str().unwrap(),
            FolderMatchResolution::TakeOver,
        )
        .await
        .unwrap();
    let files = fixture
        .media_files
        .list_media_files_for_title(&first.id)
        .await
        .unwrap();
    assert_eq!(files[0].video_width, None);
    assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 0);
    assert_eq!(std::fs::read(&file).unwrap(), vec![9_u8; 1024]);
    fixture
        .app
        .scan_title_library(&fixture.user, &first.id)
        .await
        .unwrap();
    assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn legacy_season_folders_preserve_title_boundaries() {
    use crate::library::discovery::{
        TitleFolderBoundaryPolicy, ensure_existing_title_boundary, episode_folder_patterns,
        stream_title_folder_boundaries,
    };

    let fixture = FolderMatchFixture::new_series().await;
    fixture
        .app
        .services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            crate::SEASON_FOLDER_TEMPLATE_KEY,
            Some(MediaFacet::Series.as_str().to_string()),
            serde_json::to_string("Cycle {season:02}").unwrap(),
            "test",
            None,
        )
        .await
        .unwrap();
    let patterns = episode_folder_patterns(&fixture.app, &MediaFacet::Series)
        .await
        .unwrap();
    for name in ["S01", "s02", "Season 03", "Specials", "Cycle 04"] {
        let title = fixture.folder(&format!("Show-{name}"));
        let season = title.join(name);
        std::fs::create_dir_all(&season).unwrap();
        fixture.write_media(&season, "S01E01.mkv");
        ensure_existing_title_boundary(&title, &patterns)
            .await
            .unwrap();

        let mut stream = stream_title_folder_boundaries(
            title.parent().unwrap().into(),
            TitleFolderBoundaryPolicy {
                facet: MediaFacet::Series,
                stored_folders: if name == "Cycle 04" {
                    vec![title.clone()]
                } else {
                    vec![]
                },
                other_roots: vec![],
            },
            1,
            Default::default(),
        );
        let discovered = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            let mut found = false;
            while let Some(batch) = stream.recv().await {
                found |= batch
                    .unwrap()
                    .iter()
                    .any(|entry| entry.path == title && entry.rejection.is_none());
            }
            found
        })
        .await
        .unwrap();
        assert!(discovered, "legacy title must be discoverable: {name}");

        // A second title is still a boundary even if its media uses a legacy
        // season folder, and a mixed parent must never own that child's files.
        let nested = title.join("Other Show").join("S01");
        std::fs::create_dir_all(&nested).unwrap();
        fixture.write_media(&nested, "Other.S01E01.mkv");
        assert!(
            ensure_existing_title_boundary(&title, &patterns)
                .await
                .is_err()
        );
        ensure_existing_title_boundary(nested.parent().unwrap(), &patterns)
            .await
            .unwrap();
    }
    let movie_patterns = episode_folder_patterns(&fixture.app, &MediaFacet::Movie)
        .await
        .unwrap();
    assert!(movie_patterns.is_empty());
}

/// Reconciling a title's own, unchanged folder keeps every analysis-derived
/// value: rows whose bytes still match their snapshot are neither re-probed
/// nor overwritten with an empty analysis, and layout inference does not run.
#[tokio::test]
async fn folder_reconciliation_of_an_unchanged_folder_keeps_analysis_and_layout_tags() {
    let fixture = FolderMatchFixture::new_series().await;
    let folder = fixture.folder("Owned");
    let season = folder.join("Season 01");
    std::fs::create_dir_all(&season).unwrap();
    let file = fixture.write_media(&season, "Owned.S01E01.1080p.mkv");
    fixture.scanner.set_files(&[&file]).await;
    let title = fixture.create_title_with_folder("Owned", &folder).await;
    fixture.seed_season_with_episodes(&title.id, &[1]).await;
    fixture
        .app
        .scan_title_library(&fixture.user, &title.id)
        .await
        .unwrap();
    let analyzed = fixture
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    assert_eq!(analyzed.len(), 1);
    assert_eq!(analyzed[0].video_width, Some(1920));
    let tags_before = fixture
        .titles
        .store
        .lock()
        .await
        .iter()
        .find(|row| row.id == title.id)
        .unwrap()
        .tags
        .clone();
    fixture.analyzer.calls.store(0, Ordering::SeqCst);

    fixture
        .app
        .reconcile_title_folder(&fixture.user, &title.id)
        .await
        .unwrap();

    let reconciled = fixture
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    assert_eq!(reconciled.len(), 1);
    assert_eq!(reconciled[0].id, analyzed[0].id);
    assert_eq!(reconciled[0].video_width, Some(1920));
    assert_eq!(reconciled[0].video_height, analyzed[0].video_height);
    assert_eq!(reconciled[0].video_codec, analyzed[0].video_codec);
    assert_eq!(reconciled[0].scan_status, analyzed[0].scan_status);
    assert_eq!(fixture.analyzer.calls.load(Ordering::SeqCst), 0);
    let tags_after = fixture
        .titles
        .store
        .lock()
        .await
        .iter()
        .find(|row| row.id == title.id)
        .unwrap()
        .tags
        .clone();
    assert_eq!(tags_after, tags_before);
    assert_eq!(
        fixture.folder_path_of(&title.id).await.as_deref(),
        folder.to_str()
    );
}

impl FolderMatchFixture {
    async fn create_title_without_folder(&self, name: &str) -> Title {
        self.app
            .add_title(
                &self.user,
                NewTitle {
                    name: name.into(),
                    facet: self.facet.clone(),
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create title")
    }

    async fn stored_folder_path(&self, title_id: &str) -> Option<String> {
        self.app
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .expect("load title")
            .expect("title exists")
            .folder_path
            .filter(|path| !path.trim().is_empty())
    }
}

#[tokio::test]
async fn a_title_rescan_records_the_folder_its_files_are_in() {
    let fixture = FolderMatchFixture::new().await;
    let folder = fixture.folder("Quillmere (2026)");
    let file = fixture.write_media(&folder, "Quillmere.2026.mkv");
    fixture.scanner.set_files(&[&file]).await;
    let title = fixture.create_title_without_folder("Quillmere").await;
    fixture.seed_media_row(&title.id, &file).await;

    fixture
        .app
        .scan_title_library(&fixture.user, &title.id)
        .await
        .expect("rescan the title");

    assert_eq!(
        fixture.stored_folder_path(&title.id).await.as_deref(),
        Some(folder.to_string_lossy().as_ref())
    );
    assert!(file.exists());
    let files = fixture
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    assert_eq!(files.len(), 1);
}

#[tokio::test]
async fn a_title_rescan_records_no_folder_it_cannot_settle() {
    let fixture = FolderMatchFixture::new().await;
    let first = fixture.write_media(&fixture.folder("Quillmere (2026)"), "Quillmere.2026.mkv");
    let second = fixture.write_media(&fixture.folder("Quillmere Copy"), "Quillmere.2026.mkv");
    let loose = fixture.write_media(fixture.root.path(), "Vellicor.2026.mkv");
    let owned_folder = fixture.folder("Ossery (2026)");
    let owned = fixture.write_media(&owned_folder, "Ossery.2026.mkv");
    let stray = fixture.write_media(&owned_folder, "Brindle.2026.mkv");
    fixture
        .scanner
        .set_files(&[&first, &second, &loose, &owned, &stray])
        .await;
    let split = fixture.create_title_without_folder("Quillmere").await;
    fixture.seed_media_row(&split.id, &first).await;
    fixture.seed_media_row(&split.id, &second).await;
    let at_root = fixture.create_title_without_folder("Vellicor").await;
    fixture.seed_media_row(&at_root.id, &loose).await;
    let owner = fixture
        .create_title_with_folder("Ossery", &owned_folder)
        .await;
    fixture.seed_media_row(&owner.id, &owned).await;
    let intruder = fixture.create_title_without_folder("Brindle").await;
    fixture.seed_media_row(&intruder.id, &stray).await;

    for title in [&split, &at_root, &intruder] {
        fixture
            .app
            .scan_title_library(&fixture.user, &title.id)
            .await
            .expect("rescan the title");
        assert_eq!(
            fixture.stored_folder_path(&title.id).await,
            None,
            "{}",
            title.name
        );
    }
    assert_eq!(
        fixture.stored_folder_path(&owner.id).await.as_deref(),
        Some(owned_folder.to_string_lossy().as_ref())
    );
    for path in [&first, &second, &loose, &owned, &stray] {
        assert!(path.exists(), "{}", path.display());
    }
}

impl FolderMatchFixture {
    async fn create_dated_title_without_folder(&self, name: &str, year: i32) -> Title {
        self.app
            .add_title(
                &self.user,
                NewTitle {
                    name: name.into(),
                    facet: self.facet.clone(),
                    monitored: true,
                    year: Some(year),
                    ..Default::default()
                },
            )
            .await
            .expect("create title")
    }
}

/// A series with no folder whose configured folder belongs to another title,
/// set up so the other title's episode file also parses as an episode of the
/// folder-less series.
struct ClaimedTemplateFolderFixture {
    fixture: FolderMatchFixture,
    folderless: Title,
    owner: Title,
    owned_folder: std::path::PathBuf,
    owned_file: std::path::PathBuf,
}

async fn seed_claimed_template_folder() -> ClaimedTemplateFolderFixture {
    let fixture = FolderMatchFixture::new_series().await;
    let owned_folder = fixture.folder("Emberfall (2026)");
    let owned_file = fixture.write_media(&owned_folder, "Emberfall - S01E01.mkv");
    fixture.scanner.set_files(&[&owned_file]).await;
    let owner = fixture
        .create_title_with_folder("Cinderwake", &owned_folder)
        .await;
    fixture.seed_media_row(&owner.id, &owned_file).await;
    let folderless = fixture
        .create_dated_title_without_folder("Emberfall", 2026)
        .await;
    fixture
        .seed_season_with_episodes(&folderless.id, &[1])
        .await;
    ClaimedTemplateFolderFixture {
        fixture,
        folderless,
        owner,
        owned_folder,
        owned_file,
    }
}

impl ClaimedTemplateFolderFixture {
    /// The other title keeps its folder and its file, and the folder-less
    /// series picked up neither.
    async fn assert_owner_untouched(&self) {
        let fixture = &self.fixture;
        assert_eq!(fixture.stored_folder_path(&self.folderless.id).await, None);
        assert_eq!(
            fixture.stored_folder_path(&self.owner.id).await.as_deref(),
            Some(self.owned_folder.to_string_lossy().as_ref())
        );
        assert_eq!(
            fixture.media_paths(&self.owner.id).await,
            vec![self.owned_file.to_string_lossy().to_string()]
        );
        assert!(fixture.media_paths(&self.folderless.id).await.is_empty());
        assert!(self.owned_file.exists());
    }
}

#[tokio::test]
async fn a_title_rescan_refuses_a_configured_folder_another_title_owns() {
    let seeded = seed_claimed_template_folder().await;

    let error = seeded
        .fixture
        .app
        .scan_title_library(&seeded.fixture.user, &seeded.folderless.id)
        .await
        .expect_err("the rescan should refuse the other title's folder");

    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::folder_ownership::FOLDER_ALREADY_OWNED_TITLE)
    );
    seeded.assert_owner_untouched().await;
}

#[tokio::test]
async fn a_library_scan_never_hands_a_folderless_title_another_titles_folder() {
    let seeded = seed_claimed_template_folder().await;
    // A loose folder named after the folder-less series brings it into the
    // library scan; its configured folder is the other title's.
    let loose_folder = seeded.fixture.folder("Emberfall");
    let loose_file = seeded
        .fixture
        .write_media(&loose_folder, "Emberfall - S01E02.mkv");
    seeded
        .fixture
        .scanner
        .set_files(&[&seeded.owned_file, &loose_file])
        .await;

    seeded
        .fixture
        .app
        .scan_library(&seeded.fixture.user, MediaFacet::Series)
        .await
        .expect("scan the library");

    let fixture = &seeded.fixture;
    assert_eq!(
        fixture
            .stored_folder_path(&seeded.folderless.id)
            .await
            .as_deref(),
        Some(loose_folder.to_string_lossy().as_ref())
    );
    assert!(
        !fixture
            .media_paths(&seeded.folderless.id)
            .await
            .contains(&seeded.owned_file.to_string_lossy().to_string())
    );
    assert_eq!(
        fixture
            .stored_folder_path(&seeded.owner.id)
            .await
            .as_deref(),
        Some(seeded.owned_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.media_paths(&seeded.owner.id).await,
        vec![seeded.owned_file.to_string_lossy().to_string()]
    );
    assert!(seeded.owned_file.exists());
    assert!(loose_file.exists());
}

#[tokio::test]
async fn a_title_rescan_claims_a_free_configured_folder() {
    let fixture = FolderMatchFixture::new_series().await;
    let folder = fixture.folder("Emberfall (2026)");
    let file = fixture.write_media(&folder, "Emberfall - S01E01.mkv");
    let bystander = fixture.write_media(fixture.root.path(), "notes.txt");
    fixture.scanner.set_files(&[&file]).await;
    let title = fixture
        .create_dated_title_without_folder("Emberfall", 2026)
        .await;
    fixture.seed_season_with_episodes(&title.id, &[1]).await;

    fixture
        .app
        .scan_title_library(&fixture.user, &title.id)
        .await
        .expect("rescan the title");

    assert_eq!(
        fixture.stored_folder_path(&title.id).await.as_deref(),
        Some(folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.media_paths(&title.id).await,
        vec![file.to_string_lossy().to_string()]
    );
    assert!(file.exists());
    assert!(bystander.exists());
}
