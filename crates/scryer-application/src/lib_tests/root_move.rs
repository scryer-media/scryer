//! US2 — "move titles to another root in the same library" — at the story
//! level, plus the verification-depth half of US9 that only shows up once a
//! preference has travelled all the way to a persisted per-file record.
//!
//! Everything here drives the use-case API (`preview_root_move`,
//! `start_root_move`, `resume_location_operation`, `run_root_move`) against real
//! directories and real files, so the assertions are about what ends up on disk
//! and in the catalog. The seam-level tests in `location::execution::tests` own
//! the cases that need an injected mover — a cross-filesystem copy cannot be
//! staged inside one temp directory, because the mover decides rename-vs-copy
//! from the actual device ids.

use super::*;
use std::assert_matches;

use crate::location::classify::{DestinationRequest, TitleLocationClass};
use crate::location::model::{
    LocationExecutionMode, LocationOperation, LocationOperationState, LocationOperationType,
    VerificationDepth,
};
use crate::location::operations::{RootMovePreviewRequest, StartRootMoveRequest, is_catalog_only};
use crate::location::preview::{PlanConfirmationRequest, PlanItemKind};
use crate::location::test_support::{
    InMemoryLocationOperationStore, queued_operation, title_boundary_cancel_check,
};

/// Two roots in one movie library, both real directories, with the operation
/// store the runner checkpoints through.
struct RootMoveFixture {
    app: AppUseCase,
    user: User,
    operations: Arc<InMemoryLocationOperationStore>,
    /// Activity's side of the operation: the runs the move opens and closes
    /// (FR-091).
    job_runs: Arc<RecordingJobRunRepo>,
    temp: tempfile::TempDir,
    root_a_id: String,
    root_b_id: String,
}

impl RootMoveFixture {
    async fn new() -> Self {
        let temp = tempfile::tempdir().expect("root move tempdir");
        let root_a = temp.path().join("root-a");
        let root_b = temp.path().join("root-b");
        std::fs::create_dir_all(&root_a).expect("create root a");
        std::fs::create_dir_all(&root_b).expect("create root b");

        let (app, user, _) =
            bootstrap_movie_scan_app(&root_a, Vec::new(), Arc::new(EmptySearchMetadataGateway))
                .await;
        let operations = Arc::new(InMemoryLocationOperationStore::new());
        let job_runs = Arc::new(RecordingJobRunRepo::default());
        let app = app.with_test_overrides({
            let operations = operations.clone();
            let job_runs = job_runs.clone();
            move |services| {
                services
                    .with_location_operation_repository(operations)
                    .with_job_runs(job_runs)
            }
        });

        let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
        let library = app
            .services
            .catalog
            .libraries
            .update(
                &library_id,
                "Movies".to_string(),
                "movies".to_string(),
                crate::lib_tests::with_stored_root_ids(
                    &app.services
                        .catalog
                        .libraries
                        .get_by_id(&library_id)
                        .await
                        .expect("library lookup")
                        .expect("library exists"),
                    vec![
                        LibraryRootDraft {
                            id: None,
                            path: root_a.to_string_lossy().to_string(),
                            is_default: true,
                        },
                        LibraryRootDraft {
                            id: None,
                            path: root_b.to_string_lossy().to_string(),
                            is_default: false,
                        },
                    ],
                ),
            )
            .await
            .expect("configure two roots");

        Self {
            root_a_id: library.roots[0].id.clone(),
            root_b_id: library.roots[1].id.clone(),
            app,
            user,
            operations,
            job_runs,
            temp,
        }
    }

    fn root_a(&self) -> PathBuf {
        self.temp.path().join("root-a")
    }

    fn root_b(&self) -> PathBuf {
        self.temp.path().join("root-b")
    }

    fn root_c(&self) -> PathBuf {
        self.temp.path().join("root-c")
    }

    fn library_id(&self) -> String {
        scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
    }

    /// A third configured root, so a selection can genuinely span more than one
    /// source root. The two existing roots are sent back with their ids, so
    /// they keep them (FR-078).
    async fn add_third_root(&self) -> String {
        let root_c = self.root_c();
        std::fs::create_dir_all(&root_c).expect("create root c");
        let library = self
            .app
            .services
            .catalog
            .libraries
            .update(
                &self.library_id(),
                "Movies".to_string(),
                "movies".to_string(),
                vec![
                    LibraryRootDraft {
                        id: Some(self.root_a_id.clone()),
                        path: self.root_a().to_string_lossy().to_string(),
                        is_default: true,
                    },
                    LibraryRootDraft {
                        id: Some(self.root_b_id.clone()),
                        path: self.root_b().to_string_lossy().to_string(),
                        is_default: false,
                    },
                    LibraryRootDraft {
                        id: None,
                        path: root_c.to_string_lossy().to_string(),
                        is_default: false,
                    },
                ],
            )
            .await
            .expect("configure a third root");
        assert_eq!(library.roots[0].id, self.root_a_id);
        assert_eq!(library.roots[1].id, self.root_b_id);
        library.roots[2].id.clone()
    }

    /// A monitored movie owning `folder_name` under `root`, with `files`
    /// (name, size) written into that folder. The first entry gets the tracked
    /// media-file row; the rest are companion assets the folder walk picks up
    /// (FR-027).
    async fn seed_title(
        &self,
        name: &str,
        year: i32,
        root_id: &str,
        root: &Path,
        folder_name: &str,
        files: &[(&str, usize)],
    ) -> Title {
        let folder = root.join(folder_name);
        std::fs::create_dir_all(&folder).expect("create title folder");

        let title = self.create_title(name, year, root_id).await;
        self.app
            .services
            .catalog
            .titles
            .set_folder_path(&title.id, folder.to_string_lossy().as_ref())
            .await
            .expect("set title folder");

        for (index, (file_name, size)) in files.iter().enumerate() {
            let path = folder.join(file_name);
            std::fs::write(&path, vec![b'x'; *size]).expect("write fixture file");
            if index > 0 {
                continue;
            }
            self.app
                .services
                .library
                .media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: path.to_string_lossy().to_string(),
                    size_bytes: *size as i64,
                    role: MediaFileRole::Primary,
                    ..Default::default()
                })
                .await
                .expect("seed media file row");
        }

        self.title(&title.id).await
    }

    async fn create_title(&self, name: &str, year: i32, root_id: &str) -> Title {
        let title = self
            .app
            .add_title(
                &self.user,
                NewTitle {
                    name: name.to_string(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    year: Some(year),
                    root_folder_id: Some(root_id.to_string()),
                    ..Default::default()
                },
            )
            .await
            .expect("create movie title");
        // `add_title` places the title in its library's default root; a fixture
        // that seeds content on the second root has to say so explicitly.
        self.app
            .services
            .catalog
            .titles
            .update_metadata(&title.id, None, None, None, Some(root_id.to_string()))
            .await
            .expect("set title root");
        self.title(&title.id).await
    }

    async fn title(&self, title_id: &str) -> Title {
        self.app
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .expect("load title")
            .expect("title exists")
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

    /// Media rows of these titles that still have no full content hash.
    async fn unhashed_media_count(&self, title_ids: &[&str]) -> usize {
        let mut count = 0;
        for title_id in title_ids {
            count += self
                .app
                .services
                .library
                .media_files
                .list_media_files_for_title(title_id)
                .await
                .expect("list media files")
                .iter()
                .filter(|file| file.content_hashes.is_none())
                .count();
        }
        count
    }

    async fn preview(&self, title_ids: &[&str]) -> crate::location::operations::RootMovePreview {
        self.app
            .preview_root_move(
                &self.user,
                RootMovePreviewRequest {
                    title_ids: title_ids.iter().map(|id| (*id).to_string()).collect(),
                    destination: DestinationRequest::to_root(self.root_b_id.clone()),
                },
            )
            .await
            .expect("preview root move")
    }

    /// Preview, confirm with the fingerprint the preview returned, and wait for
    /// the spawned runner to reach a terminal state — the whole client-visible
    /// sequence in one call.
    async fn start_and_settle(&self, title_ids: &[&str]) -> LocationOperation {
        let preview = self.preview(title_ids).await;
        let accepted = self
            .app
            .start_root_move(
                &self.user,
                StartRootMoveRequest {
                    title_ids: title_ids.iter().map(|id| (*id).to_string()).collect(),
                    destination: DestinationRequest::to_root(self.root_b_id.clone()),
                    confirmation: PlanConfirmationRequest {
                        fingerprint: preview.plan.fingerprint.clone(),
                        typed_confirmation: None,
                    },
                },
            )
            .await
            .expect("start root move");
        self.settle(&accepted.operation.id).await
    }

    /// `start_root_move` is asynchronous by contract (FR-030): it hands back an
    /// id and the runner works in the background, so a story test watches the
    /// operation the way Activity does.
    async fn settle(&self, operation_id: &str) -> LocationOperation {
        settle_location_operation(&self.app, operation_id).await
    }

    fn verifications(&self) -> Vec<crate::location::model::FileVerificationRecord> {
        self.operations.verifications()
    }

    /// Every Activity run this fixture recorded, in the order they were opened.
    async fn recorded_job_runs(&self) -> Vec<crate::JobRunRecord> {
        self.job_runs.runs.lock().await.clone()
    }

    async fn job_run(&self, run_id: &str) -> crate::JobRunRecord {
        self.recorded_job_runs()
            .await
            .into_iter()
            .find(|run| run.id == run_id)
            .expect("the job run the operation names was recorded")
    }

    /// The runner closes the Activity run just after it writes the operation's
    /// terminal state, so a test that watched the operation settle has to give
    /// Activity the same beat the UI does.
    async fn settled_job_run(&self, run_id: &str) -> crate::JobRunRecord {
        wait_for("the job run to reach a terminal status", || async {
            let run = self.job_run(run_id).await;
            run.status.is_terminal().then_some(run)
        })
        .await
    }
}

#[tokio::test]
async fn manual_instructions_and_completion_trust_confirmation_without_discovering_files() {
    for media in [&[][..], &[("movie.mkv", 32)][..]] {
        let fixture = RootMoveFixture::new().await;
        let title = fixture
            .seed_title(
                "Manual",
                2024,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Manual (2024)",
                media,
            )
            .await;
        std::fs::remove_dir_all(fixture.root_a()).unwrap();
        std::fs::remove_dir_all(fixture.root_b()).unwrap();
        let instructions = fixture
            .app
            .preview_manual_move(
                &fixture.user,
                RootMovePreviewRequest {
                    title_ids: vec![title.id.clone()],
                    destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                },
            )
            .await
            .unwrap();
        assert_eq!(
            instructions.plan.header.mode,
            LocationExecutionMode::UserMovedFiles
        );
        assert!(instructions.execution.titles[0].files.is_empty());
        assert!(!instructions.plan.verification.applies());
        assert!(
            fixture
                .operations
                .list_active_location_operations()
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            fixture
                .operations
                .location_ownership_holder(&crate::location::ownership_guard::OwnedEntity::Title(
                    title.id.clone()
                ))
                .await
                .unwrap()
                .is_none()
        );
        let expected: Vec<_> = instructions.execution.catalog_paths[&title.id]
            .iter()
            .map(|file| file.destination_path.clone())
            .collect();
        let expected_folder = instructions.execution.titles[0]
            .destination_folder_path
            .clone();
        assert!(expected_folder.is_some());
        let accepted = fixture
            .app
            .start_manual_move(
                &fixture.user,
                StartRootMoveRequest {
                    title_ids: vec![title.id.clone()],
                    destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                    confirmation: PlanConfirmationRequest {
                        fingerprint: instructions.plan.fingerprint,
                        typed_confirmation: None,
                    },
                },
            )
            .await
            .unwrap();
        let operation = fixture.settle(&accepted.operation.id).await;
        assert_eq!(
            operation.state,
            LocationOperationState::Completed,
            "{:?}",
            operation.detail
        );
        assert_eq!(fixture.media_paths(&title.id).await, expected);
        assert_eq!(fixture.title(&title.id).await.folder_path, expected_folder);
        assert_eq!(
            fixture.title(&title.id).await.root_folder_id,
            fixture.root_b_id
        );
        assert!(fixture.operations.verifications().is_empty());
        assert!(!fixture.root_a().exists() && !fixture.root_b().exists());
        let history = fixture
            .app
            .list_title_history_for_title(
                &fixture.user,
                &title.id,
                Some(&[TitleHistoryEventType::TitleMoved]),
                50,
                0,
            )
            .await
            .unwrap();
        assert_eq!(history.records.len(), 1);
        let data: serde_json::Value =
            serde_json::from_str(history.records[0].data_json.as_ref().unwrap()).unwrap();
        assert_eq!(data["mode"], "user_moved_files");
        assert_eq!(history.records[0].dest_path, expected_folder);
    }
}

#[tokio::test]
async fn manual_completion_rejects_catalog_mapping_changes_before_acceptance() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Manual",
            2024,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Manual (2024)",
            &[("movie.mkv", 32)],
        )
        .await;
    let request = RootMovePreviewRequest {
        title_ids: vec![title.id.clone()],
        destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
    };
    let instructions = fixture
        .app
        .preview_manual_move(&fixture.user, request.clone())
        .await
        .unwrap();
    fixture
        .app
        .services
        .catalog
        .titles
        .set_folder_path(
            &title.id,
            &fixture.root_a().join("Changed").to_string_lossy(),
        )
        .await
        .unwrap();
    let result = fixture
        .app
        .start_manual_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: request.title_ids,
                destination: request.destination,
                confirmation: PlanConfirmationRequest {
                    fingerprint: instructions.plan.fingerprint,
                    typed_confirmation: None,
                },
            },
        )
        .await;
    assert!(result.is_err());
    assert!(
        fixture
            .operations
            .list_active_location_operations()
            .await
            .unwrap()
            .is_empty()
    );
}

fn move_items(
    preview: &crate::location::operations::RootMovePreview,
) -> Vec<&crate::location::preview::PlanItem> {
    preview
        .plan
        .section(PlanItemKind::Move)
        .map_or_default(|section| section.items.items.iter().collect())
}

// ── US2.1 ────────────────────────────────────────────────────────────────────

