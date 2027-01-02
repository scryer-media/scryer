//! The bulk delete of an explicit choice of media files: what it takes, what
//! it leaves alone, and what it refuses.

use super::*;
use crate::{MediaFileDeletionExclusion, MediaFileDisposal, MediaFileRequestRefusal};

const FIRST: &str = "Emberfall/Season 01/Emberfall - S01E01.mkv";
const SECOND: &str = "Emberfall/Season 01/Emberfall - S01E02.mkv";

impl EpisodeDeleteFixture {
    /// A second title with one file in its own folder under `root`.
    async fn add_other_title(
        &self,
        facet: MediaFacet,
        root: &Path,
        name: &str,
    ) -> (String, PathBuf) {
        let title = self
            .app
            .add_title(
                &self.admin,
                NewTitle {
                    name: name.into(),
                    facet,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create the other title");
        let folder = root.join(name);
        std::fs::create_dir_all(&folder).expect("create the other title's folder");
        self.app
            .services
            .catalog
            .titles
            .set_folder_path(&title.id, &folder.to_string_lossy())
            .await
            .expect("record the other title's folder");
        let path = folder.join(format!("{name}.mkv"));
        std::fs::write(&path, b"other video").expect("write the other title's file");
        let file_id = self
            .app
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id,
                file_path: path.to_string_lossy().into_owned(),
                size_bytes: 11,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("insert the other title's file");
        (file_id, path)
    }

    async fn is_cataloged(&self, file_id: &str) -> bool {
        self.app
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await
            .expect("read the media file")
            .is_some()
    }

    async fn preview_chosen(&self, file_ids: &[String]) -> crate::DeleteMediaFilesPreview {
        self.app
            .preview_delete_media_files(&self.admin, file_ids)
            .await
            .expect("preview the chosen files")
    }

    async fn delete_chosen(
        &self,
        file_ids: &[String],
        fingerprint: &str,
        typed_confirmation: Option<&str>,
        disposal: MediaFileDisposal,
    ) -> AppResult<crate::DeleteMediaFilesJobAccepted> {
        self.app
            .start_delete_media_files_job(
                &self.admin,
                file_ids,
                true,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: fingerprint.to_string(),
                    typed_confirmation: typed_confirmation.map(str::to_string),
                }),
                disposal,
                None,
            )
            .await
    }

    async fn turn_recycle_bin(&self, on: bool) {
        self.app
            .services
            .config
            .settings
            .upsert_setting_json(
                crate::SETTINGS_SCOPE_MEDIA,
                crate::RECYCLE_BIN_ENABLED_KEY,
                None,
                on.to_string(),
                crate::SETTINGS_SOURCE_TYPED_GRAPHQL,
                None,
            )
            .await
            .expect("set the recycle bin");
    }
}

fn exclusion_of(
    preview: &crate::DeleteMediaFilesPreview,
    file_id: &str,
) -> Option<MediaFileDeletionExclusion> {
    preview
        .items
        .iter()
        .find(|item| item.file_id == file_id)
        .expect("every chosen file is previewed")
        .exclusion
}

fn exclusions(excluded: &[crate::ExcludedMediaFile]) -> Vec<(&str, MediaFileDeletionExclusion)> {
    excluded
        .iter()
        .map(|file| (file.file_id.as_str(), file.reason))
        .collect()
}

fn files_holding(root: &Path, bytes: &[u8]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).expect("read folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if std::fs::read(&path).is_ok_and(|content| content == bytes) {
                found.push(path);
            }
        }
    }
    found
}

