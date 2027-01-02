use super::*;
use std::assert_matches;

/// Seed a series title whose media files live under a real temp root, so the
/// delete manifests can be built from actual files on disk.
struct EpisodeDeleteFixture {
    app: AppUseCase,
    admin: User,
    title_id: String,
    root: PathBuf,
    media_files: Arc<MockMediaFileRepo>,
    _tempdir: tempfile::TempDir,
}

async fn seed_episode_delete_fixture() -> EpisodeDeleteFixture {
    seed_episode_delete_fixture_for(MediaFacet::Series).await
}

async fn seed_episode_delete_fixture_for(facet: MediaFacet) -> EpisodeDeleteFixture {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root = tempdir.path().join("series");
    std::fs::create_dir_all(root.join("Emberfall/Season 01")).expect("create season folder");

    let media_files = Arc::new(MockMediaFileRepo::default());
    let (base_app, admin, _titles) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files.clone(),
    );
    // The deletion runs are read back through `list_job_runs`, so the fixture
    // needs a job-run repo that actually persists what the job writes.
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = base_app.with_test_overrides(|services| services.with_job_runs(job_runs.clone()));

    update_default_library_roots(
        &app,
        &admin,
        facet.clone(),
        vec![build_root_folder_entry(&root, true)],
    )
    .await
    .expect("save series roots");

    let title = app
        .add_title(
            &admin,
            NewTitle {
                name: "Emberfall".into(),
                facet,
                monitored: true,
                tags: vec![],
                external_ids: vec![],
                min_availability: None,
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
            &root
                .join(if title.facet == MediaFacet::Movie {
                    "Emberfall (2026)"
                } else {
                    "Emberfall"
                })
                .to_string_lossy(),
        )
        .await
        .expect("record owned title folder");

    EpisodeDeleteFixture {
        app,
        admin,
        title_id: title.id,
        root,
        media_files,
        _tempdir: tempdir,
    }
}

#[tokio::test]
async fn rejected_title_delete_does_not_record_an_inferred_folder() {
    for refusal in ["stale", "confirmation", "offline"] {
        let fixture = seed_episode_delete_fixture().await;
        fixture
            .app
            .services
            .catalog
            .titles
            .clear_folder_path(&fixture.title_id)
            .await
            .unwrap();
        let count = if refusal == "confirmation" { 101 } else { 1 };
        for index in 0..count {
            fixture
                .add_episode_file(
                    &format!("Emberfall/Season 01/episode-{index}.mkv"),
                    "episode-1",
                )
                .await;
        }
        let preview = fixture
            .app
            .preview_delete_title_files(&fixture.admin, &fixture.title_id)
            .await
            .unwrap();
        let fingerprint = if refusal == "stale" {
            "stale"
        } else {
            &preview.fingerprint
        };
        let offline = fixture.root.with_extension("offline");
        if refusal == "offline" {
            std::fs::rename(&fixture.root, &offline).unwrap();
        }
        let error = fixture
            .app
            .delete_title(
                &fixture.admin,
                &fixture.title_id,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: fingerprint.to_string(),
                    typed_confirmation: None,
                }),
            )
            .await
            .unwrap_err();
        assert!(!fixture.app.title_is_being_deleted(&fixture.title_id));
        assert_matches!(
            error,
            AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. },
            "{error}"
        );
        let title = fixture
            .app
            .services
            .catalog
            .titles
            .get_by_id(&fixture.title_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(title.folder_path, None, "{refusal}");
        assert_eq!(fixture.remaining_file_ids().await.len(), count);
        if refusal == "offline" {
            std::fs::rename(&offline, &fixture.root).unwrap();
        }
        for index in 0..count {
            assert_eq!(
                std::fs::read(
                    fixture
                        .root
                        .join(format!("Emberfall/Season 01/episode-{index}.mkv"))
                )
                .unwrap(),
                b"video"
            );
        }
    }
}

#[tokio::test]
async fn nested_title_delete_preserves_shared_bucket_and_sibling_bytes() {
    let fixture = seed_episode_delete_fixture().await;
    let title_folder = fixture.root.join("E/Emberfall");
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(&fixture.title_id, &title_folder.to_string_lossy())
        .await
        .unwrap();
    fixture
        .add_episode_file("E/Emberfall/Season 01/episode.mkv", "episode-1")
        .await;
    let sibling = fixture.root.join("E/Echo/episode.mkv");
    std::fs::create_dir_all(sibling.parent().unwrap()).unwrap();
    std::fs::write(&sibling, b"sibling bytes").unwrap();
    let bucket_file = fixture.root.join("E/notes.txt");
    std::fs::write(&bucket_file, b"bucket bytes").unwrap();
    let before = [sibling.clone(), bucket_file.clone()].map(|path| {
        let hash = blake3::hash(&std::fs::read(&path).unwrap());
        (path, hash)
    });
    let preview = fixture
        .app
        .preview_delete_title_files(&fixture.admin, &fixture.title_id)
        .await
        .unwrap();
    fixture
        .app
        .delete_title(
            &fixture.admin,
            &fixture.title_id,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.fingerprint,
                typed_confirmation: None,
            }),
        )
        .await
        .unwrap();
    assert!(!title_folder.exists());
    assert!(fixture.root.join("E").is_dir());
    for (path, hash) in before {
        assert_eq!(blake3::hash(&std::fs::read(path).unwrap()), hash);
    }
    assert!(
        fixture
            .app
            .services
            .catalog
            .titles
            .get_by_id(&fixture.title_id)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn nested_title_delete_refuses_legacy_bucket_and_preserves_untracked_sibling() {
    let fixture = seed_episode_delete_fixture().await;
    let bucket = fixture.root.join("E");
    let own_file = fixture.root.join("E/Emberfall/Season 01/episode.mkv");
    fixture
        .add_episode_file("E/Emberfall/Season 01/episode.mkv", "episode-1")
        .await;
    let sibling = fixture.root.join("E/Echo/Season 01/episode.mkv");
    std::fs::create_dir_all(sibling.parent().unwrap()).unwrap();
    std::fs::write(&sibling, b"untracked sibling").unwrap();
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(&fixture.title_id, &bucket.to_string_lossy())
        .await
        .unwrap();
    let before =
        [own_file.clone(), sibling.clone()].map(|path| blake3::hash(&std::fs::read(path).unwrap()));
    assert!(
        fixture
            .app
            .preview_delete_title_files(&fixture.admin, &fixture.title_id)
            .await
            .is_err()
    );
    assert_eq!(
        [own_file, sibling].map(|path| blake3::hash(&std::fs::read(path).unwrap())),
        before
    );
    assert!(bucket.is_dir());
    assert!(
        !fixture
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&fixture.title_id)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        fixture
            .app
            .services
            .catalog
            .titles
            .get_by_id(&fixture.title_id)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn nested_title_delete_refuses_foreign_media_even_without_foreign_folder() {
    let fixture = seed_episode_delete_fixture().await;
    fixture
        .add_episode_file("Emberfall/Season 01/episode.mkv", "own-episode")
        .await;
    let foreign_id = fixture
        .add_episode_file("Emberfall/Season 01/foreign.mkv", "foreign-episode")
        .await;
    let other = fixture
        .app
        .add_title(
            &fixture.admin,
            NewTitle {
                name: "Echo".into(),
                facet: MediaFacet::Series,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(other.folder_path.is_none());
    fixture
        .media_files
        .store
        .lock()
        .await
        .iter_mut()
        .find(|file| file.id == foreign_id)
        .unwrap()
        .title_id = other.id.clone();
    let paths = [
        fixture.root.join("Emberfall/Season 01/episode.mkv"),
        fixture.root.join("Emberfall/Season 01/foreign.mkv"),
    ];
    let before = paths
        .each_ref()
        .map(|path| blake3::hash(&std::fs::read(path).unwrap()));
    let error = fixture
        .app
        .preview_delete_title_files(&fixture.admin, &fixture.title_id)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("another title"));
    assert_eq!(
        paths
            .each_ref()
            .map(|path| blake3::hash(&std::fs::read(path).unwrap())),
        before
    );
    assert_eq!(fixture.media_files.store.lock().await.len(), 2);
}

#[tokio::test]
async fn nested_title_ancestor_scan_conflict_keeps_media_associations() {
    let fixture = seed_episode_delete_fixture().await;
    let title_folder = fixture.root.join("E/Emberfall");
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(&fixture.title_id, &title_folder.to_string_lossy())
        .await
        .unwrap();
    let file_id = fixture
        .add_episode_file("E/Emberfall/Season 01/episode.mkv", "episode-1")
        .await;
    let title = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&fixture.title_id)
        .await
        .unwrap()
        .unwrap();
    let path = title_folder.join("Season 01/episode.mkv");
    let before = blake3::hash(&std::fs::read(&path).unwrap());
    let detached = crate::folder_ownership::unlink_title_media_in_folder(
        &fixture.app,
        &title,
        &fixture.root.join("E"),
    )
    .await
    .unwrap();
    assert_eq!(detached, 0);
    assert_eq!(fixture.remaining_file_ids().await, vec![file_id]);
    assert_eq!(blake3::hash(&std::fs::read(path).unwrap()), before);
}

#[tokio::test]
async fn nested_title_single_file_delete_refuses_sibling_path_and_keeps_row() {
    let fixture = seed_episode_delete_fixture().await;
    let file_id = fixture
        .add_episode_file("E/Echo/episode.mkv", "episode-1")
        .await;
    let path = fixture.root.join("E/Echo/episode.mkv");
    let before = blake3::hash(&std::fs::read(&path).unwrap());
    let result = fixture
        .app
        .preview_delete_media_file(&fixture.admin, &file_id)
        .await;
    assert_matches!(
        result,
        Err(AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. })
    );
    assert_eq!(fixture.remaining_file_ids().await, vec![file_id]);
    assert_eq!(blake3::hash(&std::fs::read(path).unwrap()), before);
}

/// How another title's recorded folder relates to the fixture title's.
#[derive(Clone, Copy, Debug)]
enum OtherTitleFolder {
    Same,
    Inside,
}

/// The fixture title's episode file and sidecar, a bystander file of its own,
/// and a file of a second title whose recorded folder overlaps the fixture's.
struct OverlappingFolderFixture {
    fixture: EpisodeDeleteFixture,
    other_title_id: String,
    file_id: String,
    leaves: [PathBuf; 2],
    survivors: Vec<(PathBuf, blake3::Hash)>,
}

async fn seed_overlapping_folder_fixture(other: OtherTitleFolder) -> OverlappingFolderFixture {
    let fixture = seed_episode_delete_fixture().await;
    let file_id = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;
    let sidecar = fixture
        .root
        .join("Emberfall/Season 01/Emberfall - S01E01.nfo");
    std::fs::write(&sidecar, b"episode sidecar").unwrap();
    let bystander = fixture.root.join("Emberfall/Season 01/notes.txt");
    std::fs::write(&bystander, b"bystander bytes").unwrap();
    let other_folder = match other {
        OtherTitleFolder::Same => fixture.root.join("Emberfall"),
        OtherTitleFolder::Inside => fixture.root.join("Emberfall/Season 01"),
    };
    let other_file = other_folder.join("Cinderwake - S01E01.mkv");
    std::fs::write(&other_file, b"other title bytes").unwrap();
    let other_title = fixture
        .app
        .add_title(
            &fixture.admin,
            NewTitle {
                name: "Cinderwake".into(),
                facet: MediaFacet::Series,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(&other_title.id, &other_folder.to_string_lossy())
        .await
        .unwrap();
    let survivors = [bystander, other_file]
        .into_iter()
        .map(|path| {
            let hash = blake3::hash(&std::fs::read(&path).unwrap());
            (path, hash)
        })
        .collect();
    OverlappingFolderFixture {
        leaves: [
            fixture
                .root
                .join("Emberfall/Season 01/Emberfall - S01E01.mkv"),
            sidecar,
        ],
        fixture,
        other_title_id: other_title.id,
        file_id,
        survivors,
    }
}

impl OverlappingFolderFixture {
    fn assert_survivors_intact(&self) {
        for (path, hash) in &self.survivors {
            assert_eq!(
                blake3::hash(&std::fs::read(path).unwrap()),
                *hash,
                "{}",
                path.display()
            );
        }
        assert!(self.fixture.root.join("Emberfall/Season 01").is_dir());
    }

    fn assert_leaves_present(&self) {
        for leaf in &self.leaves {
            assert!(leaf.exists(), "{}", leaf.display());
        }
    }
}

#[tokio::test]
async fn single_file_delete_by_a_person_ignores_an_overlapping_title_folder() {
    for other in [OtherTitleFolder::Same, OtherTitleFolder::Inside] {
        let setup = seed_overlapping_folder_fixture(other).await;
        let preview = setup
            .fixture
            .app
            .preview_delete_media_file(&setup.fixture.admin, &setup.file_id)
            .await
            .unwrap_or_else(|error| panic!("{other:?}: {error}"));
        assert_eq!(preview.total_file_count, 2, "{other:?}");
        setup
            .fixture
            .app
            .delete_media_file(
                &setup.fixture.admin,
                &setup.file_id,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: preview.fingerprint,
                    typed_confirmation: None,
                }),
                None,
            )
            .await
            .unwrap_or_else(|error| panic!("{other:?}: {error}"));
        for leaf in &setup.leaves {
            assert!(!leaf.exists(), "{other:?}: {}", leaf.display());
        }
        setup.assert_survivors_intact();
        assert!(setup.fixture.remaining_file_ids().await.is_empty());
    }
}

#[tokio::test]
async fn episode_file_delete_by_a_person_ignores_an_overlapping_title_folder() {
    for other in [OtherTitleFolder::Same, OtherTitleFolder::Inside] {
        let setup = seed_overlapping_folder_fixture(other).await;
        let episode_ids = vec!["episode-1".to_string()];
        let preview = setup
            .fixture
            .app
            .preview_delete_episode_files(
                &setup.fixture.admin,
                &setup.fixture.title_id,
                &episode_ids,
            )
            .await
            .unwrap();
        assert!(
            preview.items.iter().all(|item| item.error.is_none()),
            "{other:?}: {:?}",
            preview.items
        );
        assert_eq!(preview.preview.total_file_count, 2, "{other:?}");
        let accepted = setup
            .fixture
            .app
            .start_delete_episode_files_job(
                &setup.fixture.admin,
                &setup.fixture.title_id,
                &episode_ids,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: preview.preview.fingerprint.clone(),
                    typed_confirmation: None,
                }),
                None,
            )
            .await
            .unwrap();
        let run = setup.fixture.wait_for_run(&accepted.job_run.id).await;
        assert_eq!(run.status, JobRunStatus::Completed, "{other:?}: {run:?}");
        for leaf in &setup.leaves {
            assert!(!leaf.exists(), "{other:?}: {}", leaf.display());
        }
        setup.assert_survivors_intact();
        assert!(setup.fixture.remaining_file_ids().await.is_empty());
    }
}

