//! Library scans, title refreshes and restores whose library root is on a
//! network share: what is there is found and tracked, and a share that gives
//! no answer is never read as media that is gone.

use super::*;
use scryer_disk::test_support::{CallRefusal, ConnectRefusal, ShareCall, TestShare};

const FEATURE: &str = "Movies/Synthetic Feature (2001)/Synthetic.Feature.2001.1080p.WEB-DL.mkv";
const OTHER: &str =
    "Movies/Synthetic Other Feature (2002)/Synthetic.Other.Feature.2002.1080p.WEB-DL.mkv";
const NEIGHBOUR: &str = "Movies/notes.txt";

/// A scanner that walks the share through the disk service and takes each
/// file's facts from the listing, as the filesystem scanner does.
struct ShareScanner;

#[async_trait]
impl LibraryScanner for ShareScanner {
    async fn scan_library(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        let root = PathBuf::from(root);
        tokio::task::spawn_blocking(move || {
            let mut files = Vec::new();
            crate::filesystem_walk::FilesystemWalker::new()
                .supported_video_files_only()
                .walk_with(&root, |walked| {
                    for path in &walked.files {
                        let mut file = build_test_library_file(&path.to_string_lossy());
                        if let Some(facts) = walked.listed.get(path) {
                            file.size_bytes = i64::try_from(facts.size).ok();
                            if let Some(signature) =
                                crate::file_source_signature::file_source_signature_from_modified(
                                    facts.modified,
                                )
                            {
                                file.source_signature_scheme = Some(signature.scheme);
                                file.source_signature_value = Some(signature.value);
                            }
                        }
                        files.push(file);
                    }
                    Ok(true)
                })?;
            Ok(files)
        })
        .await
        .expect("the walk")
    }

    async fn scan_library_batched(
        &self,
        root: &str,
        _batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        let (sender, receiver) = tokio::sync::mpsc::channel(1);
        let files = self.scan_library(root).await?;
        sender.send(Ok(files)).await.expect("one batch fits");
        Ok(receiver)
    }

    async fn scan_directory_batched(
        &self,
        root: &str,
        batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        self.scan_library_batched(root, batch_size).await
    }

    async fn scan_directory_for_progress_with_metrics(
        &self,
        root: &str,
    ) -> AppResult<LibraryDirectoryScanResult> {
        self.scan_library_with_metrics(root).await
    }
}

/// `app` walking the share, with an analyzer that reads every file as valid.
fn walking_the_share(app: AppUseCase) -> AppUseCase {
    app.with_test_overrides(|services| {
        services
            .with_library_scanner(Arc::new(ShareScanner))
            .with_media_analyzer(Arc::new(library_scan::CountingValidMediaAnalyzer::default()))
    })
}

/// A movie library on a share with two catalogued titles and one file each.
struct ShareLibrary {
    share: TestShare,
    app: AppUseCase,
    user: User,
    unmatched: Arc<TrackingLibraryScanUnmatchedItemRepo>,
    feature: Title,
    other: Title,
}

impl ShareLibrary {
    async fn new() -> Self {
        let share = TestShare::mount();
        share.put_file(FEATURE, b"synthetic feature");
        share.put_file(OTHER, b"synthetic other feature");
        share.put_file(NEIGHBOUR, b"operator notes");
        let (app, user, unmatched) = bootstrap_movie_scan_app(
            &share.path("Movies"),
            Vec::new(),
            Arc::new(EmptySearchMetadataGateway),
        )
        .await;
        let app = walking_the_share(app);
        let folder = |below: &str| share.path(below).parent().expect("folder").to_path_buf();
        let feature =
            create_movie_title_with_folder(&app, &user, "Synthetic Feature", &folder(FEATURE))
                .await;
        let other =
            create_movie_title_with_folder(&app, &user, "Synthetic Other Feature", &folder(OTHER))
                .await;
        share.reset_calls();
        Self {
            share,
            app,
            user,
            unmatched,
            feature,
            other,
        }
    }