#[tokio::test]
async fn the_chosen_files_of_several_titles_go_and_every_other_file_stays() {
    let fixture = seed_episode_delete_fixture().await;
    let chosen = fixture.add_episode_file(FIRST, "episode-1").await;
    let neighbour = fixture.add_episode_file(SECOND, "episode-2").await;
    let root = fixture.root.clone();
    let (other_chosen, other_path) = fixture
        .add_other_title(MediaFacet::Series, &root, "Cinderwake")
        .await;
    let (bystander, bystander_path) = fixture
        .add_other_title(MediaFacet::Series, &root, "Ashgrove")
        .await;
    let untracked = root.join("Emberfall/Season 01/notes.txt");
    std::fs::write(&untracked, b"kept notes").unwrap();

    // Named twice, in either order: one delete each.
    let file_ids = vec![other_chosen.clone(), chosen.clone(), other_chosen.clone()];
    let preview = fixture.preview_chosen(&file_ids).await;
    assert_eq!(preview.items.len(), 2);
    assert_eq!(preview.preview.media_count, 2);
    assert!(preview.items.iter().all(|item| item.exclusion.is_none()));

    let accepted = fixture
        .delete_chosen(
            &file_ids,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Permanent,
        )
        .await
        .expect("the confirmed choice is accepted");
    let mut expected = vec![chosen.clone(), other_chosen.clone()];
    expected.sort();
    assert_eq!(accepted.accepted_file_ids, expected);
    assert!(accepted.excluded.is_empty());

    let run = fixture.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert_eq!(
        summary_ids(&fixture.run_summary(&run), "deletedFileIds"),
        expected
    );
    assert!(!root.join(FIRST).exists());
    assert!(!other_path.exists());
    assert!(!fixture.is_cataloged(&chosen).await);
    assert!(!fixture.is_cataloged(&other_chosen).await);

    assert_eq!(std::fs::read(root.join(SECOND)).unwrap(), b"video");
    assert_eq!(std::fs::read(&bystander_path).unwrap(), b"other video");
    assert_eq!(std::fs::read(&untracked).unwrap(), b"kept notes");
    assert!(fixture.is_cataloged(&neighbour).await);
    assert!(fixture.is_cataloged(&bystander).await);
}

#[tokio::test]
async fn a_changed_choice_or_set_of_paths_refuses_the_whole_delete() {
    let fixture = seed_episode_delete_fixture().await;
    let first = fixture.add_episode_file(FIRST, "episode-1").await;
    let second = fixture.add_episode_file(SECOND, "episode-2").await;
    let both = vec![first.clone(), second.clone()];

    // Confirmed for one file, sent for two.
    let one = fixture.preview_chosen(std::slice::from_ref(&first)).await;
    let error = fixture
        .delete_chosen(
            &both,
            &one.preview.fingerprint,
            None,
            MediaFileDisposal::Permanent,
        )
        .await
        .expect_err("the confirmed choice is another one");
    assert_eq!(
        error.validation_reason(),
        Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code())
    );

    // An .nfo appeared beside one of the two since: it would go with its file,
    // and nobody confirmed that.
    let preview = fixture.preview_chosen(&both).await;
    let nfo = fixture.root.join(SECOND).with_extension("nfo");
    std::fs::write(&nfo, b"kept metadata").unwrap();
    let error = fixture
        .delete_chosen(
            &both,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Permanent,
        )
        .await
        .expect_err("the delete would take more than was confirmed");
    assert_eq!(
        error.validation_reason(),
        Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code())
    );

    let error = fixture
        .app
        .start_delete_media_files_job(
            &fixture.admin,
            &both,
            true,
            None,
            MediaFileDisposal::Permanent,
            None,
        )
        .await
        .expect_err("a delete from disk needs its confirmation");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::CatalogReason::parse),
        Some(crate::CatalogReason::DeletePreviewConfirmationRequiredBeforeDeletingFilesDisk)
    );

    assert!(fixture.deletion_runs().await.is_empty());
    assert_eq!(fixture.remaining_file_ids().await.len(), 2);
    assert_eq!(std::fs::read(fixture.root.join(FIRST)).unwrap(), b"video");
    assert_eq!(std::fs::read(fixture.root.join(SECOND)).unwrap(), b"video");
    assert_eq!(std::fs::read(&nfo).unwrap(), b"kept metadata");
}

#[tokio::test]
async fn a_large_choice_needs_the_typed_confirmation() {
    let fixture = seed_episode_delete_fixture().await;
    let mut file_ids = Vec::new();
    for number in 0..101 {
        file_ids.push(
            fixture
                .add_episode_file(
                    &format!("Emberfall/Season 01/Emberfall - {number:03}.mkv"),
                    &format!("episode-{number}"),
                )
                .await,
        );
    }
    let preview = fixture.preview_chosen(&file_ids).await;
    assert!(preview.preview.requires_typed_confirmation);

    for typed in [None, Some("REMOVE")] {
        let error = fixture
            .delete_chosen(
                &file_ids,
                &preview.preview.fingerprint,
                typed,
                MediaFileDisposal::Permanent,
            )
            .await
            .expect_err("the typed confirmation is wrong");
        assert_eq!(
            error.validation_reason(),
            Some(crate::delete_refusal::DeleteRefusal::TypedConfirmationRequired.code())
        );
    }
    assert!(fixture.deletion_runs().await.is_empty());
    assert_eq!(fixture.remaining_file_ids().await.len(), 101);
    assert_eq!(files_holding(&fixture.root, b"video").len(), 101);
}