#[tokio::test]
async fn policy_file_delete_still_refuses_an_overlapping_title_folder() {
    for other in [OtherTitleFolder::Same, OtherTitleFolder::Inside] {
        let setup = seed_overlapping_folder_fixture(other).await;
        let app = &setup.fixture.app;
        let error = app
            .prepare_policy_media_file_delete(&setup.file_id)
            .await
            .unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::TitleFolderOverlapsAnotherTitle),
            "{other:?}: {error}"
        );

        // A plan captured before the overlap appeared is refused at execution.
        app.services
            .catalog
            .titles
            .clear_folder_path(&setup.other_title_id)
            .await
            .unwrap();
        let plan = app
            .prepare_policy_media_file_delete(&setup.file_id)
            .await
            .unwrap();
        let other_folder = match other {
            OtherTitleFolder::Same => setup.fixture.root.join("Emberfall"),
            OtherTitleFolder::Inside => setup.fixture.root.join("Emberfall/Season 01"),
        };
        app.services
            .catalog
            .titles
            .set_folder_path(&setup.other_title_id, &other_folder.to_string_lossy())
            .await
            .unwrap();
        let error = app
            .execute_delete_media_file_by_policy(
                &setup.file_id,
                &plan,
                &crate::library::user_delete::PolicyDeleteAuthorization {
                    rule_set_id: "rule-set".into(),
                    candidate_id: "candidate".into(),
                    revision_number: 1,
                },
            )
            .await
            .unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::TitleFolderOverlapsAnotherTitle),
            "{other:?}: {error}"
        );
        setup.assert_leaves_present();
        setup.assert_survivors_intact();
        assert_eq!(
            setup.fixture.remaining_file_ids().await,
            vec![setup.file_id.clone()]
        );
    }
}

#[tokio::test]
async fn whole_title_delete_still_refuses_an_overlapping_title_folder() {
    for other in [OtherTitleFolder::Same, OtherTitleFolder::Inside] {
        let setup = seed_overlapping_folder_fixture(other).await;
        let error = setup
            .fixture
            .app
            .preview_delete_title_files(&setup.fixture.admin, &setup.fixture.title_id)
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(crate::title_delete::TitleDeleteReason::FolderOverlapsTitle.code()),
            "{other:?}: {error}"
        );
        setup.assert_leaves_present();
        setup.assert_survivors_intact();
    }
}

impl EpisodeDeleteFixture {
    /// Create the file on disk and insert a media-file row linked to `episode_id`.
    async fn add_episode_file(&self, relative_path: &str, episode_id: &str) -> String {
        let path = self.root.join(relative_path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent folder");
        }
        std::fs::write(&path, b"video").expect("write media file");
        self.insert_media_file_row(&path.to_string_lossy(), Some(episode_id))
            .await
    }

    /// Insert a media-file row without creating anything on disk.
    async fn insert_media_file_row(&self, file_path: &str, episode_id: Option<&str>) -> String {
        let file_id = self
            .app
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: self.title_id.clone(),
                file_path: file_path.to_string(),
                size_bytes: 5,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("insert media file");
        if let Some(episode_id) = episode_id {
            let mut store = self.media_files.store.lock().await;
            let row = store
                .iter_mut()
                .find(|row| row.id == file_id)
                .expect("seeded media file row");
            row.episode_id = Some(episode_id.to_string());
        }
        file_id
    }

    fn run_summary(&self, run: &JobRun) -> serde_json::Value {
        serde_json::from_str(
            run.summary_json
                .as_deref()
                .expect("finished run should carry summary json"),
        )
        .expect("summary json should parse")
    }

    async fn deletion_runs(&self) -> Vec<JobRun> {
        self.app
            .list_job_runs(&self.admin, JobKey::MediaFileDeletion, 10)
            .await
            .expect("list media file deletion runs")
    }

    /// Poll the media-file deletion runs until `run_id` reaches a terminal
    /// status, under the shared hang guard.
    async fn wait_for_run(&self, run_id: &str) -> JobRun {
        wait_for(
            "the episode file deletion job to reach a terminal status",
            || async {
                self.app
                    .list_job_runs(&self.admin, JobKey::MediaFileDeletion, 10)
                    .await
                    .expect("list media file deletion runs")
                    .into_iter()
                    .find(|run| run.id == run_id && run.status.is_terminal())
            },
        )
        .await
    }

    async fn remaining_file_ids(&self) -> Vec<String> {
        self.app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title_id)
            .await
            .expect("list media files")
            .into_iter()
            .map(|file| file.id)
            .collect()
    }
}

#[tokio::test]
async fn preview_delete_episode_files_covers_only_requested_episodes() {
    let fixture = seed_episode_delete_fixture().await;
    let selected = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;
    let other_episode = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E02.mkv", "episode-2")
        .await;
    let unlinked = fixture
        .insert_media_file_row(
            &fixture
                .root
                .join("Emberfall/Season 01/Emberfall - extras.mkv")
                .to_string_lossy(),
            None,
        )
        .await;

    let preview = fixture
        .app
        .preview_delete_episode_files(
            &fixture.admin,
            &fixture.title_id,
            &["episode-1".to_string()],
        )
        .await
        .expect("preview episode file delete");

    assert_eq!(preview.file_count, 1);
    let previewed_ids = preview
        .items
        .iter()
        .map(|item| item.file_id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(previewed_ids, vec![selected.as_str()]);
    assert!(!previewed_ids.contains(&other_episode.as_str()));
    assert!(!previewed_ids.contains(&unlinked.as_str()));
    assert_eq!(preview.items[0].episode_id, "episode-1");
    assert_eq!(preview.preview.media_count, 1);
    assert!(!preview.preview.fingerprint.is_empty());
}

#[tokio::test]
async fn preview_delete_episode_files_deduplicates_and_ignores_episode_id_order() {
    let fixture = seed_episode_delete_fixture().await;
    fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;
    fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E02.mkv", "episode-2")
        .await;

    let forward = fixture
        .app
        .preview_delete_episode_files(
            &fixture.admin,
            &fixture.title_id,
            &["episode-1".to_string(), "episode-2".to_string()],
        )
        .await
        .expect("forward preview");
    let reversed = fixture
        .app
        .preview_delete_episode_files(
            &fixture.admin,
            &fixture.title_id,
            &[
                "episode-2".to_string(),
                "episode-1".to_string(),
                "episode-2".to_string(),
            ],
        )
        .await
        .expect("reversed preview");

    assert_eq!(forward.file_count, 2);
    assert_eq!(reversed.file_count, 2);
    assert_eq!(
        forward.preview.fingerprint, reversed.preview.fingerprint,
        "aggregate fingerprint must not depend on episode id order"
    );
}

#[tokio::test]
async fn preview_delete_episode_files_returns_empty_preview_when_nothing_matches() {
    let fixture = seed_episode_delete_fixture().await;
    fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;

    let preview = fixture
        .app
        .preview_delete_episode_files(
            &fixture.admin,
            &fixture.title_id,
            &["episode-missing".to_string()],
        )
        .await
        .expect("empty preview should not be an error");

    assert_eq!(preview.file_count, 0);
    assert!(preview.items.is_empty());
    assert_eq!(preview.preview.total_file_count, 0);
    assert!(!preview.preview.requires_typed_confirmation);
}

#[tokio::test]
async fn preview_delete_episode_files_rejects_an_empty_selection() {
    let fixture = seed_episode_delete_fixture().await;

    let error = fixture
        .app
        .preview_delete_episode_files(&fixture.admin, &fixture.title_id, &[])
        .await
        .expect_err("empty selection must be rejected");
    assert_matches!(
        error,
        AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. },
        "{error:?}"
    );

    let error = fixture
        .app
        .start_delete_episode_files_job(&fixture.admin, &fixture.title_id, &[], false, None, None)
        .await
        .expect_err("empty selection must be rejected before a run is created");
    assert_matches!(
        error,
        AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. },
        "{error:?}"
    );
    assert!(fixture.deletion_runs().await.is_empty());
}