    /// The library with both files tracked.
    async fn tracked() -> Self {
        let library = Self::new().await;
        for title in [&library.feature, &library.other] {
            within_deadline(
                "the title scan",
                library.app.scan_title_library(&library.user, &title.id),
            )
            .await
            .expect("the title scan");
        }
        assert_eq!(library.files().await.len(), 2);
        library.share.reset_calls();
        library
    }

    async fn files(&self) -> Vec<TitleMediaFile> {
        let mut files = Vec::new();
        for title in [&self.feature, &self.other] {
            files.extend(
                self.app
                    .services
                    .library
                    .media_files
                    .list_media_files_for_title(&title.id)
                    .await
                    .expect("list media files"),
            );
        }
        files
    }

    async fn file_paths(&self) -> Vec<String> {
        let mut paths: Vec<_> = (self.files().await.into_iter())
            .map(|file| file.file_path)
            .collect();
        paths.sort();
        paths
    }

    /// Everything a scan could change about the two titles.
    async fn catalog(&self) -> Vec<String> {
        let catalog = &self.app.services.catalog;
        let mut rows = Vec::new();
        for title in [&self.feature, &self.other] {
            let title = catalog.titles.get_by_id(&title.id).await.expect("title");
            rows.push(format!("{title:?}"));
            let id = title.expect("the title is kept").id;
            rows.push(format!(
                "{:?}",
                catalog.shows.list_collections_for_title(&id).await
            ));
        }
        rows.extend((self.files().await.iter()).map(|file| format!("{file:?}")));
        rows.extend((self.unmatched.items().await.iter()).map(|item| format!("{item:?}")));
        rows
    }

    async fn scan(&self, session_id: &str) -> AppResult<LibraryScanSummary> {
        within_deadline(
            "the library scan",
            self.app.scan_library_with_tracking(
                &self.user,
                MediaFacet::Movie,
                Some(session_id.to_string()),
                LibraryScanMode::Full,
            ),
        )
        .await
    }

    async fn failure_reason(&self, session_id: &str) -> Option<String> {
        let session = crate::library_scan_coordinator::load_projected_library_scan_session(
            &self.app, session_id,
        )
        .await
        .expect("projected session")
        .expect("session snapshot");
        assert_eq!(session.status, LibraryScanStatus::Failed);
        session.failure_reason
    }

    /// Where the two files are, as [`Self::file_paths`] lists them.
    fn both_paths(&self) -> Vec<String> {
        let mut paths = [FEATURE, OTHER]
            .map(|below| self.share.path(below).to_string_lossy().into_owned())
            .to_vec();
        paths.sort();
        paths
    }

    fn assert_bytes_kept(&self) {
        for (below, bytes) in [
            (FEATURE, b"synthetic feature".as_slice()),
            (OTHER, b"synthetic other feature"),
            (NEIGHBOUR, b"operator notes"),
        ] {
            assert_eq!(self.share.file_bytes(below).as_deref(), Some(bytes));
        }
    }

    fn assert_files_kept(&self) {
        self.assert_bytes_kept();
        assert_eq!(self.share.calls(ShareCall::RemoveFile), 0);
        assert_eq!(self.share.calls(ShareCall::RemoveFolder), 0);
    }
}

#[tokio::test]
async fn a_library_scan_finds_and_tracks_the_files_on_a_share() {
    let library = ShareLibrary::new().await;

    let summary = library.scan("share-scan").await.expect("the scan");

    assert_eq!(summary.scanned, 2);
    assert_eq!(summary.unmatched, 0);
    assert_eq!(library.file_paths().await, library.both_paths());
    for file in library.files().await {
        assert!(file.size_bytes > 0, "{file:?}");
        assert!(file.source_signature_value.is_some(), "{file:?}");
    }
    library.assert_files_kept();
}