/// US2.1, first half: the preview states current and destination folders, the
/// file count, and the total size before anything is confirmed.
#[tokio::test]
async fn the_preview_states_current_and_destination_folders_with_file_count_and_size() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Preview Subject",
            2024,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Preview Subject (2024)",
            &[
                ("Preview.Subject.2024.1080p.mkv", 2048),
                ("Preview.Subject.2024.1080p.en.srt", 64),
            ],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;

    assert_eq!(preview.plan.classification.root_move, 1);
    assert_eq!(preview.plan.counts.titles_total, 1);
    assert_eq!(
        preview.plan.counts.files_total, 2,
        "the sidecar travels with its title, so the count the user sees includes it (FR-027)"
    );
    assert_eq!(preview.plan.counts.bytes_total, 2048 + 64);

    // Current and destination folders, both named outright.
    let planned = &preview.execution.titles[0];
    assert_eq!(
        planned.source_folder_path.as_deref(),
        Some(
            fixture
                .root_a()
                .join("Preview Subject (2024)")
                .to_string_lossy()
                .as_ref()
        )
    );
    assert_eq!(
        planned.destination_folder_path.as_deref(),
        Some(
            fixture
                .root_b()
                .join("Preview Subject (2024)")
                .to_string_lossy()
                .as_ref()
        )
    );

    // Every file is shown with where it comes from and where it lands.
    let items = move_items(&preview);
    assert_eq!(items.len(), 2);
    for item in items {
        let source = item.source_path.as_deref().expect("a move has a source");
        let destination = item
            .destination_path
            .as_deref()
            .expect("a move has a destination");
        assert!(source.starts_with(&*fixture.root_a().to_string_lossy()));
        assert!(destination.starts_with(&*fixture.root_b().to_string_lossy()));
    }

    // Nothing has happened yet: a preview is a read.
    assert!(fixture.root_a().join("Preview Subject (2024)").exists());
    assert!(!fixture.root_b().join("Preview Subject (2024)").exists());
    assert_eq!(
        fixture.title(&title.id).await.root_folder_id,
        fixture.root_a_id
    );
}

/// US2.1, second half: on confirm the operation completes and the catalog is
/// pointed at the destination — folder, root, and every media-file path — with
/// the source folder cleaned up behind it.
#[tokio::test]
async fn confirming_a_move_relocates_the_files_and_then_the_catalog() {
    let fixture = RootMoveFixture::new().await;
    fixture
        .app
        .services
        .identity
        .users
        .create(fixture.user.clone(), Default::default())
        .await
        .unwrap();
    let title = fixture
        .seed_title(
            "Confirmed Move",
            2023,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Confirmed Move (2023)",
            &[("Confirmed.Move.2023.1080p.mkv", 4096)],
        )
        .await;

    let operation = fixture.start_and_settle(&[&title.id]).await;
    assert_eq!(operation.state, LocationOperationState::Completed);
    assert_eq!(operation.counters.titles_processed, 1);
    assert_eq!(operation.counters.files_processed, 1);

    let destination_folder = fixture.root_b().join("Confirmed Move (2023)");
    assert!(
        destination_folder
            .join("Confirmed.Move.2023.1080p.mkv")
            .exists()
    );
    assert!(!fixture.root_a().join("Confirmed Move (2023)").exists());

    let moved = fixture.title(&title.id).await;
    assert_eq!(moved.root_folder_id, fixture.root_b_id);
    assert_eq!(
        moved.folder_path.as_deref(),
        Some(destination_folder.to_string_lossy().as_ref())
    );
    assert_eq!(
        fixture.media_paths(&title.id).await,
        vec![
            destination_folder
                .join("Confirmed.Move.2023.1080p.mkv")
                .to_string_lossy()
                .to_string()
        ]
    );

    // Every file has a verification record, and the record is what unblocked
    // touching the source (FR-044).
    let records = fixture.verifications();
    assert_eq!(records.len(), 1);
    assert!(records[0].outcome.permits_source_removal());
    let history = fixture
        .app
        .list_title_history_for_title(
            &fixture.user,
            &title.id,
            Some(&[TitleHistoryEventType::TitleMoved]),
            50,
            0,
        )
        .await
        .unwrap();
    assert_eq!(history.records.len(), 1);
    let entry = &history.records[0];
    assert_eq!(entry.source_path, title.folder_path);
    assert_eq!(entry.dest_path, moved.folder_path);
    assert_eq!(
        entry.actor_user_id.as_deref(),
        Some(fixture.user.id.as_str())
    );
    assert_eq!(
        entry.actor_display_name.as_deref(),
        Some(fixture.user.username.as_str())
    );
    let data: serde_json::Value = serde_json::from_str(entry.data_json.as_ref().unwrap()).unwrap();
    assert_eq!(data["operation_id"], operation.id);
    assert_eq!(data["source_root_id"], fixture.root_a_id);
    assert_eq!(data["destination_root_id"], fixture.root_b_id);
    // The recorded move names the media file's old and new path, which is
    // what the title-moved notification forwards.
    let source_file = std::path::Path::new(title.folder_path.as_deref().unwrap())
        .join("Confirmed.Move.2023.1080p.mkv");
    assert_eq!(
        data["media_updates"],
        serde_json::json!([
            {"path": source_file.to_string_lossy(), "update_type": "deleted"},
            {
                "path": destination_folder
                    .join("Confirmed.Move.2023.1080p.mkv")
                    .to_string_lossy(),
                "update_type": "created",
            },
        ])
    );
}

/// US2.1's ordering rule from the failing side: when a title's content cannot
/// be placed, the catalog is not touched at all. The complementary case — a
/// *verification* that fails after a successful copy — is asserted against the
/// real copier in `location::execution::tests`, which is the only layer that can
/// stage a cross-filesystem copy.
#[tokio::test]
async fn a_failed_placement_leaves_the_catalog_pointing_at_the_source() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Blocked Placement",
            2022,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Blocked Placement (2022)",
            &[("Blocked.Placement.2022.1080p.mkv", 1024)],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;
    let destination_folder = fixture.root_b().join("Blocked Placement (2022)");

    // A plain file where the destination folder has to go: creating the
    // directory fails, so the placement cannot happen.
    std::fs::write(&destination_folder, b"not a directory").expect("occupy the destination path");

    let accepted = fixture
        .app
        .start_root_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: vec![title.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await
        .expect("start root move");
    let operation = fixture.settle(&accepted.operation.id).await;

    assert_eq!(operation.state, LocationOperationState::Failed);

    let unmoved = fixture.title(&title.id).await;
    assert_eq!(
        unmoved.root_folder_id, fixture.root_a_id,
        "no ownership flip without a placed, verified destination"
    );
    assert_eq!(
        unmoved.folder_path.as_deref(),
        Some(
            fixture
                .root_a()
                .join("Blocked Placement (2022)")
                .to_string_lossy()
                .as_ref()
        )
    );
    assert!(
        fixture
            .root_a()
            .join("Blocked Placement (2022)")
            .join("Blocked.Placement.2022.1080p.mkv")
            .exists(),
        "the source content is untouched"
    );
    assert!(fixture.verifications().is_empty());
    let history = fixture
        .app
        .list_title_history_for_title(
            &fixture.user,
            &title.id,
            Some(&[TitleHistoryEventType::TitleMoved]),
            50,
            0,
        )
        .await
        .unwrap();
    assert_eq!(
        history.records.len(),
        0,
        "failed moves are not recorded as completed"
    );
}

// ── US2.2 ────────────────────────────────────────────────────────────────────

/// US2.2: the destination folder is calculated from the destination library's
/// naming policy, so a stale folder name is repaired by the move — and the
/// preview showed the repaired name before the user confirmed.
#[tokio::test]
async fn a_stale_folder_name_is_repaired_by_the_destination_naming_policy() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Stale Name",
            2019,
            &fixture.root_a_id,
            &fixture.root_a(),
            // What is on disk today: no year, wrong case, trailing junk.
            "stale.name.DVDRip",
            &[("Stale.Name.2019.1080p.mkv", 512)],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;
    let repaired = fixture.root_b().join("Stale Name (2019)");
    assert_eq!(
        preview.execution.titles[0]
            .destination_folder_path
            .as_deref(),
        Some(repaired.to_string_lossy().as_ref()),
        "the preview shows the repaired folder name before confirmation (FR-013)"
    );
    assert!(
        move_items(&preview).iter().all(|item| item
            .destination_path
            .as_deref()
            .is_some_and(|path| path.starts_with(&*repaired.to_string_lossy()))),
        "every previewed destination sits under the repaired folder"
    );

    let operation = fixture.start_and_settle(&[&title.id]).await;
    assert_eq!(operation.state, LocationOperationState::Completed);
    assert!(repaired.join("Stale.Name.2019.1080p.mkv").exists());
    assert!(!fixture.root_a().join("stale.name.DVDRip").exists());
    assert_eq!(
        fixture.title(&title.id).await.folder_path.as_deref(),
        Some(repaired.to_string_lossy().as_ref())
    );
}

// ── US2.3 ────────────────────────────────────────────────────────────────────

/// US2.3: a selection mixing both roots classifies A-titles as moves and
/// B-titles as no-ops, and nothing is dropped on the floor — the no-op is a
/// counted plan item at preview time and a counted operation counter afterwards
/// (FR-091).
#[tokio::test]
async fn a_bulk_selection_across_both_roots_classifies_every_title_and_omits_none() {
    let fixture = RootMoveFixture::new().await;
    let first = fixture
        .seed_title(
            "Source One",
            2001,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Source One (2001)",
            &[("Source.One.2001.mkv", 100)],
        )
        .await;
    let second = fixture
        .seed_title(
            "Source Two",
            2002,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Source Two (2002)",
            &[("Source.Two.2002.mkv", 200)],
        )
        .await;
    let already_there = fixture
        .seed_title(
            "Already There",
            2003,
            &fixture.root_b_id,
            &fixture.root_b(),
            "Already There (2003)",
            &[("Already.There.2003.mkv", 300)],
        )
        .await;

    let selection = [
        first.id.as_str(),
        already_there.id.as_str(),
        second.id.as_str(),
    ];
    let preview = fixture.preview(&selection).await;

    assert_eq!(preview.plan.classification.root_move, 2);
    assert_eq!(preview.plan.classification.no_op, 1);
    assert_eq!(
        preview.plan.classification.total(),
        3,
        "every selected title is classified into exactly one class (SC-005)"
    );
    assert_eq!(
        preview.plan.counts.for_kind(PlanItemKind::NoOp),
        1,
        "the no-op is visible in the plan, not silently omitted"
    );
    assert_eq!(preview.execution.titles.len(), 2);
    assert_eq!(preview.execution.no_op_titles, 1);
    assert_eq!(preview.execution.unresolved_titles, 0);

    let operation = fixture.start_and_settle(&selection).await;
    assert_eq!(operation.state, LocationOperationState::Completed);
    assert_eq!(operation.counters.titles_total, 2);
    assert_eq!(operation.counters.titles_processed, 2);
    assert_eq!(
        operation.counters.no_ops, 1,
        "the title that needed nothing is still reported (FR-091)"
    );
    assert_eq!(operation.counters.unresolved, 0);

    assert_eq!(
        fixture.title(&first.id).await.root_folder_id,
        fixture.root_b_id
    );
    assert_eq!(
        fixture.title(&second.id).await.root_folder_id,
        fixture.root_b_id
    );

    // The B-title was never entered into the operation, and its content sits
    // exactly where it always did.
    let untouched = fixture.title(&already_there.id).await;
    assert_eq!(untouched.root_folder_id, fixture.root_b_id);
    assert_eq!(
        untouched.folder_path.as_deref(),
        Some(
            fixture
                .root_b()
                .join("Already There (2003)")
                .to_string_lossy()
                .as_ref()
        )
    );
    assert!(
        fixture
            .verifications()
            .iter()
            .all(|record| record.title_id != already_there.id)
    );
}

// ── US2.4 ────────────────────────────────────────────────────────────────────

/// US2.4 / FR-076: a monitored title with no files on disk is a catalog-only
/// reassignment. The plan says so — the mode never enters move-mode selection —
/// and the run touches no filesystem at all.
#[tokio::test]
async fn a_monitored_title_with_no_files_takes_the_catalog_only_fast_path() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .create_title("Nothing On Disk", 2020, &fixture.root_a_id)
        .await;
    assert!(title.monitored);
    assert!(fixture.media_paths(&title.id).await.is_empty());

    let preview = fixture.preview(&[&title.id]).await;
    assert_eq!(preview.plan.classification.catalog_only, 1);
    assert_eq!(preview.plan.classification.root_move, 0);
    assert_eq!(
        preview.plan.header.mode,
        LocationExecutionMode::CatalogOnly,
        "FR-076: no move-mode selection for a title with nothing to move"
    );
    assert!(is_catalog_only(&preview.plan));
    assert_eq!(preview.plan.counts.files_total, 0);
    assert_eq!(preview.plan.counts.bytes_total, 0);
    assert_eq!(preview.plan.counts.for_kind(PlanItemKind::CatalogChange), 1);

    let before: Vec<_> = std::fs::read_dir(fixture.root_b())
        .expect("read destination root")
        .map(|entry| entry.expect("entry").path())
        .collect();

    let operation = fixture.start_and_settle(&[&title.id]).await;
    assert_eq!(operation.state, LocationOperationState::Completed);
    assert_eq!(operation.mode, LocationExecutionMode::CatalogOnly);

    assert_eq!(
        fixture.title(&title.id).await.root_folder_id,
        fixture.root_b_id
    );
    assert!(
        fixture.verifications().is_empty(),
        "a catalog-only reassignment verifies nothing because it moves nothing"
    );
    let after: Vec<_> = std::fs::read_dir(fixture.root_b())
        .expect("read destination root")
        .map(|entry| entry.expect("entry").path())
        .collect();
    assert_eq!(before, after, "the destination root is untouched");
}

// ── SC-002 ───────────────────────────────────────────────────────────────────