#[tokio::test]
async fn preview_delete_episode_files_requires_manage_titles() {
    let fixture = seed_episode_delete_fixture().await;
    fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;
    let viewer = create_user_with_permissions(
        &fixture.app,
        &fixture.admin,
        "viewer",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await
    .expect("create viewer");

    let error = fixture
        .app
        .preview_delete_episode_files(&viewer, &fixture.title_id, &["episode-1".to_string()])
        .await
        .expect_err("viewer must not preview episode file deletes");

    assert_matches!(
        error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
        "expected Unauthorized, got {error:?}"
    );
}

#[tokio::test]
async fn delete_episode_files_rejects_a_stale_aggregate_fingerprint() {
    let fixture = seed_episode_delete_fixture().await;
    let file_id = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;

    let error = fixture
        .app
        .start_delete_episode_files_job(
            &fixture.admin,
            &fixture.title_id,
            &["episode-1".to_string()],
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: "not-the-current-fingerprint".to_string(),
                typed_confirmation: None,
            }),
            None,
        )
        .await
        .expect_err("stale fingerprint must be rejected");

    assert!(
        error.validation_reason()
            == Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code()),
        "expected a stale-preview validation error, got {error:?}"
    );
    assert_eq!(fixture.remaining_file_ids().await, vec![file_id]);
    assert!(
        fixture.deletion_runs().await.is_empty(),
        "a rejected request must not create a job run"
    );
}

#[tokio::test]
async fn delete_episode_files_requires_confirmation_for_disk_deletes() {
    let fixture = seed_episode_delete_fixture().await;
    fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;

    let error = fixture
        .app
        .start_delete_episode_files_job(
            &fixture.admin,
            &fixture.title_id,
            &["episode-1".to_string()],
            true,
            None,
            None,
        )
        .await
        .expect_err("disk delete without confirmation must be rejected");

    assert_matches!(
        &error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("confirmation"),
        "expected a confirmation validation error, got {error:?}"
    );
    assert!(
        fixture.deletion_runs().await.is_empty(),
        "a rejected request must not create a job run"
    );
}

#[tokio::test]
async fn delete_episode_files_rejects_a_busy_media_file_guard() {
    let fixture = seed_episode_delete_fixture().await;
    let first = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;
    let second = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E02.mkv", "episode-2")
        .await;
    // Targets are ordered by file id, so holding the greater id guarantees the
    // batch takes the other file's guard before it hits the busy one — which is
    // what makes the release assertion below meaningful.
    let (other, busy) = if first < second {
        (first, second)
    } else {
        (second, first)
    };

    // Stand in for an in-flight single-file deletion job over the same file.
    let _held = fixture
        .app
        .runtime
        .jobs
        .interactive_operation_guards
        .try_acquire(&format!("media-file:{busy}"))
        .await
        .expect("hold the media file guard");

    let episode_ids = vec!["episode-1".to_string(), "episode-2".to_string()];
    let preview = fixture
        .app
        .preview_delete_episode_files(&fixture.admin, &fixture.title_id, &episode_ids)
        .await
        .expect("preview");

    let error = fixture
        .app
        .start_delete_episode_files_job(
            &fixture.admin,
            &fixture.title_id,
            &episode_ids,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
            None,
        )
        .await
        .expect_err("a busy media file must abort the whole batch");

    assert_matches!(
        &error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains(&busy),
        "expected a busy-file validation error, got {error:?}"
    );
    assert!(
        fixture.deletion_runs().await.is_empty(),
        "a rejected request must not create a job run"
    );
    // The guards taken before the busy one are released, so the other file is
    // free for a later request.
    assert!(
        fixture
            .app
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&format!("media-file:{other}"))
            .await
            .is_some(),
        "guards taken before the rejection must be released"
    );
}

#[tokio::test]
async fn delete_episode_files_removes_selected_files_from_disk_and_catalog() {
    let fixture = seed_episode_delete_fixture().await;
    let first = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;
    let second = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E02.mkv", "episode-2")
        .await;
    let kept = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E03.mkv", "episode-3")
        .await;

    let episode_ids = vec!["episode-1".to_string(), "episode-2".to_string()];
    let preview = fixture
        .app
        .preview_delete_episode_files(&fixture.admin, &fixture.title_id, &episode_ids)
        .await
        .expect("preview");

    let accepted = fixture
        .app
        .start_delete_episode_files_job(
            &fixture.admin,
            &fixture.title_id,
            &episode_ids,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
            None,
        )
        .await
        .expect("start episode file deletion job");

    let mut accepted_ids = accepted.accepted_file_ids.clone();
    accepted_ids.sort();
    let mut expected = vec![first.clone(), second.clone()];
    expected.sort();
    assert_eq!(accepted_ids, expected);

    let run = fixture.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "run: {run:?}");
    assert_eq!(
        run.summary_text.as_deref(),
        Some("Deleted 2 of 2 episode files")
    );
    let summary = fixture.run_summary(&run);
    let mut summary_deleted = summary["deletedFileIds"]
        .as_array()
        .expect("deletedFileIds")
        .iter()
        .map(|value| value.as_str().expect("file id").to_string())
        .collect::<Vec<_>>();
    summary_deleted.sort();
    assert_eq!(summary_deleted, expected);
    assert!(
        summary["failed"].as_array().expect("failed").is_empty(),
        "unexpected failures: {summary:?}"
    );

    assert_eq!(fixture.remaining_file_ids().await, vec![kept]);
    assert!(
        !fixture
            .root
            .join("Emberfall/Season 01/Emberfall - S01E01.mkv")
            .exists()
    );
    assert!(
        !fixture
            .root
            .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
            .exists()
    );
    assert!(
        fixture
            .root
            .join("Emberfall/Season 01/Emberfall - S01E03.mkv")
            .exists(),
        "unselected episode file must survive"
    );
}

async fn episode_is_monitored(app: &AppUseCase, episode_id: &str) -> bool {
    app.services
        .catalog
        .shows
        .get_episode_by_id(episode_id)
        .await
        .expect("read episode")
        .expect("episode row")
        .monitored
}

async fn collection_is_monitored(app: &AppUseCase, collection_id: &str) -> bool {
    app.services
        .catalog
        .shows
        .get_collection_by_id(collection_id)
        .await
        .expect("read collection")
        .expect("collection row")
        .monitored
}

fn summary_ids(summary: &serde_json::Value, key: &str) -> Vec<String> {
    let mut ids = summary[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} should be an array: {summary:?}"))
        .iter()
        .map(|value| value.as_str().expect("id").to_string())
        .collect::<Vec<_>>();
    ids.sort();
    ids
}

/// Checking a whole season and deleting its files leaves nothing under that
/// season monitored, so the season stops being monitored with its episodes.
#[tokio::test]
async fn delete_episode_files_unmonitors_deleted_episodes_and_their_drained_season() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    // Seasons 0..=2, two episodes each. Season 1 owns episodes 2 and 3.
    let season = &setup.seasons[1];
    let episode_ids = vec![setup.episodes[2].id.clone(), setup.episodes[3].id.clone()];

    let preview = f
        .app
        .preview_delete_episode_files(&f.admin, &f.title_id, &episode_ids)
        .await
        .expect("preview");
    let accepted = f
        .app
        .start_delete_episode_files_job(
            &f.admin,
            &f.title_id,
            &episode_ids,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
            None,
        )
        .await
        .expect("start episode file deletion job");
    let run = f.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "run: {run:?}");

    for episode_id in &episode_ids {
        assert!(
            !episode_is_monitored(&f.app, episode_id).await,
            "deleted episode {episode_id} should be unmonitored"
        );
    }
    assert!(
        !collection_is_monitored(&f.app, &season.id).await,
        "a season with no monitored episodes left should be unmonitored"
    );

    // Untouched seasons and their episodes keep monitoring.
    for index in [0usize, 1, 4, 5] {
        assert!(
            episode_is_monitored(&f.app, &setup.episodes[index].id).await,
            "episode {index} was not deleted and must stay monitored"
        );
    }
    for index in [0usize, 2] {
        assert!(
            collection_is_monitored(&f.app, &setup.seasons[index].id).await,
            "season {index} was not deleted and must stay monitored"
        );
    }

    let summary = f.run_summary(&run);
    let mut expected_episodes = episode_ids.clone();
    expected_episodes.sort();
    assert_eq!(
        summary_ids(&summary, "unmonitoredEpisodeIds"),
        expected_episodes
    );
    assert_eq!(
        summary_ids(&summary, "unmonitoredCollectionIds"),
        vec![season.id.clone()]
    );
}

/// A multi-episode file (S01E01-E02) is listed once per episode link. It is
/// deleted once, but the preview and the run must still cover both selected
/// episodes, so both are unmonitored and their drained season follows.
#[tokio::test]
async fn delete_episode_files_covers_every_episode_of_a_shared_file() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    let season = &setup.seasons[1];
    {
        let mut store = f.media_files.store.lock().await;
        let own_file = store[3].id.clone();
        store.retain(|row| row.id != own_file);
        let mut shared_link = store[2].clone();
        shared_link.episode_id = Some(setup.episodes[3].id.clone());
        store.push(shared_link);
    }
    let shared_file = f.media_files.store.lock().await[2].id.clone();
    let mut episode_ids = vec![setup.episodes[3].id.clone(), setup.episodes[2].id.clone()];

    let preview = f
        .app
        .preview_delete_episode_files(&f.admin, &f.title_id, &episode_ids)
        .await
        .expect("preview");
    episode_ids.sort();
    assert_eq!(preview.file_count, 1, "a shared file is deleted once");
    assert_eq!(preview.items[0].file_id, shared_file);
    assert_eq!(preview.items[0].episode_ids, episode_ids);
    assert_eq!(preview.items[0].episode_id, episode_ids[0]);

    let accepted = f
        .app
        .start_delete_episode_files_job(
            &f.admin,
            &f.title_id,
            &episode_ids,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
            None,
        )
        .await
        .expect("start episode file deletion job");
    assert_eq!(accepted.accepted_file_ids, vec![shared_file]);
    let run = f.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "run: {run:?}");

    for episode_id in &episode_ids {
        assert!(
            !episode_is_monitored(&f.app, episode_id).await,
            "episode {episode_id} lost its shared file and should be unmonitored"
        );
    }
    assert!(
        !collection_is_monitored(&f.app, &season.id).await,
        "a season drained through a shared file should be unmonitored"
    );
    let summary = f.run_summary(&run);
    assert_eq!(summary_ids(&summary, "unmonitoredEpisodeIds"), episode_ids);
}

/// A season that still has an episode with a file stays monitored: only the
/// episodes whose files actually went away are unmonitored.
#[tokio::test]
async fn delete_episode_files_keeps_a_partly_deleted_season_monitored() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    let season = &setup.seasons[2];
    let deleted = setup.episodes[4].id.clone();
    let kept = setup.episodes[5].id.clone();
    let episode_ids = vec![deleted.clone()];

    let preview = f
        .app
        .preview_delete_episode_files(&f.admin, &f.title_id, &episode_ids)
        .await
        .expect("preview");
    let accepted = f
        .app
        .start_delete_episode_files_job(
            &f.admin,
            &f.title_id,
            &episode_ids,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
            None,
        )
        .await
        .expect("start episode file deletion job");
    let run = f.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "run: {run:?}");

    assert!(!episode_is_monitored(&f.app, &deleted).await);
    assert!(
        episode_is_monitored(&f.app, &kept).await,
        "the sibling episode still has its file and must stay monitored"
    );
    assert!(
        collection_is_monitored(&f.app, &season.id).await,
        "a season with a monitored episode left must stay monitored"
    );

    let summary = f.run_summary(&run);
    assert_eq!(
        summary_ids(&summary, "unmonitoredEpisodeIds"),
        vec![deleted]
    );
    assert!(
        summary_ids(&summary, "unmonitoredCollectionIds").is_empty(),
        "no season should be unmonitored: {summary:?}"
    );
}