/// Nothing is asked about a file the listing already described. The one
/// listing each file costs is the search for the subtitles beside it.
#[tokio::test]
async fn a_scan_of_a_tracked_share_library_asks_nothing_about_an_unchanged_file() {
    let library = ShareLibrary::tracked().await;
    let mut stats = Vec::new();
    let mut lists = Vec::new();
    for round in 0..2 {
        library.scan("share-scan-count").await.expect("the scan");
        library.share.reset_calls();
        library.scan("share-scan-count").await.expect("the scan");
        stats.push(library.share.calls(ShareCall::Stat));
        lists.push(library.share.calls(ShareCall::List));
        if round == 0 {
            for part in 1..=5 {
                library.share.put_file(
                    &format!(
                        "Movies/Synthetic Feature (2001)/Synthetic.Feature.2001.720p.WEB-DL.v{part}.mkv"
                    ),
                    b"synthetic copy",
                );
            }
        }
    }
    assert_eq!(library.files().await.len(), 7);
    assert_eq!(lists[0] + 5, lists[1], "stats {stats:?} lists {lists:?}");
    assert_eq!(stats[0], stats[1], "stats {stats:?} lists {lists:?}");
}

#[tokio::test]
async fn a_scan_of_a_share_that_gives_no_answer_changes_nothing_and_says_why() {
    for (refusal, reason) in [
        (
            ConnectRefusal::HostUnreachable,
            crate::FsSafetyReason::NetworkShareUnreachable.code(),
        ),
        (
            ConnectRefusal::TimedOut,
            crate::FsSafetyReason::NetworkShareUnreachable.code(),
        ),
        (
            ConnectRefusal::SignInRefused,
            crate::FsSafetyReason::NetworkShareAccessDenied.code(),
        ),
    ] {
        let library = ShareLibrary::tracked().await;
        let before = library.catalog().await;
        library.share.refuse_connections(Some(refusal));

        let error = library.scan("share-away").await.expect_err("no scan");
        assert_eq!(error.reason(), Some(reason), "{refusal:?}: {error}");
        assert_eq!(
            library.failure_reason("share-away").await.as_deref(),
            Some(reason)
        );
        let error = within_deadline(
            "the background refresh",
            library.app.background_library_refresh_with_tracking(
                &library.user,
                MediaFacet::Movie,
                "share-away-refresh",
            ),
        )
        .await
        .expect_err("no refresh");
        assert_eq!(error.reason(), Some(reason), "{refusal:?}: {error}");
        let error = within_deadline(
            "the title refresh",
            library
                .app
                .scan_title_library(&library.user, &library.feature.id),
        )
        .await
        .expect_err("no title refresh");
        assert_eq!(error.reason(), Some(reason), "{refusal:?}: {error}");

        assert_eq!(library.catalog().await, before, "{refusal:?}");
        library.share.refuse_connections(None);
        library.assert_files_kept();
    }
}

#[tokio::test]
async fn a_scan_of_a_share_that_is_not_connected_changes_nothing_and_says_why() {
    let library = ShareLibrary::tracked().await;
    let before = library.catalog().await;
    let ShareLibrary {
        share,
        app,
        user,
        unmatched,
        feature,
        other,
    } = library;
    drop(share);
    let reason = Some(crate::FsSafetyReason::NetworkShareNotConnected.code());

    let error = within_deadline("the scan", app.scan_library(&user, MediaFacet::Movie))
        .await
        .expect_err("no scan");
    assert_eq!(error.reason(), reason, "{error}");
    let error = within_deadline(
        "the title refresh",
        app.scan_title_library(&user, &feature.id),
    )
    .await
    .expect_err("no title refresh");
    assert_eq!(error.reason(), reason, "{error}");

    // Another share stands in for the one that is gone; nothing reads it.
    let library = ShareLibrary {
        share: TestShare::mount(),
        app,
        user,
        unmatched,
        feature,
        other,
    };
    assert_eq!(library.catalog().await, before);
}