#[tokio::test]
async fn a_file_the_single_delete_would_refuse_is_excluded_and_the_rest_go() {
    let fixture = seed_episode_delete_fixture().await;
    let deletable = fixture.add_episode_file(FIRST, "episode-1").await;
    // Cataloged for this title, stored in another title's folder.
    let foreign_path = fixture.root.join("Cinderwake/episode.mkv");
    std::fs::create_dir_all(foreign_path.parent().unwrap()).unwrap();
    std::fs::write(&foreign_path, b"foreign").unwrap();
    let foreign = fixture
        .insert_media_file_row(&foreign_path.to_string_lossy(), Some("episode-2"))
        .await;
    let file_ids = vec![
        deletable.clone(),
        foreign.clone(),
        "no-such-file".to_string(),
    ];

    let preview = fixture.preview_chosen(&file_ids).await;
    assert_eq!(exclusion_of(&preview, &deletable), None);
    assert_eq!(
        exclusion_of(&preview, &foreign),
        Some(MediaFileDeletionExclusion::OutsideTitleFolder)
    );
    assert_eq!(
        exclusion_of(&preview, "no-such-file"),
        Some(MediaFileDeletionExclusion::NotFound)
    );
    assert_eq!(preview.preview.media_count, 1);

    let accepted = fixture
        .delete_chosen(
            &file_ids,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Permanent,
        )
        .await
        .expect("excluded files do not refuse the others");
    assert_eq!(accepted.accepted_file_ids, vec![deletable.clone()]);
    assert_eq!(accepted.excluded.len(), 2);

    let run = fixture.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert_eq!(
        fixture.run_summary(&run)["excluded"]
            .as_array()
            .expect("the run names the excluded files")
            .iter()
            .find(|file| file["fileId"] == foreign.as_str())
            .expect("the foreign file is named")["reason"],
        "MEDIA_FILE_DELETE_OUTSIDE_TITLE_FOLDER"
    );
    assert!(!fixture.root.join(FIRST).exists());
    assert_eq!(std::fs::read(&foreign_path).unwrap(), b"foreign");
    assert_eq!(fixture.remaining_file_ids().await, vec![foreign.clone()]);

    // With only excluded files left there is nothing to accept.
    let rest = vec![foreign, "no-such-file".to_string()];
    let preview = fixture.preview_chosen(&rest).await;
    assert_eq!(preview.preview.recycle_bin_enabled, None);
    let error = fixture
        .delete_chosen(
            &rest,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Permanent,
        )
        .await
        .expect_err("nothing is deletable");
    assert_eq!(
        error.validation_reason(),
        Some(MediaFileRequestRefusal::NoFileDeletable.code())
    );
    assert_eq!(std::fs::read(&foreign_path).unwrap(), b"foreign");
}

/// A folder that refuses the removal fails one file after the run started:
/// its row and its bytes stay together, and the others are deleted.
#[cfg(unix)]
#[tokio::test]
async fn a_failure_part_way_keeps_that_file_and_its_row_and_deletes_the_rest() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = seed_episode_delete_fixture().await;
    let first = fixture.add_episode_file(FIRST, "episode-1").await;
    let held = fixture
        .add_episode_file("Emberfall/Season 02/Emberfall - S02E01.mkv", "episode-3")
        .await;
    let last = fixture
        .add_episode_file("Emberfall/Season 03/Emberfall - S03E01.mkv", "episode-4")
        .await;
    let file_ids = vec![first.clone(), held.clone(), last.clone()];
    let preview = fixture.preview_chosen(&file_ids).await;
    let folder = fixture.root.join("Emberfall/Season 02");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();

    let accepted = fixture
        .delete_chosen(
            &file_ids,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Permanent,
        )
        .await;
    let run = match &accepted {
        Ok(accepted) => Some(fixture.wait_for_run(&accepted.job_run.id).await),
        Err(_) => None,
    };
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let run = run.unwrap_or_else(|| panic!("the choice is accepted: {accepted:?}"));

    assert_eq!(run.status, JobRunStatus::Warning, "{run:?}");
    let summary = fixture.run_summary(&run);
    let mut deleted = vec![first, last];
    deleted.sort();
    assert_eq!(summary_ids(&summary, "deletedFileIds"), deleted);
    assert_eq!(summary["failed"][0]["fileId"], held.as_str());
    assert_eq!(fixture.remaining_file_ids().await, vec![held]);
    assert_eq!(
        files_holding(&fixture.root, b"video"),
        vec![folder.join("Emberfall - S02E01.mkv")]
    );
}