#[tokio::test]
async fn delete_episode_files_records_per_file_failures_and_keeps_going() {
    let fixture = seed_episode_delete_fixture().await;
    let deletable = fixture
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
        .await;
    // A row whose path sits outside every configured root: its preview fails, so
    // it must be reported as a failure rather than aborting the whole batch.
    let outside_root = fixture
        .insert_media_file_row(
            "/definitely/not/a/root/Emberfall - S01E02.mkv",
            Some("episode-2"),
        )
        .await;

    let episode_ids = vec!["episode-1".to_string(), "episode-2".to_string()];
    let preview = fixture
        .app
        .preview_delete_episode_files(&fixture.admin, &fixture.title_id, &episode_ids)
        .await
        .expect("preview");
    assert_eq!(preview.file_count, 2);
    assert_eq!(
        preview
            .items
            .iter()
            .filter(|item| item.error.is_some())
            .count(),
        1
    );

    let accepted = fixture
        .app
        .start_delete_episode_files_job(
            &fixture.admin,
            &fixture.title_id,
            &episode_ids,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
            None,
        )
        .await
        .expect("a file whose preview failed is still accepted into the run");
    assert_eq!(accepted.accepted_file_ids.len(), 2);

    let run = fixture.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Warning, "run: {run:?}");
    assert_eq!(
        run.summary_text.as_deref(),
        Some("Deleted 1 of 2 episode files")
    );
    assert!(
        run.error_text
            .as_deref()
            .is_some_and(|text| text.contains(&outside_root)),
        "error text should name the failed file: {:?}",
        run.error_text
    );
    let summary = fixture.run_summary(&run);
    assert_eq!(
        summary["deletedFileIds"]
            .as_array()
            .expect("deletedFileIds")
            .iter()
            .map(|value| value.as_str().expect("file id"))
            .collect::<Vec<_>>(),
        vec![deletable.as_str()]
    );
    let failed = summary["failed"].as_array().expect("failed");
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["fileId"].as_str(), Some(outside_root.as_str()));

    assert_eq!(fixture.remaining_file_ids().await, vec![outside_root]);
}

// Maintainerr af02e66c: explicit scope, fresh reads, confirmed unmonitoring,
// independent files, and partial failure evidence.
struct ScopedLifecycleFixture {
    fixture: EpisodeDeleteFixture,
    evaluation: Arc<crate::lib_tests::lifecycle_evaluation::InMemoryLifecycleEvaluationRepo>,
    shows: Arc<MockShowRepo>,
    seasons: Vec<Collection>,
    episodes: Vec<Episode>,
}

async fn scoped_lifecycle_fixture() -> ScopedLifecycleFixture {
    scoped_lifecycle_fixture_for(MediaFacet::Series).await
}

async fn scoped_lifecycle_fixture_for(facet: MediaFacet) -> ScopedLifecycleFixture {
    use crate::lib_tests::lifecycle_evaluation::InMemoryLifecycleEvaluationRepo;
    use crate::lib_tests::lifecycle_rules::InMemoryLifecycleRuleRepo;
    let mut fixture = seed_episode_delete_fixture_for(facet).await;
    let evaluation = Arc::new(InMemoryLifecycleEvaluationRepo::default());
    let shows = Arc::new(MockShowRepo::default());
    fixture.app = fixture.app.with_test_overrides(|services| {
        services
            .with_shows(shows.clone())
            .with_lifecycle_rule_set_store(Arc::new(InMemoryLifecycleRuleRepo::default()))
            .with_lifecycle_evaluation_store(evaluation.clone())
    });
    let mut seasons = Vec::new();
    let mut episodes = Vec::new();
    for season in 0..=2 {
        let collection = fixture
            .app
            .create_collection(
                &fixture.admin,
                fixture.title_id.clone(),
                if season == 0 { "specials" } else { "season" }.into(),
                season.to_string(),
                None,
                None,
                None,
                None,
            )
            .await
            .expect("season");
        for number in 1..=2 {
            let episode = fixture
                .app
                .create_episode(
                    &fixture.admin,
                    fixture.title_id.clone(),
                    Some(collection.id.clone()),
                    "standard".into(),
                    Some(number.to_string()),
                    Some(season.to_string()),
                    None,
                    Some(format!("Episode {number}")),
                    Some("2020-01-01".into()),
                    None,
                    false,
                    false,
                )
                .await
                .expect("episode");
            fixture
                .add_episode_file(
                    &format!(
                        "Emberfall/Season {season:02}/Emberfall - S{season:02}E{number:02}.mkv"
                    ),
                    &episode.id,
                )
                .await;
            episodes.push(episode);
        }
        seasons.push(collection);
    }
    ScopedLifecycleFixture {
        fixture,
        evaluation,
        shows,
        seasons,
        episodes,
    }
}

impl ScopedLifecycleFixture {
    async fn rule(
        &self,
        scope: scryer_domain::LifecycleRuleSubjectKind,
        matcher: String,
        grace: i64,
    ) -> String {
        use crate::lifecycle_rules::*;
        let app = &self.fixture.app;
        let actor = &self.fixture.admin;
        let rule = app
            .create_lifecycle_rule_set(
                actor,
                LifecycleRuleDraft {
                    max_titles_per_run: Some(100),
                    name: "Scoped deletion".into(),
                    description: String::new(),
                    rego_source: crate::lib_tests::heads_source_at(
                        matcher,
                        &[scryer_rules::lifecycle_actions::LifecycleActionHead::DeleteFiles],
                        scope,
                    ),
                    grace_days: grace,
                    library_ids: vec![],
                },
            )
            .await
            .expect("create scoped rule");
        assert_eq!(
            rule.rule_set.state,
            scryer_domain::LifecycleRuleState::Disabled
        );
        assert_eq!(rule.rule_set.destructive_confirmed_revision, None);
        super::lifecycle_rules::set_rule_state(
            app,
            actor,
            &rule.rule_set.id,
            scryer_domain::LifecycleRuleState::DryRun,
            None,
        )
        .await;
        super::lifecycle_rules::open_lifecycle_gates(app, false, true).await;
        app.run_lifecycle_rule_evaluation_job()
            .await
            .expect("evaluate");
        let count = self
            .evaluation
            .all_candidates()
            .await
            .iter()
            .filter(|candidate| {
                candidate.rule_set_id == rule.rule_set.id && !candidate.state.is_terminal()
            })
            .count();
        super::lifecycle_rules::arm_rule(
            app,
            actor,
            &rule.rule_set.id,
            scryer_domain::LifecycleRuleState::Enabled,
            Some(count as i64),
        )
        .await;
        rule.rule_set.id
    }
}

#[tokio::test]
async fn lifecycle_scope_episode_deletion_preserves_siblings_and_records() {
    use crate::lifecycle_rules::{
        LifecyclePreviewRequest, LifecyclePreviewSelection, LifecyclePreviewSource,
    };
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    let target = &setup.episodes[3]; // S01E02, never S02E02.
    let extra = f
        .add_episode_file("Emberfall/Season 01/Emberfall - S01E02.v2.mkv", &target.id)
        .await;
    let rule = setup.rule(scryer_domain::LifecycleRuleSubjectKind::Episode,
        format!("match if {{ input.subject.episode_id == {:?}; input.facts.monitored; input.facts.has_file }}", target.id), 0).await;
    let preview = f
        .app
        .preview_lifecycle_rule(
            &f.admin,
            LifecyclePreviewRequest {
                source: LifecyclePreviewSource::Stored { rule_set_id: rule },
                selection: LifecyclePreviewSelection::Titles(vec![f.title_id.clone()]),
            },
        )
        .await
        .expect("preview");
    let matched = preview
        .titles
        .iter()
        .find(|row| row.subject_id == target.id)
        .expect("target preview");
    assert_eq!(matched.file_count, 2);
    assert_eq!(matched.title_id, f.title_id);
    let report = f
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("execute");
    assert_eq!(report.executed, 1, "{report:?}");
    assert!(!f.remaining_file_ids().await.contains(&extra));
    assert_eq!(f.remaining_file_ids().await.len(), 5);
    assert!(
        f.root
            .join("Emberfall/Season 02/Emberfall - S02E02.mkv")
            .exists()
    );
    assert!(
        f.root
            .join("Emberfall/Season 01/Emberfall - S01E01.mkv")
            .exists()
    );
    assert!(
        f.app
            .services
            .catalog
            .titles
            .get_by_id(&f.title_id)
            .await
            .unwrap()
            .unwrap()
            .monitored
    );
    assert_eq!(setup.shows.episodes.lock().await.len(), 6);
    assert_eq!(setup.shows.collections.lock().await.len(), 3);
    assert!(
        !f.app
            .services
            .catalog
            .shows
            .get_episode_by_id(&target.id)
            .await
            .unwrap()
            .unwrap()
            .monitored
    );
    let runs = crate::lib_tests::deletion_runs(setup.evaluation.all_action_runs().await);
    assert_eq!(runs.len(), 1);
    let detail: serde_json::Value = serde_json::from_str(&runs[0].detail).unwrap();
    assert_eq!(detail["files"].as_array().unwrap().len(), 2);
    assert!(
        detail["files"]
            .as_array()
            .unwrap()
            .iter()
            .all(|file| file["completed"] == true)
    );
}

#[tokio::test]
async fn lifecycle_scope_season_deletion_preserves_other_seasons_and_unmonitors_future() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup.shows.episodes.lock().await[3].air_date = Some("2099-01-01".into());
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Season,
            "match if { input.subject.season_number == 1; input.facts.monitored }".into(),
            0,
        )
        .await;
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 1, "{report:?}");
    assert_eq!(f.remaining_file_ids().await.len(), 4);
    let episodes = setup.shows.episodes.lock().await;
    assert!(
        episodes
            .iter()
            .filter(|episode| episode.season_number.as_deref() != Some("1"))
            .all(|episode| episode.monitored)
    );
    assert!(
        episodes
            .iter()
            .filter(|episode| episode.season_number.as_deref() == Some("1"))
            .all(|episode| !episode.monitored)
    );
    assert!(
        f.root
            .join("Emberfall/Season 02/Emberfall - S02E02.mkv")
            .exists()
    );
    assert!(f.root.join("Emberfall/Season 01").is_dir());
    assert_eq!(setup.shows.collections.lock().await.len(), 3);
}

#[tokio::test]
async fn lifecycle_scope_specials_zero_and_inherited_exclusions() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    let rule = setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            "match := true".into(),
            0,
        )
        .await;
    f.app
        .exclude_lifecycle_scoped_subject(
            &f.admin,
            &f.title_id,
            scryer_domain::LifecycleRuleSubjectKind::Season,
            &setup.seasons[0].id,
            Some(rule),
            None,
        )
        .await
        .unwrap();
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 4, "{report:?}");
    assert_eq!(f.remaining_file_ids().await.len(), 2);
    assert!(
        setup.shows.episodes.lock().await[..2]
            .iter()
            .all(|episode| episode.monitored)
    );
}