/// SC-002 / FR-033: a process that dies mid-operation leaves a non-terminal row
/// with checkpoints for the titles that settled. Resume reads the *persisted*
/// plan back, skips what already settled, and finishes — counting each title
/// once.
///
/// The crash is injected at the store, which is where a dying process actually
/// shows up from the runner's point of view: a read fails and `run` returns
/// without ever writing a terminal state.
#[tokio::test]
async fn unreadable_operation_mode_stops_before_filesystem_execution() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Preserve",
            2020,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Preserve (2020)",
            &[("Preserve.mkv", 32)],
        )
        .await;
    let preview = fixture.preview(&[&title.id]).await;
    let operation = queued_operation(
        "op-mode-read",
        LocationOperationType::RootMove,
        LocationExecutionMode::CatalogOnly,
        VerificationDepth::Full,
    );
    fixture.operations.insert_operation(operation.clone());
    fixture
        .operations
        .fail_next_operation_read
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let file = &preview.execution.titles[0].files[0];
    let before = std::fs::read(file.source()).unwrap();
    fixture
        .app
        .run_root_move(&operation.id, &preview.execution)
        .await
        .expect_err("mode read failed");
    assert_eq!(std::fs::read(file.source()).unwrap(), before);
    assert!(!file.destination().exists());
}

#[tokio::test]
async fn multi_library_operation_requires_all_saved_source_permissions() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Scoped",
            2020,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Scoped (2020)",
            &[("Scoped.mkv", 32)],
        )
        .await;
    let mut plan = fixture.preview(&[&title.id]).await.execution;
    let mut other = plan.titles[0].clone();
    other.title_id = "other-title".into();
    other.source_library_id = "other-source".into();
    plan.titles.push(other);
    let mut operation = queued_operation(
        "op-permissions",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    operation.source_library_id = None;
    operation.destination_library_id = Some(fixture.library_id());
    fixture
        .operations
        .create_location_operation(&operation, Some(&serde_json::to_string(&plan).unwrap()))
        .await
        .unwrap();
    let mut actor = fixture.user.clone();
    actor.authorization = scryer_domain::UserAuthorization {
        loaded: true,
        ..Default::default()
    };
    actor.authorization.libraries.insert(
        fixture.library_id(),
        scryer_domain::LibraryPermissionMask::MANAGE_TITLES,
    );
    assert!(
        fixture
            .app
            .require_location_operation_permission(&actor, &operation)
            .await
            .is_err()
    );
    actor.authorization.libraries.insert(
        "other-source".into(),
        scryer_domain::LibraryPermissionMask::MANAGE_TITLES,
    );
    fixture
        .app
        .require_location_operation_permission(&actor, &operation)
        .await
        .unwrap();
    operation.id = "missing-plan".into();
    assert!(
        fixture
            .app
            .require_location_operation_permission(&actor, &operation)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn an_interrupted_operation_resumes_from_its_persisted_plan_without_redoing_settled_titles() {
    let fixture = RootMoveFixture::new().await;
    let first = fixture
        .seed_title(
            "Settled First",
            2011,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Settled First (2011)",
            &[("Settled.First.2011.mkv", 1500)],
        )
        .await;
    let second = fixture
        .seed_title(
            "Interrupted Second",
            2012,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Interrupted Second (2012)",
            &[("Interrupted.Second.2012.mkv", 2500)],
        )
        .await;

    let preview = fixture.preview(&[&first.id, &second.id]).await;
    assert_eq!(preview.execution.titles.len(), 2);

    // Persist the row and the plan exactly as `start_root_move` does, but drive
    // the runner inline so the interruption is deterministic.
    let operation_id = "operation-crash-resume";
    let operation = LocationOperation {
        counters: crate::location::model::LocationOperationCounters {
            titles_total: 2,
            files_total: 2,
            bytes_total: 4000,
            ..Default::default()
        },
        ..queued_operation(
            operation_id,
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            preview.plan.verification.depth,
        )
    };
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(&operation, Some(&plan_json))
        .await
        .expect("persist the operation");

    // Target a durable boundary, independently of concurrent copy admission.
    fixture.operations.stop_after_settled_title(&first.id, true);
    let crashed = fixture
        .app
        .run_root_move(operation_id, &preview.execution)
        .await;
    assert!(
        crashed.is_err(),
        "the injected store failure aborts the run"
    );

    let interrupted = fixture
        .app
        .location_operation(operation_id)
        .await
        .expect("read operation")
        .expect("operation row");
    assert!(
        interrupted.state.is_active(),
        "a crash never writes a terminal state, got {:?}",
        interrupted.state
    );
    let settled_checkpoint = fixture
        .operations
        .checkpoint(operation_id, &first.id)
        .expect("the first title settled before the crash");
    assert_eq!(
        settled_checkpoint.state,
        crate::location::model::TitleCheckpointState::Completed
    );
    let second_settled = fixture
        .operations
        .checkpoint(operation_id, &second.id)
        .is_some_and(|checkpoint| checkpoint.state.is_settled());
    assert!(
        (1..=2).contains(&fixture.verifications().len()),
        "in-flight verification drains before the error returns"
    );
    assert_eq!(
        fixture.title(&first.id).await.root_folder_id,
        fixture.root_b_id
    );
    assert_eq!(
        fixture.title(&second.id).await.root_folder_id,
        if second_settled {
            fixture.root_b_id.clone()
        } else {
            fixture.root_a_id.clone()
        },
        "another in-flight title may settle first, but its catalog must match its checkpoint"
    );

    // Resume: the plan comes back out of the store, not out of the caller.
    let resumed_plan = fixture
        .app
        .resume_location_operation(operation_id)
        .await
        .expect("resume")
        .plan()
        .expect("an interrupted root move is resumable");
    assert_eq!(resumed_plan, preview.execution);

    let outcome = fixture
        .app
        .run_root_move(operation_id, &resumed_plan)
        .await
        .expect("resumed run");
    assert_eq!(outcome.state, LocationOperationState::Completed);

    // No repeated work: the settled title's checkpoint and its verification
    // record are the ones the first run wrote.
    assert_eq!(
        fixture
            .operations
            .checkpoint(operation_id, &first.id)
            .expect("checkpoint"),
        settled_checkpoint
    );
    assert_eq!(
        fixture.verifications().len(),
        2,
        "one record per file, not one per attempt"
    );
    for title in [&first, &second] {
        let history = fixture
            .app
            .list_title_history_for_title(
                &fixture.user,
                &title.id,
                Some(&[TitleHistoryEventType::TitleMoved]),
                50,
                0,
            )
            .await
            .unwrap();
        assert_eq!(
            history.records.len(),
            1,
            "resume records each completed title exactly once"
        );
    }
    assert_eq!(outcome.counters.titles_total, 2);
    assert_eq!(outcome.counters.titles_processed, 2);
    assert_eq!(outcome.counters.files_processed, 2);
    assert_eq!(outcome.counters.bytes_processed, 4000);

    assert_eq!(
        fixture.title(&second.id).await.root_folder_id,
        fixture.root_b_id
    );
    assert!(
        fixture
            .root_b()
            .join("Interrupted Second (2012)")
            .join("Interrupted.Second.2012.mkv")
            .exists()
    );
    assert_eq!(
        fixture.operations.open_claim_count(),
        0,
        "a finished operation owns nothing (FR-084)"
    );
}

/// FR-033, the other half of resume: a second runner over one set of
/// checkpoints would double-walk the plan, and the persisted ownership claim
/// cannot stop it (re-claiming is idempotent for the same operation, which is
/// what makes a real resume possible). The in-process runner registry is what
/// refuses it, and it lets go the moment the run finishes.
#[tokio::test]
async fn a_resume_is_refused_while_the_operation_still_has_a_live_runner() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Live Runner",
            2016,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Live Runner (2016)",
            &[("Live.Runner.2016.mkv", 900)],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;
    let operation_id = "operation-live-runner";
    let operation = queued_operation(
        operation_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        preview.plan.verification.depth,
    );
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(&operation, Some(&plan_json))
        .await
        .expect("persist the operation");

    // Hold the slot the way a spawned runner does.
    let guard = fixture
        .app
        .runtime
        .library
        .location_runners
        .begin(operation_id)
        .expect("the registry hands out the first runner slot");

    let refused = fixture
        .app
        .resume_location_operation(operation_id)
        .await
        .expect_err("a live operation must not be resumed a second time");
    assert!(
        refused.to_string().contains("still running"),
        "the refusal should say why: {refused}"
    );
    assert!(
        fixture.recorded_job_runs().await.is_empty(),
        "a refused resume opens no Activity run"
    );

    // The runner stops; the slot is free and the resume goes through.
    drop(guard);
    let plan = fixture
        .app
        .resume_location_operation(operation_id)
        .await
        .expect("resume")
        .plan()
        .expect("the operation is resumable once nothing is running it");
    assert_eq!(plan, preview.execution);
}

/// FR-033 and the boot hook: a root whose volume has not mounted yet is the
/// ordinary shape of a restart. Spawning into it would fail every copy and
/// drive the operation terminally Failed, so a boot-order accident would become
/// permanent. The operation is left interrupted instead, with a reason naming
/// the path.
#[tokio::test]
async fn an_operation_whose_root_is_not_available_is_left_interrupted_rather_than_failed() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Unmounted Root",
            2017,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Unmounted Root (2017)",
            &[("Unmounted.Root.2017.mkv", 700)],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;
    let operation_id = "operation-unmounted-root";
    let operation = queued_operation(
        operation_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        preview.plan.verification.depth,
    );
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(&operation, Some(&plan_json))
        .await
        .expect("persist the operation");

    // The destination root's volume goes away, the way an unplugged disk or an
    // unmounted share does between a crash and the next boot.
    std::fs::remove_dir_all(fixture.root_b()).expect("remove the destination root");

    let decision = fixture
        .app
        .resume_location_operation(operation_id)
        .await
        .expect("an unavailable root is not an error");
    let crate::location::operations::LocationResumeDecision::NotResumable(reason) = decision else {
        panic!("an operation on an unavailable root must not be resumed");
    };
    assert!(
        reason.contains(&*fixture.root_b().to_string_lossy()),
        "the reason names the path that is missing: {reason}"
    );

    // The boot hook makes the same call, so it resumes nothing and fails
    // nothing.
    assert_eq!(
        fixture
            .app
            .resume_interrupted_location_operations()
            .await
            .expect("boot resume"),
        0
    );
    let untouched = fixture
        .app
        .location_operation(operation_id)
        .await
        .expect("read operation")
        .expect("operation row");
    assert!(
        untouched.state.is_active(),
        "the operation stays interrupted and resumable, got {:?}",
        untouched.state
    );
    // The row says why it is sitting there, so Activity does not have to
    // guess from a stale "Moving" badge.
    assert_eq!(
        untouched.reason_code,
        Some(crate::location::model::LocationReasonCode::RootUnavailable)
    );
    assert!(
        untouched
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains(&*fixture.root_b().to_string_lossy())),
        "the detail names the missing path: {:?}",
        untouched.detail
    );
    assert!(
        fixture.recorded_job_runs().await.is_empty(),
        "nothing was started, so no Activity run was opened"
    );

    // Once the volume is back, the same operation resumes normally.
    std::fs::create_dir_all(fixture.root_b()).expect("remount the destination root");
    assert!(
        fixture
            .app
            .resume_location_operation(operation_id)
            .await
            .expect("resume")
            .plan()
            .is_some()
    );
}

/// FR-033 across operation types: only the types this runner walks resume
/// through it — `root_move`, `cross_library_transfer`, `adoption` (since T051,
/// the same plan proven instead of written), `root_change` (since T060, the
/// same plan with one root id on both sides plus an idempotent tail), and
/// `root_consolidation` (since T071, two root ids in one library and the same
/// tail, retiring the source root's configuration rather than flipping it). The
/// rest are planned types with no producer today — nothing writes such a row —
/// but a row that arrived from a later build, or from a workflow added after
/// this one, must not be walked under root-move rules just because the runner
/// is the only one there is. It declines, naming the type.
#[tokio::test]
async fn an_operation_type_the_root_move_runner_does_not_walk_declines_resume() {
    let fixture = RootMoveFixture::new().await;

    for (index, operation_type) in [LocationOperationType::FolderReassignment]
        .into_iter()
        .enumerate()
    {
        let operation_id = format!("operation-foreign-type-{index}");
        let operation = queued_operation(
            &operation_id,
            operation_type,
            LocationExecutionMode::MoveWithScryer,
            VerificationDepth::Full,
        );
        fixture
            .app
            .services
            .library
            .location_operations
            .create_location_operation(&operation, None)
            .await
            .expect("persist the operation");

        let decision = fixture
            .app
            .resume_location_operation(&operation_id)
            .await
            .expect("a type this runner does not walk is a decline, not an error");
        let crate::location::operations::LocationResumeDecision::NotResumable(reason) = decision
        else {
            panic!(
                "a {} operation must not be resumed here",
                operation_type.as_str()
            );
        };
        assert!(
            reason.contains(operation_type.as_str()),
            "the reason names the type: {reason}"
        );
    }

    // And the boot hook makes the same call for every one of them.
    assert_eq!(
        fixture
            .app
            .resume_interrupted_location_operations()
            .await
            .expect("boot resume"),
        0
    );
}