/// The root answers and its folders do not: a refusal partway through is no
/// more a sign of missing media than one at the root.
#[tokio::test]
async fn a_refusal_partway_through_a_scan_untracks_nothing() {
    // A refresh of a title asks about its tracked file by name and lists
    // nothing, so a refused listing does not stop it.
    for (call, refusal, refresh_stops) in [
        (ShareCall::List, CallRefusal::AccessDenied, false),
        (ShareCall::Stat, CallRefusal::AccessDenied, true),
        (ShareCall::List, CallRefusal::TimedOut, false),
    ] {
        let library = ShareLibrary::tracked().await;
        let before = library.file_paths().await;
        library.share.refuse(call, Some(refusal));

        let scanned = library.scan("share-partway").await;
        let refreshed = within_deadline(
            "the title refresh",
            library
                .app
                .scan_title_library(&library.user, &library.feature.id),
        )
        .await;

        let reason = match refusal {
            CallRefusal::AccessDenied => crate::FsSafetyReason::NetworkShareAccessDenied.code(),
            _ => crate::FsSafetyReason::NetworkShareUnreachable.code(),
        };
        let scan_error = scanned.expect_err("no scan");
        assert_eq!(
            scan_error.reason(),
            Some(reason),
            "{call:?} {refusal:?}: {scan_error}"
        );
        let refresh_error = refreshed.err();
        assert_eq!(
            refresh_error.as_ref().and_then(AppError::reason),
            refresh_stops.then_some(reason),
            "{call:?} {refusal:?}: {refresh_error:?}"
        );
        assert_eq!(library.file_paths().await, before, "{call:?} {refusal:?}");
        library.share.refuse(call, None);
        library.assert_files_kept();
    }
}

#[tokio::test]
async fn a_title_refresh_counts_and_tracks_the_files_on_a_share() {
    let library = ShareLibrary::new().await;
    let refresh = async |title: &Title| {
        within_deadline(
            "the title refresh",
            library.app.scan_title_library(&library.user, &title.id),
        )
        .await
        .expect("the title refresh")
    };

    let summary = refresh(&library.feature).await;
    assert_eq!((summary.scanned, summary.imported), (1, 1));
    let summary = refresh(&library.feature).await;
    assert_eq!((summary.scanned, summary.imported), (1, 0));
    assert_eq!(library.files().await.len(), 1);

    // A share cannot say whether a missing name was a link whose target is out
    // of reach, so the record of a file gone from one is kept.
    crate::disk::Disk::process()
        .remove(library.share.path(FEATURE), scryer_disk::Remove::File)
        .await
        .expect("the operator removes the file");
    let summary = refresh(&library.feature).await;
    assert_eq!(summary.scanned, 0);
    assert_eq!(library.files().await.len(), 1);
}

#[tokio::test]
async fn an_episode_on_a_share_is_tracked_by_a_title_refresh() {
    let share = TestShare::mount();
    let below = "Series/Synthetic Show (2026)/Season 01/Synthetic Show - S01E01 WEBDL-1080p.mkv";
    share.put_file(below, b"synthetic episode");
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_MEDIA,
            "series.path",
            share.path("Series").to_string_lossy().as_ref(),
        )
        .await;
    let (app, user) = bootstrap_with_scan_unmatched_tracking(
        settings,
        Arc::new(MutableLibraryScanner::default()),
        Arc::new(TrackingLibraryScanUnmatchedItemRepo::default()),
    );
    let app = walking_the_share(app);
    app.reconcile_default_library_roots()
        .await
        .expect("reconcile series root");
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Show".into(),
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
        .set_folder_path(
            &title.id,
            share
                .path("Series/Synthetic Show (2026)")
                .to_string_lossy()
                .as_ref(),
        )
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
    let files = async || {
        app.services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files")
    };

    let summary = within_deadline("the refresh", app.scan_title_library(&user, &title.id))
        .await
        .expect("the refresh");
    assert_eq!(summary.scanned, 1);
    let tracked = files().await;
    assert_eq!(tracked.len(), 1);
    assert_eq!(tracked[0].file_path, share.path(below).to_string_lossy());

    share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
    let error = within_deadline("the refresh", app.scan_title_library(&user, &title.id))
        .await
        .expect_err("no refresh");
    assert_eq!(
        error.reason(),
        Some(crate::FsSafetyReason::NetworkShareUnreachable.code())
    );
    assert_eq!(files().await.len(), 1);
}