#[tokio::test]
async fn lifecycle_scope_shared_episode_file_is_held_before_unmonitoring() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    let mut shared = f.media_files.store.lock().await[2].clone();
    shared.episode_id = Some(setup.episodes[4].id.clone());
    f.media_files.store.lock().await.push(shared);
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            format!(
                "match if {{ input.subject.episode_id == {:?} }}",
                setup.episodes[2].id
            ),
            0,
        )
        .await;
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 0);
    assert_eq!(report.held, 1, "{report:?}");
    assert!(setup.shows.episodes.lock().await[2].monitored);
    assert!(
        f.root
            .join("Emberfall/Season 01/Emberfall - S01E01.mkv")
            .exists()
    );
}

#[tokio::test]
async fn lifecycle_scope_missing_episode_never_falls_back_to_show() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            format!(
                "match if {{ input.subject.episode_id == {:?} }}",
                setup.episodes[3].id
            ),
            0,
        )
        .await;
    setup
        .shows
        .episodes
        .lock()
        .await
        .retain(|episode| episode.id != setup.episodes[3].id);
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 0);
    assert_eq!(f.remaining_file_ids().await.len(), 6);
    assert!(
        f.app
            .services
            .catalog
            .titles
            .get_by_id(&f.title_id)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn lifecycle_scope_failed_unmonitor_preserves_files_and_retry_rechecks_them() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            format!(
                "match if {{ input.subject.episode_id == {:?}; input.facts.monitored }}",
                setup.episodes[3].id
            ),
            0,
        )
        .await;
    *setup.shows.fail_monitoring.lock().await = true;
    let first = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(first.executed, 0);
    assert_eq!(f.remaining_file_ids().await.len(), 6);
    assert!(setup.shows.episodes.lock().await[3].monitored);
    let runs = setup.evaluation.all_action_runs().await;
    assert!(
        runs[0]
            .error
            .as_deref()
            .unwrap()
            .contains("monitoring failure")
    );
    *setup.shows.fail_monitoring.lock().await = false;
    setup.evaluation.begin_next_evaluation().await;
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 1, "{report:?}");
    assert_eq!(f.remaining_file_ids().await.len(), 5);
}

/// A deletion journal an earlier build wrote holds each file's whole-file
/// hash, a proof this build does not read. A resumed run prepares the plan
/// again for a file that still holds that hash, and deletes it; a file whose
/// content was replaced keeps its plan, is refused, and it and every other
/// file stay. The first pass is stopped at the unlink by a folder that
/// refuses writes, so its plan is saved in the journal.
#[cfg(unix)]
#[tokio::test]
async fn an_earlier_deletion_plan_converges_and_refuses_a_replaced_file() {
    use crate::LifecycleActionRunRepository;
    use std::os::unix::fs::PermissionsExt;
    for replaced in [false, true] {
        let setup = scoped_lifecycle_fixture().await;
        let f = &setup.fixture;
        setup
            .rule(
                scryer_domain::LifecycleRuleSubjectKind::Episode,
                format!(
                    "match if {{ input.subject.episode_id == {:?} }}",
                    setup.episodes[3].id
                ),
                0,
            )
            .await;
        let season = f.root.join("Emberfall/Season 01");
        let writable = std::fs::metadata(&season).unwrap().permissions();
        std::fs::set_permissions(&season, std::fs::Permissions::from_mode(0o555)).unwrap();
        let first = f.app.run_every_rule_action_pass_for_tests().await;
        std::fs::set_permissions(&season, writable).unwrap();
        assert_eq!(first.unwrap().executed, 0);

        let mut run =
            crate::lib_tests::deletion_runs(setup.evaluation.all_action_runs().await).remove(0);
        let mut detail: serde_json::Value = serde_json::from_str(&run.detail).unwrap();
        let mut planned = Vec::new();
        for file in detail["files"].as_array_mut().unwrap() {
            for path in file["plan"]["paths"].as_array_mut().unwrap() {
                let target = std::path::PathBuf::from(path["path"].as_str().unwrap());
                let bytes = std::fs::read(&target).unwrap();
                path["proof"] =
                    serde_json::json!(format!("content:{}", blake3::hash(&bytes).to_hex()));
                planned.push(target);
            }
        }
        assert!(!planned.is_empty());
        run.detail = detail.to_string();
        setup.evaluation.finish_action_run(&run).await.unwrap();
        if replaced {
            for target in &planned {
                std::fs::write(target, b"replaced synthetic content of another length").unwrap();
            }
        }

        setup.evaluation.begin_next_evaluation().await;
        let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
        if replaced {
            assert_eq!(report.executed, 0, "{report:?}");
            assert_eq!(f.remaining_file_ids().await.len(), 6);
            for target in &planned {
                assert_eq!(
                    std::fs::read(target).unwrap(),
                    b"replaced synthetic content of another length"
                );
            }
        } else {
            assert_eq!(report.executed, 1, "{report:?}");
            assert_eq!(f.remaining_file_ids().await.len(), 5);
            for target in &planned {
                assert!(!target.exists(), "{}", target.display());
            }
        }
    }
}

#[tokio::test]
async fn lifecycle_season_failed_unmonitor_holds_when_its_subject_changed() {
    // The season unmonitor writes the season flag, then fails on its
    // episodes. The subject no longer equals the recorded before-state, so the
    // retry holds rather than replaying, and every file stays.
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Season,
            "match if { input.subject.season_number == 1 }".into(),
            0,
        )
        .await;
    *setup.shows.fail_monitoring.lock().await = true;
    let first = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(first.executed, 0);
    assert_eq!(f.remaining_file_ids().await.len(), 6);
    *setup.shows.fail_monitoring.lock().await = false;
    setup.evaluation.begin_next_evaluation().await;
    let held = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(held.executed, 0, "{held:?}");
    assert_eq!(held.held, 1, "{held:?}");
    assert_eq!(f.remaining_file_ids().await.len(), 6);

    // An episode subject whose failed attempt changed nothing replays.
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            format!(
                "match if {{ input.subject.episode_id == {:?} }}",
                setup.episodes[3].id
            ),
            0,
        )
        .await;
    *setup.shows.fail_monitoring.lock().await = true;
    f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    *setup.shows.fail_monitoring.lock().await = false;
    setup.evaluation.begin_next_evaluation().await;
    let replayed = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(replayed.executed, 1, "{replayed:?}");
    assert_eq!(f.remaining_file_ids().await.len(), 5);
}

async fn append_lifecycle_safety_holds(setup: &ScopedLifecycleFixture) {
    use crate::LifecycleActionRunRepository;
    let checkpoint_run = setup.evaluation.all_action_runs().await.remove(0);
    for index in 0..101 {
        let mut held = checkpoint_run.clone();
        held.id = format!("later-hold-{index}");
        held.idempotency_key = format!("hold:{}", held.id);
        held.status = scryer_domain::LifecycleActionRunStatus::Held;
        held.hold_reason = Some("active_playback".into());
        held.error = None;
        held.detail = "{}".into();
        held.started_at = checkpoint_run.started_at + chrono::Duration::microseconds(index + 1);
        held.finished_at = Some(held.started_at);
        setup.evaluation.start_action_run(&held).await.unwrap();
    }
    let unmonitor_steps = setup.evaluation.action_steps_with_id("unmonitor").await;
    assert_eq!(unmonitor_steps.len(), 1);
    assert_eq!(
        unmonitor_steps[0].attempt, 1,
        "safety holds do not spend mutation attempts"
    );
}

#[tokio::test]
async fn lifecycle_scope_partial_preview_failure_records_each_file_and_preserves_shared_sidecars() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    let outside = tempfile::tempdir().unwrap();
    let outside_path = outside.path().join("outside.mkv");
    std::fs::write(&outside_path, b"outside").unwrap();
    let rejected = f
        .insert_media_file_row(&outside_path.to_string_lossy(), Some(&setup.episodes[3].id))
        .await;
    let sidecar = f.root.join("Emberfall/Season 01/season.nfo");
    std::fs::write(&sidecar, b"shared season metadata").unwrap();
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            format!(
                "match if {{ input.subject.episode_id == {:?} }}",
                setup.episodes[3].id
            ),
            0,
        )
        .await;
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 0);
    assert!(outside_path.exists());
    assert!(sidecar.exists());
    assert!(
        !f.root
            .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
            .exists()
    );
    assert!(f.remaining_file_ids().await.contains(&rejected));
    let runs = crate::lib_tests::deletion_runs(setup.evaluation.all_action_runs().await);
    let detail: serde_json::Value = serde_json::from_str(&runs[0].detail).unwrap();
    let outcomes = detail["files"].as_array().unwrap();
    assert_eq!(
        outcomes
            .iter()
            .filter(|file| file["completed"] == true)
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|file| file["error"].is_string())
            .count(),
        1
    );
}

#[tokio::test]
async fn lifecycle_scope_crash_after_unmonitor_and_disk_removal_resumes_catalog_cleanup() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup.rule(scryer_domain::LifecycleRuleSubjectKind::Episode,
        format!("match if {{ input.subject.episode_id == {:?}; input.facts.monitored; input.facts.has_file }}", setup.episodes[3].id), 0).await;
    *setup.shows.fail_monitoring.lock().await = true;
    f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    *setup.shows.fail_monitoring.lock().await = false;
    f.app
        .set_episode_monitored(&f.admin, &setup.episodes[3].id, false)
        .await
        .unwrap();
    // Crash window: the approved video was removed, but its catalog row and
    // completion flag were not persisted. The next lease uses the saved plan.
    std::fs::remove_file(f.root.join("Emberfall/Season 01/Emberfall - S01E02.mkv")).unwrap();
    let candidate = setup.evaluation.all_candidates().await.remove(0);
    append_lifecycle_safety_holds(&setup).await;
    setup
        .evaluation
        .strand_as_executing(&candidate.id, Utc::now() - chrono::Duration::hours(2))
        .await;
    f.app.run_lifecycle_rule_evaluation_job().await.unwrap();
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 1, "{report:?}");
    assert_eq!(f.remaining_file_ids().await.len(), 5);
    assert_eq!(setup.evaluation.all_candidates().await.len(), 1);
}

#[tokio::test]
async fn lifecycle_scope_preview_targets_are_exact_and_sibling_grace_is_independent() {
    use crate::lifecycle_rules::{
        LifecyclePreviewRequest, LifecyclePreviewSelection, LifecyclePreviewSource,
    };
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup.shows.episodes.lock().await[3].monitored = false;
    let rule = setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            "match if { input.subject.season_number == 1; input.facts.monitored }".into(),
            7,
        )
        .await;
    let first = setup.evaluation.all_candidates().await.remove(0);
    setup.shows.episodes.lock().await[3].monitored = true;
    f.app.run_lifecycle_rule_evaluation_job().await.unwrap();
    let rows = setup.evaluation.all_candidates().await;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows.iter()
            .find(|row| row.id == first.id)
            .unwrap()
            .first_matched_at,
        first.first_matched_at
    );
    assert_eq!(
        rows.iter().find(|row| row.id == first.id).unwrap().due_at,
        first.due_at
    );
    let sibling = rows.iter().find(|row| row.id != first.id).unwrap();
    assert_eq!(sibling.match_generation, 1);
    assert!(sibling.first_matched_at > first.first_matched_at);
    let preview = f
        .app
        .preview_lifecycle_rule(
            &f.admin,
            LifecyclePreviewRequest {
                source: LifecyclePreviewSource::Stored {
                    rule_set_id: rule.clone(),
                },
                selection: LifecyclePreviewSelection::Subjects {
                    title_ids: vec![f.title_id.clone()],
                    subject_ids: vec![setup.episodes[3].id.clone()],
                },
            },
        )
        .await
        .unwrap();
    assert_eq!(preview.titles.len(), 1);
    assert_eq!(preview.titles[0].subject_id, setup.episodes[3].id);
    assert_eq!(preview.titles[0].due_at, Some(sibling.due_at));
    assert!(!preview.titles[0].due_at_is_estimate);
    f.app
        .exclude_lifecycle_scoped_subject(
            &f.admin,
            &f.title_id,
            scryer_domain::LifecycleRuleSubjectKind::Season,
            &setup.seasons[1].id,
            Some(rule.clone()),
            None,
        )
        .await
        .unwrap();
    let excluded = f
        .app
        .preview_lifecycle_rule(
            &f.admin,
            LifecyclePreviewRequest {
                source: LifecyclePreviewSource::Stored {
                    rule_set_id: rule.clone(),
                },
                selection: LifecyclePreviewSelection::Subjects {
                    title_ids: vec![f.title_id.clone()],
                    subject_ids: vec![setup.episodes[3].id.clone()],
                },
            },
        )
        .await
        .unwrap();
    assert!(excluded.titles[0].excluded);
    assert!(excluded.titles[0].due_at.is_none());
    let missing = f
        .app
        .preview_lifecycle_rule(
            &f.admin,
            LifecyclePreviewRequest {
                source: LifecyclePreviewSource::Stored { rule_set_id: rule },
                selection: LifecyclePreviewSelection::Subjects {
                    title_ids: vec![f.title_id.clone()],
                    subject_ids: vec!["missing".into()],
                },
            },
        )
        .await;
    assert!(missing.is_err());
}