/// Boot reconciliation must not fail the Activity run of an operation that is
/// about to be resumed: the generic reconciler runs first, and a terminal run
/// is refused by the progress and completion writers, so the operation would
/// report failed forever while the files were still moving.
#[tokio::test]
async fn an_interrupted_operations_activity_run_is_reserved_against_boot_reconciliation() {
    let fixture = RootMoveFixture::new().await;
    let interrupted_id = "operation-interrupted-run";
    let mut interrupted = queued_operation(
        interrupted_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    interrupted.state = LocationOperationState::Moving;
    interrupted.started_at = Some(chrono::Utc::now());
    interrupted.job_run_id = Some("job-run-interrupted".to_string());

    let mut finished = queued_operation(
        "operation-finished-run",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    finished.state = LocationOperationState::Completed;
    finished.completed_at = Some(chrono::Utc::now());
    finished.job_run_id = Some("job-run-finished".to_string());

    for operation in [&interrupted, &finished] {
        fixture
            .app
            .services
            .library
            .location_operations
            .create_location_operation(operation, None)
            .await
            .expect("persist the operation");
    }

    let reserved = fixture
        .app
        .resumable_location_operation_job_run_ids()
        .await
        .expect("read the interrupted operations");
    assert_eq!(
        reserved,
        vec!["job-run-interrupted".to_string()],
        "only the run of an operation this boot may still pick up is spared"
    );
}

/// Retry: a failed operation with a stored plan is reopened and handed back to
/// the runner, its explanation cleared so Activity shows it queued again; a
/// finished one is declined. The boot hook only ever picks up interrupted
/// operations, so neither is touched at start-up.
#[tokio::test]
async fn a_failed_operation_is_reopened_for_a_retry_and_a_finished_one_is_declined() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Retry After Failure",
            2019,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Retry After Failure (2019)",
            &[("Retry.After.Failure.2019.mkv", 700)],
        )
        .await;
    let preview = fixture.preview(&[&title.id]).await;
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");

    let failed_id = "operation-failed";
    let mut failed = queued_operation(
        failed_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        preview.plan.verification.depth,
    );
    failed.state = LocationOperationState::Failed;
    failed.detail = Some("1 of 1 title(s) failed: database is locked".to_string());
    failed.reason_code = Some(crate::location::model::LocationReasonCode::CatalogWriteFailed);
    failed.started_at = Some(chrono::Utc::now());
    failed.completed_at = Some(chrono::Utc::now());
    let finished_id = "operation-finished";
    let mut finished = queued_operation(
        finished_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        preview.plan.verification.depth,
    );
    finished.state = LocationOperationState::Completed;
    finished.completed_at = Some(chrono::Utc::now());
    for operation in [&failed, &finished] {
        fixture
            .app
            .services
            .library
            .location_operations
            .create_location_operation(operation, Some(&plan_json))
            .await
            .expect("persist the operation");
    }

    // Terminal rows are nobody's business at boot.
    assert_eq!(
        fixture
            .app
            .resume_interrupted_location_operations()
            .await
            .expect("boot resume"),
        0
    );

    let plan = fixture
        .app
        .resume_location_operation(failed_id)
        .await
        .expect("a retry is a decision, not an error")
        .plan()
        .expect("a failed operation with a stored plan is retried");
    assert_eq!(plan, preview.execution);
    let reopened = fixture
        .app
        .location_operation(failed_id)
        .await
        .expect("read the operation")
        .expect("the row still exists");
    assert_eq!(reopened.state, LocationOperationState::Queued);
    assert_eq!(reopened.detail, None);
    assert_eq!(reopened.reason_code, None);
    assert_eq!(reopened.completed_at, None);
    assert!(
        reopened.job_run_id.is_some(),
        "the retry gets its own Activity run"
    );

    let decision = fixture
        .app
        .resume_location_operation(finished_id)
        .await
        .expect("a finished operation is a decline, not an error");
    let crate::location::operations::LocationResumeDecision::NotResumable(reason) = decision else {
        panic!("a finished operation must not be retried");
    };
    assert!(
        reason.contains("already finished"),
        "the reason says it is over: {reason}"
    );
    assert_eq!(
        fixture
            .app
            .location_operation(finished_id)
            .await
            .expect("read the operation")
            .expect("the row still exists")
            .state,
        LocationOperationState::Completed
    );
}

/// Plan again: the selection a fresh start dialog is prefilled with is the
/// operation's destination plus every title it did not finish — no checkpoint,
/// pending, failed, or left mid-step — with finished titles left out and a
/// title whose catalog write failed set aside for Retry.
#[tokio::test]
async fn the_retry_selection_names_the_unfinished_titles_and_sets_catalog_failures_aside() {
    use crate::location::model::{
        LocationReasonCode, TitleCheckpoint, TitleCheckpointPlacement, TitleCheckpointState,
    };
    let fixture = RootMoveFixture::new().await;
    let mut ids = Vec::new();
    for (index, name) in [
        "Finished",
        "Failed Copy",
        "Half Flipped",
        "Never Reached",
        "Died Reconciling",
    ]
    .into_iter()
    .enumerate()
    {
        let title = fixture
            .seed_title(
                name,
                2010 + index as i32,
                &fixture.root_a_id,
                &fixture.root_a(),
                &format!("{name} ({})", 2010 + index),
                &[(&format!("{}.mkv", name.replace(' ', ".")), 700)],
            )
            .await;
        ids.push(title.id);
    }
    let preview = fixture
        .preview(&ids.iter().map(String::as_str).collect::<Vec<_>>())
        .await;
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");
    let store = &fixture.app.services.library.location_operations;
    let operation_id = "operation-plan-again";
    let mut operation = queued_operation(
        operation_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        preview.plan.verification.depth,
    );
    operation.state = LocationOperationState::Failed;
    operation.destination_root_id = Some(fixture.root_b_id.clone());
    store
        .create_location_operation(&operation, Some(&plan_json))
        .await
        .expect("persist the operation");
    let now = chrono::Utc::now();
    let checkpoint = |title_id: &str, sequence: i64, state, reason_code| TitleCheckpoint {
        operation_id: operation_id.to_string(),
        title_id: title_id.to_string(),
        sequence,
        state,
        classification: None,
        placement: TitleCheckpointPlacement::default(),
        files_total: 1,
        files_verified: 0,
        bytes_total: 700,
        bytes_verified: 0,
        detail: None,
        reason_code,
        started_at: Some(now),
        updated_at: now,
        completed_at: None,
    };
    for row in [
        checkpoint(&ids[0], 1, TitleCheckpointState::Completed, None),
        checkpoint(
            &ids[1],
            2,
            TitleCheckpointState::Failed,
            Some(LocationReasonCode::StorageError),
        ),
        checkpoint(
            &ids[2],
            3,
            TitleCheckpointState::Failed,
            Some(LocationReasonCode::CatalogWriteFailed),
        ),
        // The process died mid-reconcile: no code was ever written, but the
        // catalog is in the same half-flipped shape as the coded failure.
        checkpoint(&ids[4], 5, TitleCheckpointState::Reconciling, None),
    ] {
        store
            .upsert_location_title_checkpoint(&row)
            .await
            .expect("persist the checkpoint");
    }

    let selection = fixture
        .app
        .location_operation_retry_selection(operation_id)
        .await
        .expect("read the selection")
        .expect("a root move has a retry selection");
    assert_eq!(
        selection
            .titles
            .iter()
            .map(|title| title.title_id.as_str())
            .collect::<Vec<_>>(),
        vec![ids[1].as_str(), ids[3].as_str()],
        "the failed copy and the title the run never reached; not the finished one"
    );
    let mut blocked = selection.catalog_blocked_title_ids.clone();
    blocked.sort();
    let mut expected_blocked = vec![ids[2].clone(), ids[4].clone()];
    expected_blocked.sort();
    assert_eq!(
        blocked, expected_blocked,
        "the coded catalog failure and the title left mid-reconcile are both set aside"
    );
    assert_eq!(
        selection.destination_root_id.as_deref(),
        Some(fixture.root_b_id.as_str())
    );
    assert_eq!(selection.mode, LocationExecutionMode::MoveWithScryer);
    let failed_copy = &selection.titles[0];
    assert_eq!(failed_copy.title_name, "Failed Copy");
    assert_eq!(failed_copy.source_root_id, fixture.root_a_id);
    assert!(
        failed_copy.source_folder_path.is_some(),
        "the dialog shows where the title is now"
    );

    // Root-scoped types are planned again from the root, not from titles.
    let root_scoped = queued_operation(
        "operation-root-change",
        LocationOperationType::RootChange,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    store
        .create_location_operation(&root_scoped, Some(&plan_json))
        .await
        .expect("persist the operation");
    assert_eq!(
        fixture
            .app
            .location_operation_retry_selection("operation-root-change")
            .await
            .expect("read the selection"),
        None
    );
    assert_eq!(
        fixture
            .app
            .location_operation_retry_selection("no-such-operation")
            .await
            .expect("read the selection"),
        None
    );
}

/// Abandon: an operation whose runner is gone and whose root will not come
/// back is marked failed with the `abandoned` reason, its titles and roots are
/// released, and — because it is terminal now — Retry accepts it once the
/// storage returns. A finished operation is declined, and a live one is
/// refused outright.
#[tokio::test]
async fn abandoning_a_dead_operation_fails_it_releases_its_claims_and_leaves_retry_open() {
    use crate::location::ownership_guard::OwnedEntity;
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Abandoned Mid Move",
            2021,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Abandoned Mid Move (2021)",
            &[("Abandoned.Mid.Move.2021.mkv", 700)],
        )
        .await;
    let preview = fixture.preview(&[&title.id]).await;
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");
    let store = &fixture.app.services.library.location_operations;

    let dead_id = "operation-dead";
    let mut dead = queued_operation(
        dead_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        preview.plan.verification.depth,
    );
    dead.state = LocationOperationState::Moving;
    dead.detail = Some("Waiting for the destination to come back.".to_string());
    dead.started_at = Some(chrono::Utc::now());
    store
        .create_location_operation(&dead, Some(&plan_json))
        .await
        .expect("persist the operation");
    let claimed = store
        .claim_location_operation_ownership(
            dead_id,
            &[
                OwnedEntity::Title(title.id.clone()),
                OwnedEntity::Root(fixture.root_a_id.clone()),
            ],
        )
        .await
        .expect("claim the title and root");
    assert_matches!(
        claimed,
        crate::ports::LocationOwnershipOutcome::Claimed,
        "{claimed:?}"
    );

    // While a runner is alive the row is its, not the user's.
    {
        let _live = fixture
            .app
            .runtime
            .library
            .location_runners
            .begin(dead_id)
            .expect("nothing else is running this operation");
        let refused = fixture
            .app
            .abandon_location_operation(&fixture.user, dead_id)
            .await
            .expect_err("a live operation must not be abandoned");
        assert_matches!(
            &refused, crate::AppError::Validation(message) | crate::AppError::ValidationRefused { message, .. } | crate::AppError::ValidationRefusedWithCount { message, .. } if message.contains("cancel it instead"),
            "{refused:?}"
        );
    }

    let decision = fixture
        .app
        .abandon_location_operation(&fixture.user, dead_id)
        .await
        .expect("abandon is a decision, not an error");
    assert_eq!(
        decision,
        crate::location::operations::LocationAbandonDecision::Abandoned
    );
    let abandoned = fixture
        .app
        .location_operation(dead_id)
        .await
        .expect("read the operation")
        .expect("the row still exists");
    assert_eq!(abandoned.state, LocationOperationState::Failed);
    assert_eq!(
        abandoned.reason_code,
        Some(crate::location::model::LocationReasonCode::Abandoned)
    );
    let detail = abandoned.detail.clone().unwrap_or_default();
    assert!(
        detail.contains(&fixture.user.username)
            && detail.contains("while moving")
            && detail.contains("Waiting for the destination to come back."),
        "the detail says who, when, and what was last reported: {detail}"
    );
    assert!(abandoned.completed_at.is_some());
    assert_eq!(
        store
            .location_ownership_holder(&OwnedEntity::Title(title.id.clone()))
            .await
            .expect("read the holder"),
        None,
        "the title is nobody's once the operation is abandoned"
    );
    assert_eq!(
        store
            .location_ownership_holder(&OwnedEntity::Root(fixture.root_a_id.clone()))
            .await
            .expect("read the holder"),
        None
    );

    // Terminal now, so Retry is the way back in; abandoning twice is a no-op
    // with a reason.
    let again = fixture
        .app
        .abandon_location_operation(&fixture.user, dead_id)
        .await
        .expect("a second abandon is answered, not refused");
    assert_matches!(
        &again, crate::location::operations::LocationAbandonDecision::NotAbandoned(reason) if reason.contains("already stopped"),
        "{again:?}"
    );
    fixture
        .app
        .resume_location_operation(dead_id)
        .await
        .expect("retry")
        .plan()
        .expect("an abandoned operation with a stored plan is retried");
}