#[tokio::test]
async fn a_caller_needs_to_manage_the_library_of_every_file_that_goes() {
    let fixture = seed_episode_delete_fixture().await;
    let file_id = fixture.add_episode_file(FIRST, "episode-1").await;
    let file_ids = vec![file_id.clone()];
    let viewer = create_user_with_permissions(
        &fixture.app,
        &fixture.admin,
        "viewer",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await
    .expect("create viewer");
    let stranger = create_user_with_permissions(
        &fixture.app,
        &fixture.admin,
        "stranger",
        "password123",
        vec![],
    )
    .await
    .expect("create stranger");
    let manager = create_user_with_permissions(
        &fixture.app,
        &fixture.admin,
        "manager",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
        ],
    )
    .await
    .expect("create manager");

    // May see it, may not delete it.
    let error = fixture
        .app
        .preview_delete_media_files(&viewer, &file_ids)
        .await
        .expect_err("a viewer must not preview a delete");
    assert_matches!(
        error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
        "{error:?}"
    );
    for delete_from_disk in [false, true] {
        let fingerprint = fixture.preview_chosen(&file_ids).await.preview.fingerprint;
        let error = fixture
            .app
            .start_delete_media_files_job(
                &viewer,
                &file_ids,
                delete_from_disk,
                Some(DeleteExecutionConfirmation {
                    preview_fingerprint: fingerprint,
                    typed_confirmation: None,
                }),
                MediaFileDisposal::Permanent,
                None,
            )
            .await
            .expect_err("a viewer must not delete");
        assert_matches!(
            error,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
            "{error:?}"
        );
    }

    // May not see it: told the same as for a file that does not exist.
    let preview = fixture
        .app
        .preview_delete_media_files(&stranger, &[file_id.clone(), "no-such-file".to_string()])
        .await
        .expect("nothing is revealed");
    assert!(preview.items.iter().all(|item| item.exclusion
        == Some(MediaFileDeletionExclusion::NotFound)
        && item.title_id.is_none()
        && item.preview.is_none()));
    let error = fixture
        .app
        .start_delete_media_files_job(
            &stranger,
            &file_ids,
            false,
            None,
            MediaFileDisposal::Permanent,
            None,
        )
        .await
        .expect_err("nothing of theirs to delete");
    assert_eq!(
        error.validation_reason(),
        Some(MediaFileRequestRefusal::NoFileDeletable.code())
    );
    assert!(fixture.deletion_runs().await.is_empty());
    assert_eq!(std::fs::read(fixture.root.join(FIRST)).unwrap(), b"video");

    let preview = fixture
        .app
        .preview_delete_media_files(&manager, &file_ids)
        .await
        .expect("a manager may preview");
    let accepted = fixture
        .app
        .start_delete_media_files_job(
            &manager,
            &file_ids,
            true,
            Some(DeleteExecutionConfirmation {
                preview_fingerprint: preview.preview.fingerprint,
                typed_confirmation: None,
            }),
            MediaFileDisposal::Permanent,
            None,
        )
        .await
        .expect("a manager may delete");
    let run = fixture.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!fixture.root.join(FIRST).exists());
}

#[tokio::test]
async fn a_choice_is_bounded_and_keeps_to_one_facet() {
    let fixture = seed_episode_delete_fixture().await;
    let episode = fixture.add_episode_file(FIRST, "episode-1").await;
    let movies = fixture.root.with_file_name("movies");
    std::fs::create_dir_all(&movies).unwrap();
    update_default_library_roots(
        &fixture.app,
        &fixture.admin,
        MediaFacet::Movie,
        vec![build_root_folder_entry(&movies, true)],
    )
    .await
    .expect("save movie roots");
    let (movie, movie_path) = fixture
        .add_other_title(MediaFacet::Movie, &movies, "Kestrel Point")
        .await;

    for (file_ids, refusal) in [
        (vec![" ".to_string()], MediaFileRequestRefusal::NoFileChosen),
        (
            (0..=crate::library::user_delete::MAX_BULK_DELETE_MEDIA_FILES)
                .map(|number| format!("file-{number}"))
                .collect(),
            MediaFileRequestRefusal::TooManyFilesChosen,
        ),
        (
            vec![episode, movie],
            MediaFileRequestRefusal::FilesSpanFacets,
        ),
    ] {
        let preview = fixture
            .app
            .preview_delete_media_files(&fixture.admin, &file_ids)
            .await
            .expect_err("the preview is refused");
        assert_eq!(preview.validation_reason(), Some(refusal.code()));
        let delete = fixture
            .app
            .start_delete_media_files_job(
                &fixture.admin,
                &file_ids,
                false,
                None,
                MediaFileDisposal::Permanent,
                None,
            )
            .await
            .expect_err("the delete is refused");
        assert_eq!(delete.validation_reason(), Some(refusal.code()));
    }
    assert!(fixture.root.join(FIRST).exists());
    assert!(movie_path.exists());
}