#[tokio::test]
async fn lifecycle_scope_anime_specials_and_missing_files_keep_parent_records() {
    let setup = scoped_lifecycle_fixture_for(MediaFacet::Anime).await;
    let f = &setup.fixture;
    setup.shows.episodes.lock().await[0].absolute_number = Some("100".into());
    std::fs::remove_file(f.root.join("Emberfall/Season 00/Emberfall - S00E01.mkv")).unwrap();
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Season,
            "match if { input.subject.season_number == 0 }".into(),
            0,
        )
        .await;
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 1, "{report:?}");
    assert_eq!(f.remaining_file_ids().await.len(), 4);
    assert_eq!(setup.shows.episodes.lock().await.len(), 6);
    assert_eq!(setup.shows.collections.lock().await.len(), 3);
    assert!(
        f.app
            .services
            .catalog
            .titles
            .get_by_id(&f.title_id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        f.root
            .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
            .exists()
    );
}

#[tokio::test]
async fn lifecycle_scope_season_failed_propagation_preserves_every_file() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Season,
            "match if { input.subject.season_number == 1 }".into(),
            0,
        )
        .await;
    *setup.shows.fail_monitoring.lock().await = true;
    let report = f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(report.executed, 0);
    assert_eq!(f.remaining_file_ids().await.len(), 6);
    assert!(
        setup.shows.episodes.lock().await[2..4]
            .iter()
            .all(|episode| episode.monitored)
    );
    assert!(
        f.root
            .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
            .exists()
    );
}

#[tokio::test]
async fn lifecycle_scope_overlapping_episode_and_season_rules_preserve_other_seasons() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Episode,
            format!(
                "match if {{ input.subject.episode_id == {:?}; input.facts.monitored }}",
                setup.episodes[3].id
            ),
            0,
        )
        .await;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Season,
            "match if { input.subject.season_number == 1; input.facts.monitored }".into(),
            0,
        )
        .await;
    f.app.run_every_rule_action_pass_for_tests().await.unwrap();
    assert_eq!(f.remaining_file_ids().await.len(), 4);
    assert!(
        f.root
            .join("Emberfall/Season 02/Emberfall - S02E02.mkv")
            .exists()
    );
    assert!(
        f.app
            .services
            .catalog
            .titles
            .get_by_id(&f.title_id)
            .await
            .unwrap()
            .is_some()
    );
    let completed: Vec<String> = setup
        .evaluation
        .all_action_runs()
        .await
        .into_iter()
        .flat_map(|run| {
            let detail: serde_json::Value = serde_json::from_str(&run.detail).unwrap();
            detail["files"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|file| file["completed"] == true)
                .map(|file| file["file_id"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(completed.len(), 2);
    assert_eq!(completed.iter().collect::<HashSet<_>>().len(), 2);
}

#[tokio::test]
async fn lifecycle_scope_newly_discovered_future_episodes_inherit_unmonitored_season() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    setup
        .rule(
            scryer_domain::LifecycleRuleSubjectKind::Season,
            "match if { input.subject.season_number == 1 }".into(),
            0,
        )
        .await;
    assert_eq!(
        f.app
            .run_every_rule_action_pass_for_tests()
            .await
            .unwrap()
            .executed,
        1
    );
    let title = f
        .app
        .services
        .catalog
        .titles
        .get_by_id(&f.title_id)
        .await
        .unwrap()
        .unwrap();
    let seasons = vec![SeasonMetadata {
        tvdb_id: 101,
        tmdb_id: None,
        number: 1,
        label: "Season 1".into(),
        episode_type: "official".into(),
        poster_url: None,
    }];
    let episodes = vec![EpisodeMetadata {
        tvdb_id: 10103,
        tmdb_id: None,
        episode_number: 3,
        name: "Future episode".into(),
        aired: "2099-01-01".into(),
        runtime_minutes: 24,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: "3".into(),
        contiguous_absolute_number: None,
        season_number: 1,
        image_url: String::new(),
    }];
    f.app
        .create_series_seasons_and_episodes(&title, &seasons, &episodes, &[], &[])
        .await;
    let episodes = setup.shows.episodes.lock().await;
    let future = episodes
        .iter()
        .find(|episode| episode.tvdb_id.as_deref() == Some("10103"))
        .expect("new episode");
    assert!(!future.monitored);
    assert_eq!(future.collection_id.as_ref(), Some(&setup.seasons[1].id));
    assert!(title.monitored);
}

impl EpisodeDeleteFixture {
    /// Every title-deleted event recorded for this fixture's title.
    async fn title_deleted_events(&self) -> Vec<scryer_domain::TitleDeletedEventData> {
        self.app
            .services
            .events
            .domain_events
            .list(&scryer_domain::DomainEventFilter {
                event_types: Some(vec![scryer_domain::DomainEventType::TitleDeleted]),
                limit: 50,
                ..scryer_domain::DomainEventFilter::default()
            })
            .await
            .expect("list title-deleted events")
            .into_iter()
            .filter(|event| event.title_id.as_deref() == Some(self.title_id.as_str()))
            .filter_map(|event| match event.payload {
                DomainEventPayload::TitleDeleted(data) => Some(data),
                _ => None,
            })
            .collect()
    }

    /// Two tracked episode files and an untracked sidecar inside the title
    /// folder, plus an unrelated file in a sibling folder of the same root.
    /// Returns the tracked paths, sorted, and the unrelated file.
    async fn seed_title_files_and_bystander(&self) -> (Vec<String>, PathBuf) {
        self.add_episode_file("Emberfall/Season 01/Emberfall - S01E01.mkv", "episode-1")
            .await;
        self.add_episode_file("Emberfall/Season 01/Emberfall - S01E02.mkv", "episode-2")
            .await;
        std::fs::write(
            self.root
                .join("Emberfall/Season 01/Emberfall - S01E01.en.srt"),
            b"subtitle",
        )
        .expect("write sidecar");
        let bystander = self.root.join("Brightwater/Brightwater - S01E01.mkv");
        std::fs::create_dir_all(bystander.parent().unwrap()).expect("create bystander folder");
        std::fs::write(&bystander, b"video").expect("write bystander file");

        let mut tracked = vec![
            self.root
                .join("Emberfall/Season 01/Emberfall - S01E01.mkv")
                .to_string_lossy()
                .to_string(),
            self.root
                .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
                .to_string_lossy()
                .to_string(),
        ];
        tracked.sort();
        (tracked, bystander)
    }
}

#[tokio::test]
async fn delete_title_from_disk_reports_the_tracked_files_it_removed() {
    let fixture = seed_episode_delete_fixture().await;
    let (tracked, bystander) = fixture.seed_title_files_and_bystander().await;
    let preview = fixture
        .app
        .preview_delete_title_files(&fixture.admin, &fixture.title_id)
        .await
        .expect("preview title delete");
    assert_eq!(preview.media_count as usize, tracked.len());

    fixture
        .app
        .delete_title(
            &fixture.admin,
            &fixture.title_id,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
        )
        .await
        .expect("delete title with files");

    let events = fixture.title_deleted_events().await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].deleted_paths, tracked);
    // What the event names is what the existing delete removed ...
    for path in &events[0].deleted_paths {
        assert!(!Path::new(path).exists(), "{path} should be gone");
    }
    // ... and nothing outside the title's folder was touched.
    assert!(bystander.exists(), "unrelated file must be preserved");
}

#[tokio::test]
async fn delete_title_from_catalog_only_reports_no_deleted_paths() {
    let fixture = seed_episode_delete_fixture().await;
    let (tracked, bystander) = fixture.seed_title_files_and_bystander().await;

    fixture
        .app
        .delete_title(&fixture.admin, &fixture.title_id, false, None)
        .await
        .expect("delete title from catalog");

    let events = fixture.title_deleted_events().await;
    assert_eq!(events.len(), 1);
    assert!(events[0].deleted_paths.is_empty());
    for path in &tracked {
        assert!(Path::new(path).exists(), "{path} stays on disk");
    }
    assert!(bystander.exists());
}

#[tokio::test]
async fn delete_titles_job_from_disk_reports_the_tracked_files_it_removed() {
    let fixture = seed_episode_delete_fixture().await;
    let (tracked, bystander) = fixture.seed_title_files_and_bystander().await;
    let preview = fixture
        .app
        .preview_delete_title_files(&fixture.admin, &fixture.title_id)
        .await
        .expect("preview title delete");

    let accepted = fixture
        .app
        .start_delete_titles_job(
            &fixture.admin,
            DeleteTitlesJobRequest {
                items: vec![DeleteTitlesJobItem {
                    title_id: fixture.title_id.clone(),
                    preview_fingerprint: Some(preview.fingerprint.clone()),
                }],
                delete_files_on_disk: true,
                typed_confirmation: None,
            },
        )
        .await
        .expect("start title deletion job");
    let run_id = accepted.job_run.id.clone();
    let run = wait_for(
        "the title deletion job to reach a terminal status",
        || async {
            fixture
                .app
                .list_job_runs(&fixture.admin, JobKey::TitleDeletion, 10)
                .await
                .expect("list title deletion runs")
                .into_iter()
                .find(|run| run.id == run_id && run.status.is_terminal())
        },
    )
    .await;
    assert_eq!(run.status, JobRunStatus::Completed);

    let events = fixture.title_deleted_events().await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].deleted_paths, tracked);
    for path in &events[0].deleted_paths {
        assert!(!Path::new(path).exists(), "{path} should be gone");
    }
    assert!(bystander.exists(), "unrelated file must be preserved");
}