/// FR-033, the other unreadable-plan case: the plan is *there* but this build
/// cannot deserialize it — a row written by a later version, or one that lost
/// its shape. That is the same situation for the user as an operation stored
/// without a plan at all, so it declines with a reason instead of raising a
/// repository error at whoever pressed "resume", and the boot hook leaves the
/// row interrupted rather than reporting a failure to read it.
#[tokio::test]
async fn an_operation_whose_stored_plan_cannot_be_read_declines_with_a_reason() {
    let fixture = RootMoveFixture::new().await;
    let operation_id = "operation-unreadable-plan";
    let operation = queued_operation(
        operation_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(&operation, Some("{\"titles\":\"not a list of titles\"}"))
        .await
        .expect("persist an operation whose stored plan this build cannot read");

    let decision = fixture
        .app
        .resume_location_operation(operation_id)
        .await
        .expect("an unreadable plan is a decline, not an error");
    let crate::location::operations::LocationResumeDecision::NotResumable(reason) = decision else {
        panic!("an operation whose plan cannot be read must not be resumed");
    };
    assert!(
        reason.contains("stored plan cannot be read"),
        "the reason says what is wrong: {reason}"
    );

    // The boot hook makes the same call, so it resumes nothing and fails
    // nothing.
    assert_eq!(
        fixture
            .app
            .resume_interrupted_location_operations()
            .await
            .expect("boot resume"),
        0
    );
    let untouched = fixture
        .app
        .location_operation(operation_id)
        .await
        .expect("read operation")
        .expect("operation row");
    assert!(
        untouched.state.is_active(),
        "the operation stays interrupted, got {:?}",
        untouched.state
    );
    assert!(
        fixture.recorded_job_runs().await.is_empty(),
        "a refused resume opens no Activity run"
    );
}

/// FR-084 for the case the operation row cannot describe: a selection spanning
/// **several** source roots.
///
/// `LocationOperation::source_root_id` holds one id, and `plan_root_move` sets
/// it to `None` the moment the selection is not unanimous — which is precisely
/// the case where more than one root is being read from and pruned. Claiming
/// only the operation row's ids would leave every one of those roots open to a
/// scan, an import, a root reconfiguration, or a second location operation
/// while their content is in flight. The claim set is the union of the
/// operation row's roots and every root the instruction set names per title.
#[tokio::test]
async fn a_bulk_move_spanning_two_source_roots_owns_every_root_it_reads_from() {
    let fixture = RootMoveFixture::new().await;
    let root_c = fixture.add_third_root().await;

    let on_a = fixture
        .seed_title(
            "First Disk",
            2011,
            &fixture.root_a_id,
            &fixture.root_a(),
            "First Disk (2011)",
            &[("First.Disk.2011.mkv", 256)],
        )
        .await;
    let on_c = fixture
        .seed_title(
            "Third Disk",
            2012,
            &root_c,
            &fixture.root_c(),
            "Third Disk (2012)",
            &[("Third.Disk.2012.mkv", 256)],
        )
        .await;

    let preview = fixture.preview(&[&on_a.id, &on_c.id]).await;
    assert!(
        preview.plan.header.source_root_id.is_none(),
        "a selection spanning two roots has no single source root to name — which \
         is exactly why the operation row is not enough"
    );

    let operation_id = "operation-bulk-two-source-roots";
    let operation = LocationOperation {
        source_root_id: preview.plan.header.source_root_id.clone(),
        destination_root_id: preview.plan.header.destination_root_id.clone(),
        ..queued_operation(
            operation_id,
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            preview.plan.verification.depth,
        )
    };

    let entities =
        crate::location::executor::owned_entities(&operation, &preview.execution.to_work_plan());
    for root_id in [&fixture.root_a_id, &root_c, &fixture.root_b_id] {
        assert!(
            entities.contains(&crate::location::ownership_guard::OwnedEntity::Root(
                root_id.clone()
            )),
            "root {root_id} is not owned for the operation's duration (FR-084)"
        );
    }

    // Drive the real claim: the run takes ownership and then dies at the first
    // title boundary, which is the interrupted row a second actor would find.
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(&operation, Some(&plan_json))
        .await
        .expect("persist the operation");
    fixture
        .operations
        .crash_on_cancel_check(title_boundary_cancel_check(1, 1));
    assert!(
        fixture
            .app
            .run_root_move(operation_id, &preview.execution)
            .await
            .is_err(),
        "the injected store failure aborts the run"
    );

    // Either source root refuses another location operation, and so does the
    // destination.
    for root_id in [&fixture.root_a_id, &root_c, &fixture.root_b_id] {
        let outcome = fixture
            .app
            .services
            .library
            .location_operations
            .claim_location_operation_ownership(
                "operation-second-actor",
                &[crate::location::ownership_guard::OwnedEntity::Root(
                    root_id.clone(),
                )],
            )
            .await
            .expect("ask for the root");
        let crate::ports::LocationOwnershipOutcome::Conflict(conflicts) = outcome else {
            panic!("root {root_id} must be refused to a second operation (FR-084)");
        };
        assert_eq!(conflicts[0].operation_id, operation_id);
    }

    // A root nobody selected is untouched: there is no global lock.
    assert_matches!(
        fixture
            .app
            .services
            .library
            .location_operations
            .claim_location_operation_ownership(
                "operation-elsewhere",
                &[crate::location::ownership_guard::OwnedEntity::Root(
                    "root-nobody-selected".to_string()
                )],
            )
            .await
            .expect("ask for an unrelated root"),
        crate::ports::LocationOwnershipOutcome::Claimed
    );

    // And the same holds for the entry points that are not themselves location
    // operations: retiring any of these roots is refused while they are held.
    let repointed = fixture
        .app
        .update_library(
            &fixture.user,
            &fixture.library_id(),
            None,
            Some(Vec::new()),
            None,
        )
        .await;
    let Err(crate::AppError::ValidationRefused {
        message, reason, ..
    }) = repointed
    else {
        panic!("retiring a held root must be refused: {repointed:?}");
    };
    assert_eq!(
        crate::LocationReason::parse(reason),
        Some(crate::LocationReason::OwnershipBusy)
    );
    assert!(
        message.contains(operation_id),
        "the refusal names the operation holding the ground: {message}"
    );
}

/// FR-084 across a restart: the runner writes its terminal state and only then
/// releases its claims, so a process that dies between those two writes — or a
/// release that fails on its own — leaves a *finished* operation still owning
/// titles and roots. Nothing resumes a terminal operation, so nothing else
/// would ever let go, and those claims would refuse scans, imports, and renames
/// for the life of the installation. The boot hook releases them, and leaves
/// the claims of operations that are still interrupted alone — a resume is
/// about to re-claim exactly those.
#[tokio::test]
async fn a_finished_operations_leftover_ownership_claims_are_released_at_boot() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Orphaned Claim",
            2018,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Orphaned Claim (2018)",
            &[("Orphaned.Claim.2018.mkv", 400)],
        )
        .await;

    // The row that window leaves behind: terminal, with its claims still open.
    let settled_id = "operation-settled-with-claims";
    let mut settled = queued_operation(
        settled_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    settled.state = LocationOperationState::Completed;
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(&settled, None)
        .await
        .expect("persist the settled operation");
    let settled_entities = vec![
        crate::location::ownership_guard::OwnedEntity::Title(title.id.clone()),
        crate::location::ownership_guard::OwnedEntity::Root(fixture.root_a_id.clone()),
    ];
    assert_matches!(
        fixture
            .app
            .services
            .library
            .location_operations
            .claim_location_operation_ownership(settled_id, &settled_entities)
            .await
            .expect("claim for the settled operation"),
        crate::ports::LocationOwnershipOutcome::Claimed
    );

    // And an operation that really is still interrupted, whose claim must
    // survive the same pass.
    let interrupted_id = "operation-still-interrupted";
    let mut interrupted = queued_operation(
        interrupted_id,
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    interrupted.state = LocationOperationState::Moving;
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(&interrupted, None)
        .await
        .expect("persist the interrupted operation");
    assert_matches!(
        fixture
            .app
            .services
            .library
            .location_operations
            .claim_location_operation_ownership(
                interrupted_id,
                &[crate::location::ownership_guard::OwnedEntity::Root(
                    fixture.root_b_id.clone()
                )],
            )
            .await
            .expect("claim for the interrupted operation"),
        crate::ports::LocationOwnershipOutcome::Claimed
    );
    assert_eq!(fixture.operations.open_claim_count(), 3);

    // The interrupted operation has no stored plan, so nothing is resumed — the
    // claim release is not a side effect of a resume.
    assert_eq!(
        fixture
            .app
            .resume_interrupted_location_operations()
            .await
            .expect("boot resume"),
        0
    );

    assert_eq!(
        fixture
            .app
            .services
            .library
            .location_operations
            .location_ownership_holder(&crate::location::ownership_guard::OwnedEntity::Title(
                title.id.clone()
            ))
            .await
            .expect("read the title's holder"),
        None,
        "a finished operation owns no title after boot (FR-084)"
    );
    assert_eq!(
        fixture
            .app
            .services
            .library
            .location_operations
            .location_ownership_holder(&crate::location::ownership_guard::OwnedEntity::Root(
                fixture.root_b_id.clone()
            ))
            .await
            .expect("read the root's holder")
            .as_deref(),
        Some(interrupted_id),
        "an operation that is still interrupted keeps the claims its resume will re-take"
    );
    assert_eq!(fixture.operations.open_claim_count(), 1);
}

// ── US9.1–9.2 end-to-end, and SC-007 against a live operation ───────────────

/// US9.1: with no preference set, the plan, the persisted operation, and every
/// per-file record all say quick depth. The default has to survive the whole
/// path, not just the settings reader.
#[tokio::test]
async fn the_default_verification_depth_reaches_the_operation_and_every_record() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Full Depth",
            2024,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Full Depth (2024)",
            &[("Full.Depth.2024.mkv", 777)],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;
    assert_eq!(preview.plan.verification.depth, VerificationDepth::Quick);

    let operation = fixture.start_and_settle(&[&title.id]).await;
    assert_eq!(operation.verification_depth, VerificationDepth::Quick);
    assert_eq!(operation.verification_fallback_count, 0);

    let records = fixture.verifications();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].depth.applied, VerificationDepth::Quick);
    assert!(!records[0].depth.fell_back);
}

/// US9.2: opting into full verification reaches planning, persistence and the
/// file's achieved-depth stamp without changing the quick default.
#[tokio::test]
async fn a_full_verification_preference_reaches_a_location_operation() {
    let fixture = RootMoveFixture::new().await;
    fixture
        .app
        .update_verification_settings(
            &fixture.user,
            UpdateVerificationSettings {
                depth: VerificationDepth::Full,
            },
        )
        .await
        .expect("choose full verification");

    let title = fixture
        .seed_title(
            "Quick Depth",
            2024,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Quick Depth (2024)",
            &[("Quick.Depth.2024.mkv", 777)],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;
    assert_eq!(
        preview.plan.verification.depth,
        VerificationDepth::Full,
        "the preview must name the configured verification depth"
    );

    let operation = fixture.start_and_settle(&[&title.id]).await;
    assert_eq!(operation.state, LocationOperationState::Completed);
    assert_eq!(operation.verification_depth, VerificationDepth::Full);
    assert_eq!(operation.verification_fallback_count, 0);

    let records = fixture.verifications();
    assert_eq!(records.len(), 1);
    assert_eq!(
        records[0].depth.applied,
        VerificationDepth::Full,
        "the per-file stamp is the audit trail, and it says full"
    );
    assert!(!records[0].depth.fell_back);

    // The operation uses the setting without modifying it.
    assert_eq!(
        fixture.app.resolve_verification_depth().await,
        VerificationDepth::Full,
        "the setting remains available to subsequent imports and moves"
    );

    // And the quick floor is still expressible as a *fallback*, which is what
    // a destination that cannot be read back records (FR-043).
    let fallback = crate::location::model::AppliedVerificationDepth::quick_fallback();
    assert_eq!(fallback.requested, VerificationDepth::Full);
    assert_eq!(fallback.applied, VerificationDepth::Quick);
    assert!(fallback.fell_back);
}

/// SC-007, against a live operation rather than a hand-placed claim: while an
/// interrupted root move still holds its titles, the backfill job skips their
/// files entirely — and picks them up once the operation finishes.
#[tokio::test]
async fn the_backfill_job_skips_files_owned_by_an_in_flight_operation() {
    use crate::location::backfill::FullHashBackfillOptions;

    let fixture = RootMoveFixture::new().await;
    let first = fixture
        .seed_title(
            "Owned One",
            2014,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Owned One (2014)",
            &[("Owned.One.2014.mkv", 640)],
        )
        .await;
    let second = fixture
        .seed_title(
            "Owned Two",
            2015,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Owned Two (2015)",
            &[("Owned.Two.2015.mkv", 960)],
        )
        .await;

    let preview = fixture.preview(&[&first.id, &second.id]).await;
    let operation_id = "operation-backfill-noninterference";
    let plan_json = serde_json::to_string(&preview.execution).expect("serialize plan");
    fixture
        .app
        .services
        .library
        .location_operations
        .create_location_operation(
            &queued_operation(
                operation_id,
                LocationOperationType::RootMove,
                LocationExecutionMode::MoveWithScryer,
                preview.plan.verification.depth,
            ),
            Some(&plan_json),
        )
        .await
        .expect("persist the operation");

    // Interrupt after the first title, leaving the operation active and still
    // holding both titles.
    fixture
        .operations
        .crash_on_cancel_check(title_boundary_cancel_check(2, 1));
    assert!(
        fixture
            .app
            .run_root_move(operation_id, &preview.execution)
            .await
            .is_err()
    );
    assert!(
        fixture.operations.open_claim_count() > 0,
        "an interrupted operation keeps its claims"
    );

    // Where same-filesystem placement is unavailable (any non-unix platform),
    // the move places files by verified copy, which records the full hash of
    // the file it already moved. Only files still awaiting a hash are queued;
    // the second title was never reached, so its file always is.
    let awaiting = fixture.unhashed_media_count(&[&first.id, &second.id]).await;
    assert!(awaiting >= 1, "the unreached title still awaits its hash");
    let during = fixture
        .app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill during the operation");
    assert_eq!(during.hashed, 0);
    assert_eq!(
        during.skipped_owned, awaiting,
        "both titles are owned by the operation, so no queued file is read"
    );

    // Finish the operation; its claims are released and the same files converge.
    let resumed_plan = fixture
        .app
        .resume_location_operation(operation_id)
        .await
        .expect("resume")
        .plan()
        .expect("resumable");
    let outcome = fixture
        .app
        .run_root_move(operation_id, &resumed_plan)
        .await
        .expect("resumed run");
    assert_eq!(outcome.state, LocationOperationState::Completed);
    assert_eq!(fixture.operations.open_claim_count(), 0);

    let awaiting = fixture.unhashed_media_count(&[&first.id, &second.id]).await;
    let after = fixture
        .app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill after the operation");
    assert_eq!(after.skipped_owned, 0);
    assert_eq!(after.hashed, awaiting);
    assert_eq!(
        fixture.unhashed_media_count(&[&first.id, &second.id]).await,
        0,
        "every file of both titles converges on a full hash"
    );
}

// ── Activity (FR-091) ────────────────────────────────────────────────────────

/// T036: a confirmed move is visible in Activity from the moment it is
/// accepted. The operation names a `location_operation` run, that run is open
/// while the move is working, and it closes as completed with a summary once
/// the move finishes.
#[tokio::test]
async fn a_started_move_opens_an_activity_job_run_and_closes_it_when_the_move_finishes() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Activity Subject",
            2019,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Activity Subject (2019)",
            &[("Activity.Subject.2019.mkv", 1024)],
        )
        .await;

    let preview = fixture.preview(&[&title.id]).await;
    let accepted = fixture
        .app
        .start_root_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: vec![title.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await
        .expect("start root move");

    // The payload the mutation returns already names the run, so a client can
    // follow the move without a second round trip.
    let run_id = accepted
        .operation
        .job_run_id
        .clone()
        .expect("an accepted operation names its Activity run");
    let opened = fixture.job_run(&run_id).await;
    assert_eq!(opened.job_key, crate::JobKey::LocationOperation);
    assert_eq!(opened.trigger_source, crate::JobTriggerSource::Manual);
    assert_eq!(
        opened.actor_user_id.as_deref(),
        Some(fixture.user.id.as_str())
    );
    assert_eq!(
        opened.operation_type,
        format!("location_operation:{}", accepted.operation.id)
    );

    // The persisted row carries the same id, which is what a reader that never
    // saw the mutation payload goes by.
    let persisted = fixture
        .app
        .location_operation(&accepted.operation.id)
        .await
        .expect("read operation")
        .expect("operation row");
    assert_eq!(persisted.job_run_id.as_deref(), Some(run_id.as_str()));
    assert_eq!(
        persisted.workflow_operation_id, None,
        "location operations report through Activity, not the workflow ledger"
    );

    let settled = fixture.settle(&accepted.operation.id).await;
    assert_eq!(settled.state, LocationOperationState::Completed);

    let closed = fixture.settled_job_run(&run_id).await;
    assert_eq!(closed.status, crate::JobRunStatus::Completed);
    assert!(closed.completed_at.is_some());
    assert_eq!(closed.error_text, None);
    let summary = closed
        .summary_text
        .clone()
        .expect("a closed run summarizes");
    assert!(
        summary.contains("1 of 1 title(s)"),
        "the summary reports what moved, got {summary}"
    );

    assert_eq!(
        fixture.recorded_job_runs().await.len(),
        1,
        "one execution, one run"
    );
}