#[tokio::test]
async fn a_catalog_only_delete_leaves_every_file_on_disk() {
    let fixture = seed_episode_delete_fixture().await;
    let chosen = fixture.add_episode_file(FIRST, "episode-1").await;
    let kept = fixture.add_episode_file(SECOND, "episode-2").await;

    let accepted = fixture
        .app
        .start_delete_media_files_job(
            &fixture.admin,
            &[chosen],
            false,
            None,
            MediaFileDisposal::Permanent,
            None,
        )
        .await
        .expect("removing records needs no confirmation");
    let run = fixture.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert_eq!(fixture.remaining_file_ids().await, vec![kept]);
    assert_eq!(files_holding(&fixture.root, b"video").len(), 2);
}

#[tokio::test]
async fn recycling_moves_the_chosen_files_and_is_refused_while_the_bin_is_off() {
    let fixture = seed_episode_delete_fixture().await;
    let chosen = fixture.add_episode_file(FIRST, "episode-1").await;
    std::fs::write(fixture.root.join(FIRST), b"recycled bytes").unwrap();
    let kept = fixture.add_episode_file(SECOND, "episode-2").await;
    let file_ids = vec![chosen.clone()];

    fixture.turn_recycle_bin(false).await;
    let preview = fixture.preview_chosen(&file_ids).await;
    assert_eq!(preview.preview.recycle_bin_enabled, Some(false));
    let error = fixture
        .delete_chosen(
            &file_ids,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Recycle,
        )
        .await
        .expect_err("nothing can be recycled");
    assert_eq!(
        error.validation_reason(),
        Some(MediaFileRequestRefusal::NoFileDeletable.code())
    );
    assert_eq!(
        std::fs::read(fixture.root.join(FIRST)).unwrap(),
        b"recycled bytes"
    );

    // Turned on since: what was confirmed no longer holds.
    fixture.turn_recycle_bin(true).await;
    let error = fixture
        .delete_chosen(
            &file_ids,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Recycle,
        )
        .await
        .expect_err("the bin changed since the preview");
    assert_eq!(
        error.validation_reason(),
        Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code())
    );

    let preview = fixture.preview_chosen(&file_ids).await;
    assert_eq!(preview.preview.recycle_bin_enabled, Some(true));
    let accepted = fixture
        .delete_chosen(
            &file_ids,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Recycle,
        )
        .await
        .expect("recycling is accepted");
    assert!(exclusions(&accepted.excluded).is_empty());
    let run = fixture.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert!(!fixture.root.join(FIRST).exists());
    assert_eq!(
        files_holding(fixture._tempdir.path(), b"recycled bytes").len(),
        1,
        "the file is in the bin, not gone"
    );
    assert_eq!(fixture.remaining_file_ids().await, vec![kept]);
    assert_eq!(std::fs::read(fixture.root.join(SECOND)).unwrap(), b"video");
}

#[tokio::test]
async fn only_an_episode_left_without_a_file_stops_being_monitored() {
    let setup = scoped_lifecycle_fixture().await;
    let f = &setup.fixture;
    let emptied = setup.episodes[2].id.clone();
    let covered = setup.episodes[3].id.clone();
    let second_cut = f
        .add_episode_file("Emberfall/Season 01/Emberfall - second cut.mkv", &covered)
        .await;
    let chosen = {
        let store = f.media_files.store.lock().await;
        store
            .iter()
            .filter(|file| {
                file.id != second_cut
                    && file
                        .episode_id
                        .as_ref()
                        .is_some_and(|id| *id == emptied || *id == covered)
            })
            .map(|file| file.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(chosen.len(), 2);

    let preview = f.preview_chosen(&chosen).await;
    let accepted = f
        .delete_chosen(
            &chosen,
            &preview.preview.fingerprint,
            None,
            MediaFileDisposal::Permanent,
        )
        .await
        .expect("start the delete");
    let run = f.wait_for_run(&accepted.job_run.id).await;
    assert_eq!(run.status, JobRunStatus::Completed, "{run:?}");
    assert_eq!(
        summary_ids(&f.run_summary(&run), "unmonitoredEpisodeIds"),
        vec![emptied.clone()]
    );
    assert!(!episode_is_monitored(&f.app, &emptied).await);
    assert!(
        episode_is_monitored(&f.app, &covered).await,
        "the episode still has its second cut"
    );
}