#[tokio::test]
async fn delete_titles_job_spanning_two_libraries_removes_only_the_selected_titles() {
    let fixture = seed_episode_delete_fixture().await;
    let (series_tracked, bystander) = fixture.seed_title_files_and_bystander().await;

    // A movie in the movie library, under its own root.
    let movie_root = fixture.root.with_file_name("movies");
    std::fs::create_dir_all(&movie_root).expect("create movie root");
    update_default_library_roots(
        &fixture.app,
        &fixture.admin,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movie_root, true)],
    )
    .await
    .expect("save movie roots");
    let add_movie = |name: &str| NewTitle {
        name: name.into(),
        facet: MediaFacet::Movie,
        monitored: true,
        ..Default::default()
    };
    let movie = fixture
        .app
        .add_title(&fixture.admin, add_movie("Kestrel Point"))
        .await
        .expect("create selected movie");
    let kept_movie = fixture
        .app
        .add_title(&fixture.admin, add_movie("Lanternfall"))
        .await
        .expect("create unselected movie");
    let series_library_id = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&fixture.title_id)
        .await
        .expect("read series")
        .expect("series exists")
        .library_id;
    assert_ne!(movie.library_id, series_library_id);

    let mut movie_file = String::new();
    let mut kept_movie_file = PathBuf::new();
    for (title, folder) in [
        (&movie, "Kestrel Point (2026)"),
        (&kept_movie, "Lanternfall (2026)"),
    ] {
        let dir = movie_root.join(folder);
        std::fs::create_dir_all(&dir).expect("create movie folder");
        let path = dir.join(format!("{folder}.mkv"));
        std::fs::write(&path, b"video").expect("write movie file");
        fixture
            .app
            .services
            .catalog
            .titles
            .set_folder_path(&title.id, &dir.to_string_lossy())
            .await
            .expect("record movie folder");
        fixture
            .app
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 5,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("insert movie file");
        if title.id == movie.id {
            movie_file = path.to_string_lossy().to_string();
        } else {
            kept_movie_file = path;
        }
    }

    let mut items = Vec::new();
    for title_id in [&fixture.title_id, &movie.id] {
        let preview = fixture
            .app
            .preview_delete_title_files(&fixture.admin, title_id)
            .await
            .expect("preview title delete");
        items.push(DeleteTitlesJobItem {
            title_id: title_id.clone(),
            preview_fingerprint: Some(preview.fingerprint),
        });
    }
    let accepted = fixture
        .app
        .start_delete_titles_job(
            &fixture.admin,
            DeleteTitlesJobRequest {
                items,
                delete_files_on_disk: true,
                typed_confirmation: None,
            },
        )
        .await
        .expect("start cross-library deletion job");
    let run_id = accepted.job_run.id.clone();
    let run = wait_for(
        "the title deletion job to reach a terminal status",
        || async {
            fixture
                .app
                .list_job_runs(&fixture.admin, JobKey::TitleDeletion, 10)
                .await
                .expect("list title deletion runs")
                .into_iter()
                .find(|run| run.id == run_id && run.status.is_terminal())
        },
    )
    .await;
    assert_eq!(run.status, JobRunStatus::Completed);

    for path in series_tracked.iter().chain([&movie_file]) {
        assert!(!Path::new(path).exists(), "{path} should be gone");
    }
    assert!(bystander.exists(), "unrelated file must be preserved");
    assert!(
        kept_movie_file.exists(),
        "an unselected title's file must be preserved"
    );
    let titles = &fixture.app.services.catalog.titles;
    assert!(titles.get_by_id(&fixture.title_id).await.unwrap().is_none());
    assert!(titles.get_by_id(&movie.id).await.unwrap().is_none());
    assert!(
        titles.get_by_id(&kept_movie.id).await.unwrap().is_some(),
        "an unselected title stays in the catalog"
    );
}

#[tokio::test]
async fn delete_title_from_disk_omits_tracked_files_outside_the_title_folder() {
    let fixture = seed_episode_delete_fixture().await;
    let (tracked, bystander) = fixture.seed_title_files_and_bystander().await;
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(
            &fixture.title_id,
            fixture.root.join("Emberfall").to_string_lossy().as_ref(),
        )
        .await
        .expect("set title folder");
    // Catalogued for this title, but outside the folder the delete removes.
    let stray = fixture
        .root
        .join("Stray Imports/Emberfall - S01E03.mkv")
        .to_string_lossy()
        .to_string();
    std::fs::create_dir_all(Path::new(&stray).parent().unwrap()).expect("create stray folder");
    std::fs::write(&stray, b"video").expect("write stray file");
    fixture
        .insert_media_file_row(&stray, Some("episode-3"))
        .await;

    let preview = fixture
        .app
        .preview_delete_title_files(&fixture.admin, &fixture.title_id)
        .await
        .expect("preview title delete");
    fixture
        .app
        .delete_title(
            &fixture.admin,
            &fixture.title_id,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.fingerprint.clone(),
                typed_confirmation: None,
            }),
        )
        .await
        .expect("delete title with files");

    let events = fixture.title_deleted_events().await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].deleted_paths, tracked);
    for path in &events[0].deleted_paths {
        assert!(!Path::new(path).exists(), "{path} should be gone");
    }
    assert!(!events[0].deleted_paths.contains(&stray));
    assert!(Path::new(&stray).exists(), "file outside the folder stays");
    assert!(bystander.exists(), "unrelated file must be preserved");
}

impl EpisodeDeleteFixture {
    /// Create a file on disk with `contents` and catalog it with `role`, linked
    /// to every episode in `episode_ids` (none for a movie file).
    async fn add_file_with_role(
        &self,
        relative_path: &str,
        episode_ids: &[&str],
        role: MediaFileRole,
        contents: &[u8],
    ) -> String {
        let path = self.root.join(relative_path);
        std::fs::create_dir_all(path.parent().expect("file parent")).expect("create parent");
        std::fs::write(&path, contents).expect("write media file");
        let file_id = self
            .insert_media_file_row(&path.to_string_lossy(), episode_ids.first().copied())
            .await;
        for episode_id in episode_ids.iter().skip(1) {
            self.media_files
                .link_additional_episode(&file_id, episode_id)
                .await;
        }
        for row in self
            .media_files
            .store
            .lock()
            .await
            .iter_mut()
            .filter(|row| row.id == file_id)
        {
            row.role = role;
        }
        file_id
    }

    /// Delete one file from disk through the operator's single-file path.
    async fn delete_single_file_from_disk(&self, file_id: &str) -> AppResult<()> {
        let preview = self
            .app
            .preview_delete_media_file(&self.admin, file_id)
            .await
            .expect("preview single file delete");
        self.app
            .delete_media_file(
                &self.admin,
                file_id,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: preview.fingerprint,
                    typed_confirmation: None,
                }),
                None,
            )
            .await
            .map(|_| ())
    }

    /// Each remaining row's role, keyed by file id and episode id.
    async fn roles(&self) -> Vec<(String, Option<String>, MediaFileRole)> {
        let mut roles = self
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title_id)
            .await
            .expect("list media files")
            .into_iter()
            .map(|file| (file.id, file.episode_id, file.role))
            .collect::<Vec<_>>();
        roles.sort_by(|left, right| (&left.0, &left.1).cmp(&(&right.0, &right.1)));
        roles
    }

    async fn role_of(&self, file_id: &str) -> Vec<MediaFileRole> {
        self.roles()
            .await
            .into_iter()
            .filter(|(id, _, _)| id == file_id)
            .map(|(_, _, role)| role)
            .collect()
    }
}

#[tokio::test]
async fn deleting_a_primary_leaves_the_sole_additional_file_of_its_episode_additional() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"second cut bytes",
        )
        .await;
    let other_episode = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E02.mkv",
            &["episode-2"],
            MediaFileRole::Additional,
            b"other episode bytes",
        )
        .await;
    let bystander = fixture.root.join("Emberfall/Season 01/notes.txt");
    std::fs::write(&bystander, b"bystander").expect("write bystander");

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete primary");

    assert!(
        !fixture
            .root
            .join("Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv")
            .exists()
    );
    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional],
        "only the operator makes a file Primary"
    );
    assert_eq!(
        fixture.role_of(&other_episode).await,
        vec![MediaFileRole::Additional],
        "a file of another episode keeps its role"
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv")
        )
        .expect("additional file stays on disk"),
        b"second cut bytes"
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
        )
        .expect("other episode file stays on disk"),
        b"other episode bytes"
    );
    assert_eq!(
        std::fs::read(&bystander).expect("bystander stays on disk"),
        b"bystander"
    );
}

#[tokio::test]
async fn deleting_a_primary_leaves_two_remaining_additional_files_untouched() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let second = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"second cut",
        )
        .await;
    let third = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - third cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"third cut",
        )
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete primary");

    assert_eq!(
        fixture.role_of(&second).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        fixture.role_of(&third).await,
        vec![MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn deleting_a_primary_leaves_another_episodes_additional_file_untouched() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"episode one",
        )
        .await;
    let other_episode = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E02.mkv",
            &["episode-2"],
            MediaFileRole::Additional,
            b"episode two",
        )
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete primary");

    assert_eq!(
        fixture.role_of(&other_episode).await,
        vec![MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn deleting_a_primary_leaves_an_additional_file_spanning_other_episodes_untouched() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"episode one",
        )
        .await;
    let double = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01-E02.mkv",
            &["episode-1", "episode-2"],
            MediaFileRole::Additional,
            b"double episode",
        )
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete primary");

    assert_eq!(
        fixture.role_of(&double).await,
        vec![MediaFileRole::Additional, MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn deleting_a_multi_episode_primary_leaves_an_additional_file_with_the_same_episodes_additional()
 {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01-E02 - first cut.mkv",
            &["episode-1", "episode-2"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01-E02 - second cut.mkv",
            &["episode-1", "episode-2"],
            MediaFileRole::Additional,
            b"second cut",
        )
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete primary");

    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional, MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn failed_primary_delete_promotes_nothing() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"second cut",
        )
        .await;
    fixture
        .media_files
        .fail_delete_media_file("injected catalog delete failure")
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect_err("the catalog delete fails");

    assert_eq!(
        fixture.role_of(&primary).await,
        vec![MediaFileRole::Primary]
    );
    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv")
        )
        .expect("additional file stays on disk"),
        b"second cut"
    );
}

#[tokio::test]
async fn deleting_a_movie_primary_leaves_the_sole_additional_file_additional() {
    let fixture = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall (2026)/Emberfall 1080p.mkv",
            &[],
            MediaFileRole::Primary,
            b"movie 1080p",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall (2026)/Emberfall 2160p.mkv",
            &[],
            MediaFileRole::Additional,
            b"movie 2160p",
        )
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete movie primary");

    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional],
        "a movie's Additional file waits for the operator to choose a Primary"
    );
    assert_eq!(
        std::fs::read(fixture.root.join("Emberfall (2026)/Emberfall 2160p.mkv"))
            .expect("additional movie file stays on disk"),
        b"movie 2160p"
    );
}

#[tokio::test]
async fn housekeeping_leaves_a_movie_additional_file_additional() {
    let fixture = seed_episode_delete_fixture_for(MediaFacet::Movie).await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall (2026)/Emberfall 1080p.mkv",
            &[],
            MediaFileRole::Primary,
            b"movie 1080p",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall (2026)/Emberfall 2160p.mkv",
            &[],
            MediaFileRole::Additional,
            b"movie 2160p",
        )
        .await;
    std::fs::remove_file(fixture.root.join("Emberfall (2026)/Emberfall 1080p.mkv"))
        .expect("remove the primary externally");

    fixture
        .run_housekeeping_over(&[&primary, &additional])
        .await;

    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        std::fs::read(fixture.root.join("Emberfall (2026)/Emberfall 2160p.mkv"))
            .expect("additional movie file stays on disk"),
        b"movie 2160p"
    );
}

impl EpisodeDeleteFixture {
    /// Record a series movie of this title linked to `episode_id`, the way
    /// metadata places a movie between episodes. Returns the link id.
    async fn link_series_movie_to_episode(&self, episode_id: &str) -> String {
        let mut link =
            test_series_movie_link(&self.title_id, "Emberfall Movie", Some(2026), None, None);
        link.linked_episode_id = Some(episode_id.to_string());
        self.app
            .services
            .catalog
            .shows
            .upsert_series_movie_link(link)
            .await
            .expect("record series movie link")
            .id
    }