#[tokio::test]
async fn a_move_the_system_actor_starts_stores_no_user_id() {
    // A lifecycle rule's move runs as the synthetic system actor, which has no
    // `users` row; both columns reference one.
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "System Subject",
            2018,
            &fixture.root_a_id,
            &fixture.root_a(),
            "System Subject (2018)",
            &[("System.Subject.2018.mkv", 1024)],
        )
        .await;
    let actor = crate::identity::scryer_caller();
    let request = RootMovePreviewRequest {
        title_ids: vec![title.id.clone()],
        destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
    };
    let preview = fixture
        .app
        .preview_root_move(&actor, request)
        .await
        .expect("preview root move as the system actor");
    let accepted = fixture
        .app
        .start_root_move(
            &actor,
            StartRootMoveRequest {
                title_ids: vec![title.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await
        .expect("start root move as the system actor");

    let persisted = fixture
        .app
        .location_operation(&accepted.operation.id)
        .await
        .expect("read operation")
        .expect("operation row");
    assert_eq!(persisted.initiated_by_user_id, None);
    let run_id = persisted
        .job_run_id
        .clone()
        .expect("the operation names its run");
    assert_eq!(fixture.job_run(&run_id).await.actor_user_id, None);

    let settled = fixture.settle(&accepted.operation.id).await;
    assert_eq!(settled.state, LocationOperationState::Completed);
}

/// T036 + FR-092: a cancel is a safe stop, not a failure. The operation settles
/// as canceled and its Activity run closes as a warning, with a summary that
/// says finished titles were left alone and no error text at all.
#[tokio::test]
async fn a_canceled_move_closes_its_activity_run_as_a_warning_rather_than_a_failure() {
    let fixture = RootMoveFixture::new().await;
    let first = fixture
        .seed_title(
            "Canceled First",
            2001,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Canceled First (2001)",
            &[("Canceled.First.2001.mkv", 512)],
        )
        .await;
    let second = fixture
        .seed_title(
            "Canceled Second",
            2002,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Canceled Second (2002)",
            &[("Canceled.Second.2002.mkv", 512)],
        )
        .await;

    let preview = fixture.preview(&[&first.id, &second.id]).await;
    // The cancel lands at the boundary after the first title settled, which is
    // where a user's request would be read.
    fixture
        .operations
        .stop_after_settled_title(&first.id, false);
    let accepted = fixture
        .app
        .start_root_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: vec![first.id.clone(), second.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await
        .expect("start root move");
    let run_id = accepted
        .operation
        .job_run_id
        .clone()
        .expect("an accepted operation names its Activity run");

    let settled = fixture.settle(&accepted.operation.id).await;
    assert_eq!(settled.state, LocationOperationState::Canceled);

    let closed = fixture.settled_job_run(&run_id).await;
    assert_eq!(
        closed.status,
        crate::JobRunStatus::Warning,
        "a user-requested stop is not a job failure"
    );
    assert_eq!(closed.error_text, None);
    let summary = closed
        .summary_text
        .clone()
        .expect("a closed run summarizes");
    assert!(
        summary.contains("Canceled at a title checkpoint"),
        "the summary explains the stop, got {summary}"
    );

    // Already admitted titles may finish before cancellation is observed.
    assert_eq!(
        fixture.title(&first.id).await.root_folder_id,
        fixture.root_b_id
    );
    assert_eq!(
        fixture.title(&second.id).await.root_folder_id,
        if fixture
            .operations
            .checkpoint(&accepted.operation.id, &second.id)
            .is_some_and(|checkpoint| checkpoint.state.is_settled())
        {
            fixture.root_b_id.clone()
        } else {
            fixture.root_a_id.clone()
        }
    );
}

/// A cancel of the run that lands after the run opened and before the
/// operation row was written still reaches the operation: the move does not
/// run, and the run ends.
#[tokio::test]
async fn a_cancel_before_the_operation_row_is_written_still_stops_the_move() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Early Cancel",
            2003,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Early Cancel (2003)",
            &[("Early.Cancel.2003.mkv", 512)],
        )
        .await;
    let preview = fixture.preview(&[&title.id]).await;

    let cancelled_run = Arc::new(std::sync::Mutex::new(None::<String>));
    *fixture.operations.before_next_create.lock().unwrap() = Some(Box::new({
        let app = fixture.app.clone();
        let user = fixture.user.clone();
        let cancelled_run = cancelled_run.clone();
        move |run_id: Option<String>| {
            Box::pin(async move {
                let run_id = run_id.expect("the operation names its run");
                let run = app
                    .cancel_job_run(&user, &run_id)
                    .await
                    .expect("the open run takes the cancel");
                assert_eq!(run.status, crate::JobRunStatus::Cancelling);
                *cancelled_run.lock().unwrap() = Some(run_id);
            })
        }
    }));

    let accepted = fixture
        .app
        .start_root_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: vec![title.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await
        .expect("start root move");
    let run_id = accepted
        .operation
        .job_run_id
        .clone()
        .expect("an accepted operation names its Activity run");
    assert_eq!(
        cancelled_run.lock().unwrap().as_deref(),
        Some(run_id.as_str()),
        "the cancel landed before the operation row existed"
    );

    let settled = fixture.settle(&accepted.operation.id).await;
    assert_eq!(settled.state, LocationOperationState::Canceled);
    assert!(settled.cancel_requested);
    assert_eq!(
        fixture.title(&title.id).await.root_folder_id,
        fixture.root_a_id,
        "nothing moved"
    );
    let closed = fixture.settled_job_run(&run_id).await;
    assert!(closed.status.is_terminal());
    assert_ne!(closed.status, crate::JobRunStatus::Failed);
}

/// T036 + FR-033: an execution that dies fails its own run, and the resume that
/// picks the operation back up reports through a *fresh* run. The operation
/// points at the latest attempt, so Activity shows one row per attempt instead
/// of rewriting a finished one.
#[tokio::test]
async fn a_resumed_operation_reports_through_a_fresh_activity_run() {
    let fixture = RootMoveFixture::new().await;
    let first = fixture
        .seed_title(
            "Resumed First",
            2003,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Resumed First (2003)",
            &[("Resumed.First.2003.mkv", 512)],
        )
        .await;
    let second = fixture
        .seed_title(
            "Resumed Second",
            2004,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Resumed Second (2004)",
            &[("Resumed.Second.2004.mkv", 512)],
        )
        .await;

    let preview = fixture.preview(&[&first.id, &second.id]).await;
    // The store dies at the boundary after the first title settled: the row
    // stays non-terminal, which is what a killed process leaves behind.
    fixture
        .operations
        .crash_on_cancel_check(title_boundary_cancel_check(2, 1));
    let accepted = fixture
        .app
        .start_root_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: vec![first.id.clone(), second.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await
        .expect("start root move");
    let operation_id = accepted.operation.id.clone();
    let first_run_id = accepted
        .operation
        .job_run_id
        .clone()
        .expect("an accepted operation names its Activity run");

    // The crashed execution closes its own run as failed, while the operation
    // itself stays resumable.
    let crashed_run = fixture.settled_job_run(&first_run_id).await;
    assert_eq!(crashed_run.status, crate::JobRunStatus::Failed);
    assert!(crashed_run.error_text.is_some(), "a run that died says why");
    let interrupted = fixture
        .app
        .location_operation(&operation_id)
        .await
        .expect("read operation")
        .expect("operation row");
    assert!(
        interrupted.state.is_active(),
        "a crash never writes a terminal state, got {:?}",
        interrupted.state
    );

    let resumed_plan = fixture
        .app
        .resume_location_operation(&operation_id)
        .await
        .expect("resume")
        .plan()
        .expect("an interrupted root move is resumable");

    let repointed = fixture
        .app
        .location_operation(&operation_id)
        .await
        .expect("read operation")
        .expect("operation row");
    let second_run_id = repointed
        .job_run_id
        .clone()
        .expect("a resumed operation names a run");
    assert_ne!(
        second_run_id, first_run_id,
        "the resumed attempt gets its own run rather than reopening a settled one"
    );

    let reopened = fixture.job_run(&second_run_id).await;
    assert_eq!(reopened.job_key, crate::JobKey::LocationOperation);
    assert_eq!(reopened.status, crate::JobRunStatus::Running);
    assert_eq!(
        reopened.trigger_source,
        crate::JobTriggerSource::SystemInternal,
        "a resume continues work Scryer already owns"
    );
    assert_eq!(
        reopened.actor_user_id.as_deref(),
        Some(fixture.user.id.as_str()),
        "the run still belongs to the user who confirmed the move"
    );

    let outcome = fixture
        .app
        .run_root_move(&operation_id, &resumed_plan)
        .await
        .expect("resumed run");
    assert_eq!(outcome.state, LocationOperationState::Completed);

    let closed = fixture.settled_job_run(&second_run_id).await;
    assert_eq!(closed.status, crate::JobRunStatus::Completed);
    let earlier = fixture.job_run(&first_run_id).await;
    assert_eq!(
        (earlier.status, earlier.error_text, earlier.completed_at),
        (
            crashed_run.status,
            crashed_run.error_text.clone(),
            crashed_run.completed_at
        ),
        "the earlier attempt's row is left exactly as it settled"
    );
    assert_eq!(fixture.recorded_job_runs().await.len(), 2);
}

/// A killed process leaves its run open, and boot reconciliation spares it for
/// the resume. The resume opens a fresh run, so it must settle the one it
/// replaces; otherwise that row reads as running forever.
#[tokio::test]
async fn a_resume_closes_the_run_a_killed_process_left_open() {
    let fixture = RootMoveFixture::new().await;
    let first = fixture
        .seed_title(
            "Killed First",
            2005,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Killed First (2005)",
            &[("Killed.First.2005.mkv", 512)],
        )
        .await;
    let second = fixture
        .seed_title(
            "Killed Second",
            2006,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Killed Second (2006)",
            &[("Killed.Second.2006.mkv", 512)],
        )
        .await;

    let preview = fixture.preview(&[&first.id, &second.id]).await;
    fixture
        .operations
        .crash_on_cancel_check(title_boundary_cancel_check(2, 1));
    let accepted = fixture
        .app
        .start_root_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: vec![first.id.clone(), second.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await
        .expect("start root move");
    let operation_id = accepted.operation.id.clone();
    let first_run_id = accepted
        .operation
        .job_run_id
        .clone()
        .expect("an accepted operation names its Activity run");
    fixture.settled_job_run(&first_run_id).await;

    // A killed process never gets to close its run: put the row back the way
    // it would be left.
    {
        let mut runs = fixture.job_runs.runs.lock().await;
        let run = runs
            .iter_mut()
            .find(|run| run.id == first_run_id)
            .expect("first run");
        run.status = crate::JobRunStatus::Running;
        run.completed_at = None;
        run.error_text = None;
        run.summary_text = None;
    }

    fixture
        .app
        .resume_location_operation(&operation_id)
        .await
        .expect("resume")
        .plan()
        .expect("an interrupted root move is resumable");

    let second_run_id = fixture
        .app
        .location_operation(&operation_id)
        .await
        .expect("read operation")
        .expect("operation row")
        .job_run_id
        .expect("a resumed operation names a run");
    assert_ne!(second_run_id, first_run_id);

    let replaced = fixture.job_run(&first_run_id).await;
    assert_eq!(replaced.status, crate::JobRunStatus::Failed);
    assert!(
        replaced.completed_at.is_some(),
        "the replaced run is settled"
    );
    assert!(
        replaced.error_text.is_some(),
        "the replaced run says why it stopped"
    );
    assert_eq!(
        fixture.job_run(&second_run_id).await.status,
        crate::JobRunStatus::Running
    );
}

/// T036: the generic job trigger still refuses to start a location operation.
/// Activity shows these runs, but only the location mutation may open one —
/// otherwise a second runner could pick up an operation another one owns.
#[tokio::test]
async fn the_generic_job_trigger_still_refuses_to_start_a_location_operation() {
    assert!(
        !crate::JobKey::LocationOperation.manual_trigger_allowed(),
        "a location operation is started from its own mutation"
    );

    let fixture = RootMoveFixture::new().await;
    let error = fixture
        .app
        .trigger_job(&fixture.user, crate::JobKey::LocationOperation)
        .await
        .expect_err("the generic path refuses");
    assert_matches!(
        error,
        crate::AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. },
        "refusing a manual trigger is a validation error, got {error:?}"
    );
}

/// A source folder that vanished from disk blocks its title instead of erroring
/// the whole preview. That state is exactly the "Files are already there" user
/// (US3): they moved the folder by hand, and the dialog's first preview is the
/// managed one - an opaque failure here would be their first impression of
/// adoption.
#[tokio::test]
async fn a_vanished_source_folder_blocks_the_title_instead_of_failing_the_preview() {
    let fixture = RootMoveFixture::new().await;
    let title = fixture
        .seed_title(
            "Gone By Hand",
            2024,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Gone By Hand (2024)",
            &[("Gone.By.Hand.2024.1080p.mkv", 4096)],
        )
        .await;

    std::fs::remove_dir_all(fixture.root_a().join("Gone By Hand (2024)"))
        .expect("remove the source folder the way a user's mv would");

    let preview = fixture.preview(&[&title.id]).await;

    assert_eq!(preview.plan.classification.needs_resolution, 1);
    assert!(preview.plan.blocks_start());
    let blocked = preview
        .plan
        .sections
        .iter()
        .filter(|section| section.kind == PlanItemKind::Blocked)
        .flat_map(|section| section.items.items.iter())
        .next()
        .expect("the vanished folder is a named blocked item, not an error");
    let detail = blocked.detail.as_deref().unwrap_or_default();
    assert!(
        detail.contains("Files are already there"),
        "the refusal points at the adoption mode: {detail}"
    );
}

/// The title a vanished source folder blocks is *listed* as blocked, not only
/// counted: the preview's classification groups are what the move dialog
/// renders its blocked rows and deselect controls from (FR-016), so a title the
/// counts call needs-resolution but the groups still call a root move would
/// block the start with nothing on screen to deselect.
#[tokio::test]
async fn a_vanished_source_folder_moves_the_title_into_the_needs_resolution_group() {
    let fixture = RootMoveFixture::new().await;
    let gone = fixture
        .seed_title(
            "Gone By Hand",
            2024,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Gone By Hand (2024)",
            &[("Gone.By.Hand.2024.1080p.mkv", 4096)],
        )
        .await;
    let still_here = fixture
        .seed_title(
            "Still Here",
            2023,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Still Here (2023)",
            &[("Still.Here.2023.1080p.mkv", 4096)],
        )
        .await;

    std::fs::remove_dir_all(fixture.root_a().join("Gone By Hand (2024)"))
        .expect("remove the source folder the way a user's mv would");

    let preview = fixture.preview(&[&gone.id, &still_here.id]).await;

    let classification = &preview.classification;
    assert_eq!(
        classification.title_ids_in(TitleLocationClass::NeedsResolution),
        vec![gone.id.clone()],
        "the unreadable title is grouped as blocked"
    );
    assert_eq!(
        classification.title_ids_in(TitleLocationClass::RootMove),
        vec![still_here.id.clone()],
        "the readable title still moves"
    );
    assert_eq!(classification.blocking_title_ids(), vec![gone.id.clone()]);
    assert_eq!(
        classification.counts, preview.plan.classification,
        "the groups and the plan's counts are the same numbers"
    );
    let blocked = classification
        .classification_of(&gone.id)
        .expect("the blocked title is classified");
    assert_eq!(
        blocked.reason_code.as_deref(),
        Some(
            crate::location::classify::reason_codes::TitleLocationReason::SourceFolderUnreadable
                .code()
        )
    );
    let reason = blocked.reason.as_deref().unwrap_or_default();
    assert!(
        reason.contains("could not be read") && reason.contains("Gone By Hand"),
        "the group carries the planner's reason, naming the title: {reason}"
    );
}

/// Every file and directory under `base`, relative, so a test can prove a
/// preview or a refused start touched nothing.
fn tree_snapshot(base: &Path) -> Vec<(PathBuf, u64)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(PathBuf, u64)>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let metadata = entry.metadata().expect("stat snapshot entry");
            let relative = path.strip_prefix(base).expect("relative").to_path_buf();
            if metadata.is_dir() {
                out.push((relative, 0));
                walk(base, &path, out);
            } else {
                out.push((relative, metadata.len()));
            }
        }
    }
    let mut out = Vec::new();
    walk(base, base, &mut out);
    out.sort();
    out
}