#[tokio::test]
async fn only_a_share_that_says_the_root_is_absent_counts_it_as_missing() {
    let share = TestShare::mount();
    share.put_file("Movies/notes.txt", b"operator notes");
    let sole_missing = async |root: &Path| {
        let (app, _, _) =
            bootstrap_movie_scan_app(root, Vec::new(), Arc::new(EmptySearchMetadataGateway)).await;
        within_deadline(
            "the root check",
            app.sole_missing_library_root(&MediaFacet::Movie, None),
        )
        .await
        .expect("the root check")
    };
    let present = share.path("Movies");
    let absent = share.path("Never Created");

    assert_eq!(sole_missing(&present).await, None);
    assert_eq!(
        sole_missing(&absent).await,
        Some(absent.to_string_lossy().into_owned())
    );
    for refusal in [
        ConnectRefusal::HostUnreachable,
        ConnectRefusal::SignInRefused,
        ConnectRefusal::ShareNotFound,
        ConnectRefusal::TimedOut,
    ] {
        share.refuse_connections(Some(refusal));
        assert_eq!(sole_missing(&absent).await, None, "{refusal:?}");
    }
    share.refuse_connections(None);
    share.refuse(ShareCall::Stat, Some(CallRefusal::AccessDenied));
    assert_eq!(sole_missing(&present).await, None);
    share.refuse(ShareCall::Stat, None);
    drop(share);
    assert_eq!(sole_missing(&absent).await, None);
}

#[tokio::test]
async fn a_scan_skips_the_root_on_a_share_that_is_away_and_scans_the_rest() {
    let library = ShareLibrary::tracked().await;
    let local = tempfile::tempdir().expect("local root");
    let folder = local.path().join("Synthetic Unknown (2003)");
    std::fs::create_dir(&folder).expect("movie folder");
    std::fs::write(folder.join("Synthetic.Unknown.2003.mkv"), b"unknown").expect("movie");
    update_default_library_roots(
        &library.app,
        &library.user,
        MediaFacet::Movie,
        vec![
            build_root_folder_entry(&library.share.path("Movies"), true),
            build_root_folder_entry(local.path(), false),
        ],
    )
    .await
    .expect("store movie roots");
    let before = library.files().await;
    library
        .share
        .refuse_connections(Some(ConnectRefusal::HostUnreachable));

    let summary = library.scan("share-one-root-away").await.expect("the scan");

    assert_eq!((summary.scanned, summary.skipped), (1, 1));
    assert_eq!(
        format!("{:?}", library.files().await),
        format!("{before:?}")
    );
}

#[tokio::test]
async fn a_file_restored_to_a_share_is_tracked_again() {
    let library = ShareLibrary::tracked().await;
    let source = library.share.path(FEATURE);
    let tracked = library.files().await;
    let row = (tracked.iter())
        .find(|file| file.title_id == library.feature.id)
        .expect("the tracked file");
    let recycled = crate::recycle_bin::recycle_file(
        &crate::recycle_bin::RecycleBinConfig {
            enabled: true,
            base_path: library.share.path("Movies/.scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![library.share.path("Movies")],
        },
        &source,
        crate::recycle_bin::RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: Utc::now().to_rfc3339(),
            original_path: source.to_string_lossy().to_string(),
            original_file_id: Some(row.id.clone()),
            size_bytes: 0,
            title_id: Some(library.feature.id.clone()),
            media_root: None,
            reason: "file_deleted".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: None,
            link_target: None,
            swap: None,
        },
        crate::location::model::VerificationDepth::Full,
    )
    .await
    .expect("recycle")
    .expect("file recycled");
    library
        .app
        .services
        .library
        .media_files
        .delete_media_file(&row.id)
        .await
        .expect("the row leaves with the file");
    assert_eq!(library.files().await.len(), 1);
    let entry_id = recycled
        .recycled_path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .expect("entry id");

    assert!(
        within_deadline(
            "the restore",
            library.app.restore_recycled_item(&library.user, entry_id)
        )
        .await
        .expect("the restore")
    );

    library.assert_bytes_kept();
    assert_eq!(library.file_paths().await, library.both_paths());
    // A refresh right after sees the same file and changes nothing.
    let summary = within_deadline(
        "the refresh",
        library
            .app
            .scan_title_library(&library.user, &library.feature.id),
    )
    .await
    .expect("the refresh");
    assert_eq!((summary.scanned, summary.imported), (1, 0));
    assert_eq!(library.files().await.len(), 2);
}