    /// Mark every row of `file_id` as a file of the series movie `link_id`.
    async fn mark_series_movie_file(&self, file_id: &str, link_id: &str) {
        for row in self
            .media_files
            .store
            .lock()
            .await
            .iter_mut()
            .filter(|row| row.id == file_id)
        {
            row.series_movie_link_ids = vec![link_id.to_string()];
        }
    }

    /// A series movie Primary and Additional file pair for `episode_id`, as
    /// the series movie import leaves them.
    async fn add_series_movie_pair(&self, episode_id: &str) -> (String, String) {
        let link_id = self.link_series_movie_to_episode(episode_id).await;
        let primary = self
            .add_file_with_role(
                "Emberfall/Specials/Emberfall Movie 1080p.mkv",
                &[episode_id],
                MediaFileRole::Primary,
                b"series movie 1080p",
            )
            .await;
        let additional = self
            .add_file_with_role(
                "Emberfall/Specials/Emberfall Movie 2160p.mkv",
                &[episode_id],
                MediaFileRole::Additional,
                b"series movie 2160p",
            )
            .await;
        self.mark_series_movie_file(&primary, &link_id).await;
        self.mark_series_movie_file(&additional, &link_id).await;
        (primary, additional)
    }
}

#[tokio::test]
async fn deleting_a_series_movie_primary_leaves_its_additional_file_additional() {
    let fixture = seed_episode_delete_fixture().await;
    let (primary, additional) = fixture.add_series_movie_pair("episode-movie").await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete series movie primary");

    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Specials/Emberfall Movie 2160p.mkv")
        )
        .expect("additional series movie file stays on disk"),
        b"series movie 2160p"
    );
}

#[tokio::test]
async fn deleting_the_primary_of_an_episode_a_series_movie_is_linked_to_does_not_promote() {
    let fixture = seed_episode_delete_fixture().await;
    // No file carries the link itself; the episode being a series movie's
    // linked episode is enough to keep promotion away.
    fixture.link_series_movie_to_episode("episode-movie").await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Specials/Emberfall - S00E01 - first cut.mkv",
            &["episode-movie"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall/Specials/Emberfall - S00E01 - second cut.mkv",
            &["episode-movie"],
            MediaFileRole::Additional,
            b"second cut",
        )
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete primary");

    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn an_ordinary_episodes_additional_file_stays_additional_beside_a_series_movie() {
    let fixture = seed_episode_delete_fixture().await;
    let (_, movie_additional) = fixture.add_series_movie_pair("episode-movie").await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"second cut",
        )
        .await;

    fixture
        .delete_single_file_from_disk(&primary)
        .await
        .expect("delete episode primary");

    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        fixture.role_of(&movie_additional).await,
        vec![MediaFileRole::Additional],
        "the series movie's files are untouched"
    );
}

#[tokio::test]
async fn bulk_delete_leaves_a_surviving_series_movie_additional_file_additional() {
    let fixture = seed_episode_delete_fixture().await;
    let link_id = fixture.link_series_movie_to_episode("episode-movie").await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Specials/Emberfall Movie 1080p.mkv",
            &["episode-movie"],
            MediaFileRole::Primary,
            b"series movie 1080p",
        )
        .await;
    // Outside every root, so its delete preview fails and it survives.
    let survivor = fixture
        .insert_media_file_row_with_role(
            "/definitely/not/a/root/Emberfall Movie 2160p.mkv",
            "episode-movie",
            MediaFileRole::Additional,
        )
        .await;
    fixture.mark_series_movie_file(&primary, &link_id).await;
    fixture.mark_series_movie_file(&survivor, &link_id).await;

    let run = fixture
        .bulk_delete_episode_files_from_disk(&["episode-movie"])
        .await;

    assert_eq!(run.status, JobRunStatus::Warning, "run: {run:?}");
    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&survivor).await,
        vec![MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn housekeeping_leaves_a_series_movie_additional_file_additional() {
    let fixture = seed_episode_delete_fixture().await;
    let (primary, additional) = fixture.add_series_movie_pair("episode-movie").await;
    std::fs::remove_file(
        fixture
            .root
            .join("Emberfall/Specials/Emberfall Movie 1080p.mkv"),
    )
    .expect("remove the primary externally");

    fixture
        .run_housekeeping_over(&[&primary, &additional])
        .await;

    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Specials/Emberfall Movie 2160p.mkv")
        )
        .expect("additional series movie file stays on disk"),
        b"series movie 2160p"
    );
}

impl EpisodeDeleteFixture {
    /// Catalog a row with `role` for `episode_id` without creating anything on
    /// disk.
    async fn insert_media_file_row_with_role(
        &self,
        file_path: &str,
        episode_id: &str,
        role: MediaFileRole,
    ) -> String {
        let file_id = self
            .insert_media_file_row(file_path, Some(episode_id))
            .await;
        for row in self
            .media_files
            .store
            .lock()
            .await
            .iter_mut()
            .filter(|row| row.id == file_id)
        {
            row.role = role;
        }
        file_id
    }

    /// Delete every file of `episode_ids` from disk through the bulk job and
    /// wait for the run to finish.
    async fn bulk_delete_episode_files_from_disk(&self, episode_ids: &[&str]) -> JobRun {
        let episode_ids = episode_ids
            .iter()
            .map(|episode_id| episode_id.to_string())
            .collect::<Vec<_>>();
        let preview = self
            .app
            .preview_delete_episode_files(&self.admin, &self.title_id, &episode_ids)
            .await
            .expect("preview bulk episode delete");
        let accepted = self
            .app
            .start_delete_episode_files_job(
                &self.admin,
                &self.title_id,
                &episode_ids,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: preview.preview.fingerprint.clone(),
                    typed_confirmation: None,
                }),
                None,
            )
            .await
            .expect("start bulk episode delete");
        self.wait_for_run(&accepted.job_run.id).await
    }

    /// Run housekeeping over `file_ids`, every one rooted at the fixture's
    /// library root.
    async fn run_housekeeping_over(&self, file_ids: &[&str]) {
        let rows = self
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(&self.title_id)
            .await
            .expect("list media files");
        let mut roots = Vec::new();
        for file_id in file_ids {
            let row = rows
                .iter()
                .find(|row| row.id == *file_id)
                .expect("housekeeping row");
            roots.push(crate::HousekeepingMediaFileRootRow {
                media_file_id: row.id.clone(),
                title_id: self.title_id.clone(),
                file_path: row.file_path.clone(),
                library_id: "synthetic-library".to_string(),
                root_paths: vec![self.root.to_string_lossy().to_string()],
            });
        }
        let housekeeping = TrackingHousekeepingRepo::default();
        *housekeeping.media_file_roots.lock().await = roots;
        let app = self
            .app
            .with_test_overrides(|services| services.with_housekeeping(Arc::new(housekeeping)));
        app.run_scheduled_housekeeping()
            .await
            .expect("run housekeeping");
    }
}

#[tokio::test]
async fn bulk_episode_delete_leaves_the_sole_surviving_additional_file_additional() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    // Outside every root, so its delete preview fails and it survives the
    // batch as the only other file of the episode.
    let survivor = fixture
        .insert_media_file_row_with_role(
            "/definitely/not/a/root/Emberfall - S01E01 - second cut.mkv",
            "episode-1",
            MediaFileRole::Additional,
        )
        .await;
    let other_episode = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E02.mkv",
            &["episode-2"],
            MediaFileRole::Primary,
            b"episode two",
        )
        .await;
    let bystander = fixture.root.join("Emberfall/Season 01/notes.txt");
    std::fs::write(&bystander, b"bystander").expect("write bystander");

    let run = fixture
        .bulk_delete_episode_files_from_disk(&["episode-1"])
        .await;

    assert_eq!(run.status, JobRunStatus::Warning, "run: {run:?}");
    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&survivor).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        fixture.role_of(&other_episode).await,
        vec![MediaFileRole::Primary],
        "an unselected episode's file keeps its role"
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
        )
        .expect("unselected file stays on disk"),
        b"episode two"
    );
    assert_eq!(
        std::fs::read(&bystander).expect("bystander stays on disk"),
        b"bystander"
    );
}

#[tokio::test]
async fn bulk_episode_delete_leaves_two_surviving_additional_files_additional() {
    let fixture = seed_episode_delete_fixture().await;
    fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let second = fixture
        .insert_media_file_row_with_role(
            "/definitely/not/a/root/Emberfall - S01E01 - second cut.mkv",
            "episode-1",
            MediaFileRole::Additional,
        )
        .await;
    let third = fixture
        .insert_media_file_row_with_role(
            "/definitely/not/a/root/Emberfall - S01E01 - third cut.mkv",
            "episode-1",
            MediaFileRole::Additional,
        )
        .await;

    let run = fixture
        .bulk_delete_episode_files_from_disk(&["episode-1"])
        .await;

    assert_eq!(run.status, JobRunStatus::Warning, "run: {run:?}");
    assert_eq!(
        fixture.role_of(&second).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        fixture.role_of(&third).await,
        vec![MediaFileRole::Additional]
    );
}

#[tokio::test]
async fn housekeeping_orphan_cleanup_leaves_the_sole_remaining_additional_file_additional() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let additional = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"second cut",
        )
        .await;
    let other_episode = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E02.mkv",
            &["episode-2"],
            MediaFileRole::Additional,
            b"episode two",
        )
        .await;
    std::fs::remove_file(
        fixture
            .root
            .join("Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv"),
    )
    .expect("remove the primary externally");

    fixture
        .run_housekeeping_over(&[&primary, &additional, &other_episode])
        .await;

    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&additional).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        fixture.role_of(&other_episode).await,
        vec![MediaFileRole::Additional],
        "another episode's additional file keeps its role"
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv")
        )
        .expect("additional file stays on disk"),
        b"second cut"
    );
    assert_eq!(
        std::fs::read(
            fixture
                .root
                .join("Emberfall/Season 01/Emberfall - S01E02.mkv")
        )
        .expect("other episode file stays on disk"),
        b"episode two"
    );
}

#[tokio::test]
async fn housekeeping_orphan_cleanup_leaves_two_remaining_additional_files_additional() {
    let fixture = seed_episode_delete_fixture().await;
    let primary = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv",
            &["episode-1"],
            MediaFileRole::Primary,
            b"first cut",
        )
        .await;
    let second = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - second cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"second cut",
        )
        .await;
    let third = fixture
        .add_file_with_role(
            "Emberfall/Season 01/Emberfall - S01E01 - third cut.mkv",
            &["episode-1"],
            MediaFileRole::Additional,
            b"third cut",
        )
        .await;
    std::fs::remove_file(
        fixture
            .root
            .join("Emberfall/Season 01/Emberfall - S01E01 - first cut.mkv"),
    )
    .expect("remove the primary externally");

    fixture
        .run_housekeeping_over(&[&primary, &second, &third])
        .await;

    assert!(fixture.role_of(&primary).await.is_empty());
    assert_eq!(
        fixture.role_of(&second).await,
        vec![MediaFileRole::Additional]
    );
    assert_eq!(
        fixture.role_of(&third).await,
        vec![MediaFileRole::Additional]
    );
}

/// Deletes of an explicit choice of files, over the fixture above.
#[path = "media_files_bulk_delete.rs"]
mod media_files_bulk_delete;

#[path = "after_file_delete.rs"]
mod after_file_delete;