/// A title whose recorded folder is a library root, an ancestor of one, or
/// somewhere outside every root of its library is held back from a move:
/// planning would otherwise walk that folder and move every title beneath it.
/// The healthy title in the same selection still moves, the refused titles are
/// named with the reason, the start is refused, and nothing on disk changes.
#[tokio::test]
async fn a_recorded_folder_that_is_not_a_title_folder_is_refused_by_a_move() {
    let fixture = RootMoveFixture::new().await;
    let healthy = fixture
        .seed_title(
            "Healthy Fixture",
            2021,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Healthy Fixture (2021)",
            &[("Healthy.Fixture.2021.1080p.mkv", 2048)],
        )
        .await;
    let outside = fixture.temp.path().join("elsewhere");
    std::fs::create_dir_all(&outside).expect("create outside folder");
    let mut refused = Vec::new();
    for (name, recorded) in [
        ("Root Folder Fixture", fixture.root_a()),
        ("Above Root Fixture", fixture.temp.path().to_path_buf()),
        ("Outside Fixture", outside.clone()),
    ] {
        let title = fixture
            .seed_title(
                name,
                2022,
                &fixture.root_a_id,
                &fixture.root_a(),
                &format!("{name} (2022)"),
                &[(&format!("{}.mkv", name.replace(' ', ".")), 1024)],
            )
            .await;
        fixture
            .app
            .services
            .catalog
            .titles
            .set_folder_path(&title.id, recorded.to_string_lossy().as_ref())
            .await
            .expect("record a damaged folder");
        refused.push(title.id);
    }
    let before = tree_snapshot(fixture.temp.path());

    let mut selection = vec![healthy.id.as_str()];
    selection.extend(refused.iter().map(String::as_str));
    let preview = fixture.preview(&selection).await;

    let classification = &preview.classification;
    assert_eq!(
        classification.title_ids_in(TitleLocationClass::RootMove),
        vec![healthy.id.clone()]
    );
    assert_eq!(
        classification.title_ids_in(TitleLocationClass::NeedsResolution),
        refused
    );
    for title_id in &refused {
        let blocked = classification
            .classification_of(title_id)
            .expect("refused title is classified");
        assert_eq!(
            blocked.reason_code.as_deref(),
            Some(crate::location::classify::reason_codes::TitleLocationReason::SourceFolderNotATitleFolder.code())
        );
        assert!(
            blocked
                .reason
                .as_deref()
                .unwrap_or_default()
                .contains("correct the title's folder"),
            "{:?}",
            blocked.reason
        );
    }
    assert!(preview.plan.blocks_start());
    let planned_files = preview
        .execution
        .titles
        .iter()
        .flat_map(|title| title.files.iter().map(move |file| (&title.title_id, file)))
        .collect::<Vec<_>>();
    assert!(
        planned_files
            .iter()
            .all(|(title_id, _)| **title_id == healthy.id),
        "only the healthy title contributes files"
    );

    let start = fixture
        .app
        .start_root_move(
            &fixture.user,
            StartRootMoveRequest {
                title_ids: selection.iter().map(|id| (*id).to_string()).collect(),
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
                confirmation: PlanConfirmationRequest {
                    fingerprint: preview.plan.fingerprint.clone(),
                    typed_confirmation: None,
                },
            },
        )
        .await;
    assert!(
        start.is_err(),
        "a selection holding a refused title cannot start"
    );
    assert_eq!(tree_snapshot(fixture.temp.path()), before);
    for title_id in &refused {
        assert_eq!(
            fixture.media_paths(title_id).await.len(),
            1,
            "the refused title's catalog is untouched"
        );
    }
}

// ── Name collisions in the preview: the quick check, and what it reads ───────

mod name_collisions {
    use crate::location::collisions::DestinationItem;
    use crate::location::operations::quick_check_name_collisions;
    use crate::location::root_move::SourceFile;
    use crate::stored_paths::path_to_stored_string;
    use std::path::{Path, PathBuf};

    fn source_file(id: &str, path: &Path) -> SourceFile {
        SourceFile {
            media_file_id: Some(id.to_string()),
            sampled_proof: None,
            path: path.to_path_buf(),
            relative_path: Some(path.file_name().unwrap().into()),
            size_bytes: std::fs::metadata(path).unwrap().len(),
            source_content: None,
        }
    }

    fn destination_entry(path: &Path) -> DestinationItem {
        let size = std::fs::metadata(path).unwrap().len();
        DestinationItem::companion(path.file_name().unwrap().to_string_lossy(), size)
            .with_path(path_to_stored_string(path))
    }

    fn pair(dir: &Path, source_bytes: &[u8], destination_bytes: &[u8]) -> (PathBuf, PathBuf) {
        let source = dir.join("src").join("episode.mkv");
        let destination = dir.join("dst").join("episode.mkv");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::write(&source, source_bytes).unwrap();
        std::fs::write(&destination, destination_bytes).unwrap();
        (source, destination)
    }

    /// FR-073: a same-sized pair under one name is checked by the disk
    /// service, and identical content gives both sides one marker — the
    /// planner's "may merge".
    #[tokio::test]
    async fn a_same_sized_pair_is_checked_and_marked_alike() {
        let dir = tempfile::tempdir().unwrap();
        let (source, destination) = pair(dir.path(), b"same bytes", b"same bytes");
        let mut files = vec![source_file("mf-src", &source)];
        let mut entries = vec![destination_entry(&destination)];

        quick_check_name_collisions(&mut files, &mut entries).await;

        assert!(files[0].sampled_proof.is_some());
        assert_eq!(files[0].sampled_proof, entries[0].content.sampled_proof);
    }

    /// Same size, different bytes: both sides are marked and the markers
    /// disagree, which is all the planner needs to rule the pair different.
    #[tokio::test]
    async fn a_same_sized_pair_with_different_bytes_yields_different_markers() {
        let dir = tempfile::tempdir().unwrap();
        let (source, destination) = pair(dir.path(), b"same length", b"SAME LENGTH");
        let mut files = vec![source_file("mf-src", &source)];
        let mut entries = vec![destination_entry(&destination)];

        quick_check_name_collisions(&mut files, &mut entries).await;

        assert!(files[0].sampled_proof.is_some());
        assert!(entries[0].content.sampled_proof.is_some());
        assert_ne!(files[0].sampled_proof, entries[0].content.sampled_proof);
    }

    /// A size difference already rules the pair out, so neither side is read;
    /// the destination's size is refreshed from disk so the planner compares
    /// what is there now rather than what the listing said.
    #[tokio::test]
    async fn a_size_difference_leaves_both_sides_unsampled() {
        let dir = tempfile::tempdir().unwrap();
        let (source, destination) = pair(dir.path(), b"small", b"a longer file");
        let mut files = vec![source_file("mf-src", &source)];
        let mut entries = vec![destination_entry(&destination)];
        entries[0].content.size_bytes = 5;

        quick_check_name_collisions(&mut files, &mut entries).await;

        assert_eq!(files[0].sampled_proof, None);
        assert_eq!(entries[0].content.sampled_proof, None);
        assert_eq!(
            entries[0].content.size_bytes, 13,
            "the size comes from a fresh stat"
        );
    }

    /// A source with no destination entry under its name has nothing to
    /// compare against and is not read.
    #[tokio::test]
    async fn a_file_without_a_colliding_name_is_not_sampled() {
        let dir = tempfile::tempdir().unwrap();
        let (source, destination) = pair(dir.path(), b"bytes", b"bytes");
        let other = destination.with_file_name("other.mkv");
        std::fs::rename(&destination, &other).unwrap();
        let mut files = vec![source_file("mf-src", &source)];
        let mut entries = vec![destination_entry(&other)];

        quick_check_name_collisions(&mut files, &mut entries).await;

        assert_eq!(files[0].sampled_proof, None);
        assert_eq!(entries[0].content.sampled_proof, None);
    }

    /// Two source files that land on one destination name (the shape a
    /// case-sensitive volume produces under a case-insensitive rule): the
    /// first file's check marks the destination, and the second file neither
    /// resets that marker nor is read itself when its size rules it out.
    #[tokio::test]
    async fn two_source_files_folding_to_one_destination_name_share_its_sample() {
        let dir = tempfile::tempdir().unwrap();
        let small = dir.path().join("src").join("a").join("episode.mkv");
        let large = dir.path().join("src").join("b").join("episode.mkv");
        let destination = dir.path().join("dst").join("episode.mkv");
        for path in [&small, &large, &destination] {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        }
        std::fs::write(&small, b"bytes").unwrap();
        std::fs::write(&destination, b"bytes").unwrap();
        std::fs::write(&large, b"rather more bytes").unwrap();
        let mut files = vec![
            source_file("mf-small", &small),
            source_file("mf-large", &large),
        ];
        let mut entries = vec![destination_entry(&destination)];

        quick_check_name_collisions(&mut files, &mut entries).await;

        assert!(files[0].sampled_proof.is_some());
        assert_eq!(files[0].sampled_proof, entries[0].content.sampled_proof);
        assert_eq!(files[1].sampled_proof, None);
    }

    // Inode identity is a unix notion; `same_regular_file` has no Windows arm,
    // so a hardlinked pair there is compared by content like any other.
    #[cfg(unix)]
    #[tokio::test]
    async fn the_same_regular_file_on_both_sides_is_never_its_own_duplicate() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("src").join("episode.mkv");
        let destination = dir.path().join("dst").join("episode.mkv");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::write(&source, b"one inode").unwrap();
        std::fs::hard_link(&source, &destination).unwrap();
        let mut files = vec![source_file("mf-src", &source)];
        let mut entries = vec![destination_entry(&destination)];

        quick_check_name_collisions(&mut files, &mut entries).await;

        // Matching samples would read as "may merge" and invite the transfer
        // to drop the source, which here is the destination's only inode.
        assert_eq!(files[0].sampled_proof, None);
        assert_eq!(entries[0].content.sampled_proof, None);
    }
}

impl RootMoveFixture {
    async fn start_with(
        &self,
        title_ids: &[&str],
        fingerprint: &crate::location::preview::PlanFingerprint,
    ) -> AppResult<crate::location::operations::LocationOperationAccepted> {
        self.app
            .start_root_move(
                &self.user,
                StartRootMoveRequest {
                    title_ids: title_ids.iter().map(|id| (*id).to_string()).collect(),
                    destination: DestinationRequest::to_root(self.root_b_id.clone()),
                    confirmation: PlanConfirmationRequest {
                        fingerprint: fingerprint.clone(),
                        typed_confirmation: None,
                    },
                },
            )
            .await
    }
}

#[tokio::test]
async fn confirming_a_preview_reuses_its_plan_instead_of_walking_the_folders_again() {
    let fixture = RootMoveFixture::new().await;
    fixture
        .app
        .services
        .identity
        .users
        .create(fixture.user.clone(), Default::default())
        .await
        .unwrap();
    let title = fixture
        .seed_title(
            "Synthetic Fixture 0001",
            2001,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Synthetic Fixture 0001 (2001)",
            &[("Synthetic.Fixture.0001.2001.1080p.mkv", 2048)],
        )
        .await;
    let previewed = fixture.preview(&[&title.id]).await;

    // A file the catalog does not track appears after the preview. Only a
    // folder walk can see it, so a fresh preview states a different plan…
    let source_folder = fixture.root_a().join("Synthetic Fixture 0001 (2001)");
    std::fs::write(
        source_folder.join("Synthetic.Fixture.0001.2001.nfo"),
        b"nfo",
    )
    .expect("write untracked file");
    let fresh = fixture.preview(&[&title.id]).await;
    assert_ne!(fresh.plan.fingerprint, previewed.plan.fingerprint);

    // …but confirming the first preview reuses the plan it was built from,
    // because no catalog or configuration fact behind it changed.
    let accepted = fixture
        .start_with(&[&title.id], &previewed.plan.fingerprint)
        .await
        .expect("the previewed plan is reused");
    // The source folder still holds a file the plan never named, so the move
    // finishes with a warning rather than removing that folder.
    let operation = fixture.settle(&accepted.operation.id).await;
    assert_eq!(
        operation.state,
        LocationOperationState::CompletedWithWarnings
    );

    let destination_folder = fixture.root_b().join("Synthetic Fixture 0001 (2001)");
    assert!(
        destination_folder
            .join("Synthetic.Fixture.0001.2001.1080p.mkv")
            .exists()
    );
    // The file the plan never named is kept where it was.
    assert!(
        source_folder
            .join("Synthetic.Fixture.0001.2001.nfo")
            .exists()
    );
}

#[tokio::test]
async fn a_catalog_change_after_the_preview_refuses_the_confirmation_as_stale() {
    let fixture = RootMoveFixture::new().await;
    fixture
        .app
        .services
        .identity
        .users
        .create(fixture.user.clone(), Default::default())
        .await
        .unwrap();
    let title = fixture
        .seed_title(
            "Synthetic Fixture 0002",
            2002,
            &fixture.root_a_id,
            &fixture.root_a(),
            "Synthetic Fixture 0002 (2002)",
            &[("Synthetic.Fixture.0002.2002.1080p.mkv", 2048)],
        )
        .await;
    let previewed = fixture.preview(&[&title.id]).await;

    // A second tracked file joins the title after the preview.
    let source_folder = fixture.root_a().join("Synthetic Fixture 0002 (2002)");
    let added = source_folder.join("Synthetic.Fixture.0002.2002.2160p.mkv");
    std::fs::write(&added, vec![b'x'; 1024]).expect("write added file");
    fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: added.to_string_lossy().to_string(),
            size_bytes: 1024,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed added media file row");

    let refused = fixture
        .start_with(&[&title.id], &previewed.plan.fingerprint)
        .await
        .expect_err("a plan whose facts changed is never executed");
    assert_matches!(
        refused,
        AppError::LocationPlanRefused {
            code: crate::location::preview::PlanConfirmationError::Stale,
            ..
        },
        "expected a stale-plan refusal, got {refused:?}"
    );
    assert!(
        source_folder
            .join("Synthetic.Fixture.0002.2002.1080p.mkv")
            .exists()
    );
}

mod lifecycle_moves {
    //! A lifecycle rule's `move_to_root` and `move_to_library` actions run
    //! through the same managed move an operator starts, so the files are
    //! copied and verified before the source is released.

    use super::*;
    use crate::lifecycle_rules::action_execution::execution_reason;
    use crate::lifecycle_rules::title_actions::{LifecycleMoveOutcome, LifecycleMoveTarget};

    async fn started_operation(outcome: LifecycleMoveOutcome) -> String {
        match outcome {
            LifecycleMoveOutcome::Started { operation_id, .. } => operation_id,
            other => panic!("expected the move to start, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_rule_move_to_another_root_lands_the_files_and_leaves_unrelated_files_alone() {
        let fixture = RootMoveFixture::new().await;
        let title = fixture
            .seed_title(
                "Synthetic Rule Move",
                2021,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Synthetic Rule Move (2021)",
                &[
                    ("Synthetic.Rule.Move.2021.1080p.mkv", 2048),
                    ("movie.nfo", 64),
                ],
            )
            .await;
        let neighbour = fixture
            .seed_title(
                "Synthetic Neighbour",
                2020,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Synthetic Neighbour (2020)",
                &[("Synthetic.Neighbour.2020.1080p.mkv", 1024)],
            )
            .await;
        let loose_source = fixture.root_a().join("loose-note.txt");
        let loose_destination = fixture.root_b().join("already-here.txt");
        std::fs::write(&loose_source, b"unrelated").expect("write loose source file");
        std::fs::write(&loose_destination, b"unrelated").expect("write loose destination file");

        // A trailing separator names the same configured root.
        let root_b = format!("{}/", fixture.root_b().display());
        let outcome = fixture
            .app
            .lifecycle_move_title(&title, LifecycleMoveTarget::Root(&root_b))
            .await
            .expect("ask for the move");
        if let LifecycleMoveOutcome::Started {
            library_id,
            root_id,
            ..
        } = &outcome
        {
            assert_eq!(library_id, &fixture.library_id());
            assert_eq!(root_id.as_deref(), Some(fixture.root_b_id.as_str()));
        }
        let operation = fixture.settle(&started_operation(outcome).await).await;
        assert_eq!(operation.state, LocationOperationState::Completed);

        let destination = fixture.root_b().join("Synthetic Rule Move (2021)");
        assert!(
            destination
                .join("Synthetic.Rule.Move.2021.1080p.mkv")
                .exists()
        );
        assert!(destination.join("movie.nfo").exists());
        assert!(!fixture.root_a().join("Synthetic Rule Move (2021)").exists());
        let moved = fixture.title(&title.id).await;
        assert_eq!(moved.root_folder_id, fixture.root_b_id);
        assert!(
            fixture
                .verifications()
                .iter()
                .all(|record| record.outcome.permits_source_removal())
        );

        // Nothing outside the moved title's folder changed.
        assert!(
            fixture
                .root_a()
                .join("Synthetic Neighbour (2020)")
                .join("Synthetic.Neighbour.2020.1080p.mkv")
                .exists()
        );
        assert_eq!(
            fixture.title(&neighbour.id).await.root_folder_id,
            fixture.root_a_id
        );
        assert_eq!(std::fs::read(&loose_source).unwrap(), b"unrelated");
        assert_eq!(std::fs::read(&loose_destination).unwrap(), b"unrelated");

        // Asking again once it landed starts nothing.
        assert_eq!(
            fixture
                .app
                .lifecycle_move_title(&moved, LifecycleMoveTarget::Root(&root_b))
                .await
                .unwrap(),
            LifecycleMoveOutcome::AlreadyThere
        );
    }

    #[tokio::test]
    async fn a_rule_move_to_another_library_lands_the_title_there() {
        let fixture = RootMoveFixture::new().await;
        std::fs::create_dir_all(fixture.root_c()).expect("create root c");
        let archive = fixture
            .app
            .create_library(
                &fixture.user,
                MediaFacet::Movie,
                "Archive".to_string(),
                vec![LibraryRootDraft {
                    id: None,
                    path: fixture.root_c().to_string_lossy().to_string(),
                    is_default: true,
                }],
                None,
            )
            .await
            .expect("create the archive library");
        let title = fixture
            .seed_title(
                "Synthetic Library Move",
                2022,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Synthetic Library Move (2022)",
                &[("Synthetic.Library.Move.2022.1080p.mkv", 1024)],
            )
            .await;

        let outcome = fixture
            .app
            .lifecycle_move_title(&title, LifecycleMoveTarget::Library("Archive"))
            .await
            .expect("ask for the move");
        let operation = fixture.settle(&started_operation(outcome).await).await;
        assert_eq!(operation.state, LocationOperationState::Completed);
        let moved = fixture.title(&title.id).await;
        assert_eq!(moved.library_id, archive.id);
        assert!(
            fixture
                .root_c()
                .join("Synthetic Library Move (2022)")
                .join("Synthetic.Library.Move.2022.1080p.mkv")
                .exists()
        );
    }

    #[tokio::test]
    async fn a_rule_move_runs_as_the_operation_id_recorded_before_it_started() {
        let fixture = RootMoveFixture::new().await;
        let title = fixture
            .seed_title(
                "Synthetic Recorded Move",
                2023,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Synthetic Recorded Move (2023)",
                &[("Synthetic.Recorded.Move.2023.1080p.mkv", 1024)],
            )
            .await;
        let root_b = fixture.root_b().to_string_lossy().to_string();
        let planned = fixture
            .app
            .lifecycle_resolve_move(&title, LifecycleMoveTarget::Root(&root_b))
            .await
            .expect("resolve the move")
            .expect("the move has somewhere to go");
        assert_eq!(planned.library_id, fixture.library_id());
        assert_eq!(planned.root_id.as_deref(), Some(fixture.root_b_id.as_str()));

        // Before the move is asked for, its recorded id names no operation.
        let recorded = "synthetic-recorded-operation".to_string();
        assert!(
            !fixture
                .app
                .lifecycle_any_move_operation_completed(std::slice::from_ref(&recorded))
                .await
                .expect("read operations")
        );

        let operation_id = started_operation(
            fixture
                .app
                .lifecycle_start_move(&title, planned, Some(recorded.clone()))
                .await
                .expect("start the move"),
        )
        .await;
        assert_eq!(operation_id, recorded);
        let operation = fixture.settle(&operation_id).await;
        assert_eq!(operation.state, LocationOperationState::Completed);
        assert_eq!(
            fixture.title(&title.id).await.root_folder_id,
            fixture.root_b_id
        );
        assert!(
            fixture
                .app
                .lifecycle_any_move_operation_completed(&[
                    "synthetic-never-created".to_string(),
                    recorded,
                ])
                .await
                .expect("read operations"),
            "the completed operation the step recorded is what vouches for the move"
        );
    }

    #[tokio::test]
    async fn a_rule_move_that_cannot_place_the_files_keeps_the_source() {
        let fixture = RootMoveFixture::new().await;
        let title = fixture
            .seed_title(
                "Synthetic Blocked Rule",
                2022,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Synthetic Blocked Rule (2022)",
                &[("Synthetic.Blocked.Rule.2022.1080p.mkv", 1024)],
            )
            .await;
        // A plain file where the destination folder has to go.
        std::fs::write(
            fixture.root_b().join("Synthetic Blocked Rule (2022)"),
            b"not a directory",
        )
        .expect("occupy the destination path");

        let root_b = fixture.root_b().to_string_lossy().to_string();
        let outcome = fixture
            .app
            .lifecycle_move_title(&title, LifecycleMoveTarget::Root(&root_b))
            .await
            .expect("ask for the move");
        let operation = fixture.settle(&started_operation(outcome).await).await;
        assert_eq!(operation.state, LocationOperationState::Failed);

        let unmoved = fixture.title(&title.id).await;
        assert_eq!(unmoved.root_folder_id, fixture.root_a_id);
        assert!(
            fixture
                .root_a()
                .join("Synthetic Blocked Rule (2022)")
                .join("Synthetic.Blocked.Rule.2022.1080p.mkv")
                .exists(),
            "the source content is untouched"
        );
        assert_eq!(
            std::fs::read(fixture.root_b().join("Synthetic Blocked Rule (2022)")).unwrap(),
            b"not a directory",
            "the file in the way is preserved"
        );
    }

    #[tokio::test]
    async fn a_rule_move_to_a_root_outside_the_titles_library_holds_without_touching_files() {
        let fixture = RootMoveFixture::new().await;
        let title = fixture
            .seed_title(
                "Synthetic Held Rule",
                2019,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Synthetic Held Rule (2019)",
                &[("Synthetic.Held.Rule.2019.1080p.mkv", 512)],
            )
            .await;
        let elsewhere = fixture.temp.path().join("not-a-root");
        std::fs::create_dir_all(&elsewhere).unwrap();

        let outcome = fixture
            .app
            .lifecycle_move_title(
                &title,
                LifecycleMoveTarget::Root(elsewhere.to_string_lossy().as_ref()),
            )
            .await
            .unwrap();
        assert_eq!(
            outcome,
            LifecycleMoveOutcome::Held(execution_reason::ExecutionReason::MoveRootNotInLibrary)
        );
        let outcome = fixture
            .app
            .lifecycle_move_title(&title, LifecycleMoveTarget::Library("Synthetic Missing"))
            .await
            .unwrap();
        assert_eq!(
            outcome,
            LifecycleMoveOutcome::Held(execution_reason::ExecutionReason::MoveLibraryUnresolved)
        );
        assert!(fixture.operations.operation_count() == 0);
        assert!(
            fixture
                .root_a()
                .join("Synthetic Held Rule (2019)")
                .join("Synthetic.Held.Rule.2019.1080p.mkv")
                .exists()
        );
        assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn a_rule_move_to_the_titles_own_root_or_library_is_a_no_op() {
        let fixture = RootMoveFixture::new().await;
        let title = fixture
            .seed_title(
                "Synthetic Settled Rule",
                2018,
                &fixture.root_a_id,
                &fixture.root_a(),
                "Synthetic Settled Rule (2018)",
                &[("Synthetic.Settled.Rule.2018.1080p.mkv", 512)],
            )
            .await;
        let root_a = fixture.root_a().to_string_lossy().to_string();
        for target in [
            LifecycleMoveTarget::Root(&root_a),
            LifecycleMoveTarget::Library("Movies"),
        ] {
            assert_eq!(
                fixture
                    .app
                    .lifecycle_move_title(&title, target)
                    .await
                    .unwrap(),
                LifecycleMoveOutcome::AlreadyThere
            );
        }
        assert!(fixture.operations.operation_count() == 0);
    }
}

/// A move inside one library answers for the root it goes to, and only that.
#[tokio::test]
async fn a_move_onto_a_root_holding_an_unreadable_title_is_refused() {
    let mut fixture = RootMoveFixture::new().await;
    let title = fixture
        .create_title("Emberfall", 2016, &fixture.root_a_id)
        .await;
    let readable = fixture.app.clone();
    let library_id = fixture.library_id();

    fixture.app = with_unreadable_title(&readable, &library_id, &fixture.root_b_id).await;
    let error = fixture
        .app
        .preview_root_move(
            &fixture.user,
            RootMovePreviewRequest {
                title_ids: vec![title.id.clone()],
                destination: DestinationRequest::to_root(fixture.root_b_id.clone()),
            },
        )
        .await
        .expect_err("the preview is refused");
    assert_eq!(
        error.validation_reason(),
        Some("LOCATION_DESTINATION_HOLDS_UNREADABLE_TITLES")
    );

    fixture.app = with_unreadable_title(&readable, &library_id, &fixture.root_a_id).await;
    fixture.preview(&[&title.id]).await;
}
