#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BurnedDataCleanupOutcome {
    /// The whole job directory was removed.
    DeletedDirectory(PathBuf),
    /// Only the rejected source file(s) were removed (shared/category root kept).
    DeletedFiles(Vec<PathBuf>),
    /// Nothing was deleted; the static reason says which guard refused.
    Skipped(&'static str),
    /// An I/O error while deleting (message).
    Failed(String),
    /// The share the download is on gave no usable answer, so the cleanup
    /// stopped there: the download is not known to be removed, nor to be gone.
    NotReached {
        cause: crate::disk::PathFaultCause,
        /// The rejected files removed before the share stopped answering.
        deleted_files: Vec<PathBuf>,
    },
}

/// Why one burned entry was not removed.
enum BurnedEntryKept {
    Failed(String),
    NotReached(crate::disk::PathFaultCause),
}

/// How much of a burned download's folder a cleanup may take.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BurnedScope {
    /// The folder, when the rejected files lie below it in folders of theirs.
    JobDirectory,
    /// The rejected files alone: the folder may hold other downloads.
    RejectedFiles,
}

/// [`delete_burned_data_in_scope`] for a folder that is the download's alone.
#[cfg(test)]
pub(crate) async fn delete_burned_download_data_with_roots(
    job_dir: &Path,
    rejected_sources: &[PathBuf],
    protected_roots: &[PathBuf],
    container_roots: &[PathBuf],
) -> BurnedDataCleanupOutcome {
    delete_burned_data_in_scope(
        job_dir,
        rejected_sources,
        protected_roots,
        container_roots,
        BurnedScope::JobDirectory,
    )
    .await
}

/// Applies the filesystem policy for burned Usenet download data using explicit protected roots.
///
/// What is at each path is read fresh, a link not followed, since it decides
/// what is deleted. Probes: one read of the job directory, then for each
/// rejected file one read and one removal, or for the whole directory the disk
/// service's tree removal. One more read only where something on a share was
/// found gone on its removal.
async fn delete_burned_data_in_scope(
    job_dir: &Path,
    rejected_sources: &[PathBuf],
    protected_roots: &[PathBuf],
    container_roots: &[PathBuf],
    scope: BurnedScope,
) -> BurnedDataCleanupOutcome {
    if job_dir.is_empty() {
        return skipped_burned_data_cleanup(job_dir, "job_dir_empty");
    }
    if !job_dir.is_absolute() {
        return skipped_burned_data_cleanup(job_dir, "job_dir_not_absolute");
    }
    if job_dir.parent().is_none() {
        return skipped_burned_data_cleanup(job_dir, "job_dir_is_filesystem_root");
    }

    let kind = match Disk::process().read_name(job_dir).await {
        Ok(read) => read.kind,
        Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => {
            return skipped_burned_data_cleanup(job_dir, "job_dir_missing");
        }
        Err(fault) if share_left_unanswered(job_dir, fault.cause()) => {
            return unreached_burned_data_cleanup(job_dir, fault.cause(), Vec::new());
        }
        Err(fault) => return failed_burned_data_cleanup(job_dir, fault.words()),
    };

    if kind == EntryKind::Symlink {
        return skipped_burned_data_cleanup(job_dir, "job_dir_is_symlink");
    }

    if kind == EntryKind::File {
        if !rejected_sources.iter().any(|source| source == job_dir) {
            return skipped_burned_data_cleanup(job_dir, "job_file_not_rejected_source");
        }
        if job_dir_overlaps_protected_root(job_dir, protected_roots)
            || container_root_is_within_job_dir(job_dir, container_roots)
        {
            return skipped_burned_data_cleanup(job_dir, "job_dir_overlaps_protected_root");
        }

        return match remove_burned_entry(job_dir, Remove::File).await {
            Ok(()) => deleted_burned_data_files(job_dir, vec![job_dir.to_path_buf()]),
            Err(kept) => kept_burned_data(job_dir, kept, Vec::new()),
        };
    }

    if kind != EntryKind::Directory {
        return skipped_burned_data_cleanup(job_dir, "job_dir_not_directory");
    }

    let rejected_sources_in_job_dir = rejected_sources
        .iter()
        .filter(|source| path_is_under_root(source, job_dir))
        .collect::<Vec<_>>();
    if rejected_sources_in_job_dir.is_empty() {
        return skipped_burned_data_cleanup(job_dir, "rejected_source_outside_job_dir");
    }

    if job_dir_overlaps_protected_root(job_dir, protected_roots)
        || container_root_is_within_job_dir(job_dir, container_roots)
    {
        return skipped_burned_data_cleanup(job_dir, "job_dir_overlaps_protected_root");
    }

    if scope == BurnedScope::RejectedFiles
        || rejected_sources_in_job_dir
            .iter()
            .any(|source| source.parent() == Some(job_dir))
    {
        let mut deleted_files = Vec::new();
        let deleted = delete_existing_rejected_files(
            job_dir,
            &rejected_sources_in_job_dir,
            &mut deleted_files,
        );
        return match deleted.await {
            Ok(()) if deleted_files.is_empty() => {
                skipped_burned_data_cleanup(job_dir, "rejected_source_missing")
            }
            Ok(()) => deleted_burned_data_files(job_dir, deleted_files),
            Err(kept) => kept_burned_data(job_dir, kept, deleted_files),
        };
    }

    match remove_burned_entry(job_dir, Remove::TreeEvenReadOnly).await {
        Ok(()) => deleted_burned_data_directory(job_dir),
        Err(kept) => kept_burned_data(job_dir, kept, Vec::new()),
    }
}

/// Removes one entry of a burned download, just read as there. A folder tree
/// that went away meanwhile counts as removed, as it always did; a file does
/// not. Where shares appear, "already gone" is read once more, because a share
/// that is not connected, and a tree whose entries changed while it was being
/// removed, answer so too.
async fn remove_burned_entry(path: &Path, what: Remove) -> Result<(), BurnedEntryKept> {
    let disk = Disk::process();
    let error = match disk.remove(path, what).await {
        Ok(Removal::Removed) => return Ok(()),
        Ok(Removal::AlreadyAbsent) => std::io::Error::from(std::io::ErrorKind::NotFound),
        Err(error) => {
            let error = std::io::Error::from(error);
            return Err(match share_failure_cause(&error) {
                Some(cause) => BurnedEntryKept::NotReached(cause),
                None => {
                    BurnedEntryKept::Failed(format!("failed to remove {}: {error}", path.display()))
                }
            });
        }
    };
    let is_tree = matches!(what, Remove::Tree | Remove::TreeEvenReadOnly);
    if is_where_shares_appear(path) {
        match disk.read_name(path).await {
            Ok(_) => {
                return Err(BurnedEntryKept::Failed(format!(
                    "{} is still there after its removal",
                    path.display()
                )));
            }
            Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => {}
            Err(fault) => return Err(BurnedEntryKept::NotReached(fault.cause())),
        }
    }
    if is_tree {
        return Ok(());
    }
    Err(BurnedEntryKept::Failed(format!(
        "failed to remove {}: {error}",
        path.display()
    )))
}

/// Collects configured roots that must not be deleted, then applies burned-data cleanup.
pub(crate) async fn delete_burned_download_data(
    app: &AppUseCase,
    completed_local: &scryer_domain::CompletedDownload,
    rejected_sources: &[PathBuf],
) -> BurnedDataCleanupOutcome {
    let job_dir = stored_path_to_path_buf(&completed_local.dest_dir);
    let source = ImportSource::of(completed_local);
    if source.refusal().is_some()
        || completed_local.content == scryer_domain::DownloadContent::OwnUnconfirmed
    {
        return skipped_burned_data_cleanup(&job_dir, "job_dir_shared");
    }
    // Of a folder other downloads may share, only this one's own rejected
    // files go.
    let own_rejected_sources;
    let (rejected_sources, scope) = if source.lists_files() {
        own_rejected_sources = rejected_sources
            .iter()
            .filter(|path| path.as_path() != job_dir && source.owns(path))
            .cloned()
            .collect::<Vec<_>>();
        (own_rejected_sources.as_slice(), BurnedScope::RejectedFiles)
    } else {
        (rejected_sources, BurnedScope::JobDirectory)
    };
    let library_roots = match app.all_library_root_paths().await {
        Ok(roots) => roots
            .iter()
            .map(|root| stored_path_to_path_buf(root))
            .collect::<Vec<_>>(),
        Err(error) => return failed_burned_data_cleanup(&job_dir, error),
    };
    let recycle_bin_configs = app
        .recycle_bin_configs_for_media_roots(
            library_roots
                .iter()
                .map(|root| root.to_string_lossy().into_owned()),
        )
        .await;

    let download_client_configs = match app
        .services
        .integrations
        .download_client_configs
        .list(None)
        .await
    {
        Ok(configs) => configs,
        Err(error) => return failed_burned_data_cleanup(&job_dir, error),
    };

    let mut protected_roots = library_roots;
    protected_roots.extend(
        recycle_bin_configs
            .into_iter()
            .map(|(_, config)| config.base_path),
    );
    let mut container_roots = Vec::new();
    for config in download_client_configs {
        let mappings = match crate::parse_download_client_remote_path_mappings(&config.config_json)
        {
            Ok(mappings) => mappings,
            Err(error) => return failed_burned_data_cleanup(&job_dir, error),
        };
        container_roots.extend(
            mappings
                .into_iter()
                .map(|mapping| PathBuf::from(mapping.local_root())),
        );
    }

    delete_burned_data_in_scope(
        &job_dir,
        rejected_sources,
        &protected_roots,
        &container_roots,
        scope,
    )
    .await
}

fn path_is_under_root(path: &Path, root: &Path) -> bool {
    crate::library::recycle_bin::path_is_under_configured_root(path, root)
}

fn job_dir_overlaps_protected_root(job_dir: &Path, protected_roots: &[PathBuf]) -> bool {
    protected_roots
        .iter()
        .filter(|root| !root.is_empty())
        .any(|root| {
            path_is_under_root(job_dir, root)
                || path_is_under_root(root, job_dir)
                || share_spelling_is_under_root(job_dir, root)
                || share_spelling_is_under_root(root, job_dir)
        })
}

fn container_root_is_within_job_dir(job_dir: &Path, container_roots: &[PathBuf]) -> bool {
    container_roots
        .iter()
        .filter(|root| !root.is_empty())
        .any(|root| {
            path_is_under_root(root, job_dir) || share_spelling_is_under_root(root, job_dir)
        })
}

/// [`path_is_under_root`] without regard to case, where shares appear: a share
/// keeps names so, and one folder can be written two ways. Only ever used to
/// refuse a removal.
fn share_spelling_is_under_root(path: &Path, root: &Path) -> bool {
    let folded = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    is_where_shares_appear(path) && path_is_under_root(&folded(path), &folded(root))
}

/// Removes the rejected files that are still there, adding each to
/// `deleted_files` once it is gone, and stops at the first it cannot remove.
async fn delete_existing_rejected_files(
    job_dir: &Path,
    rejected_sources: &[&PathBuf],
    deleted_files: &mut Vec<PathBuf>,
) -> Result<(), BurnedEntryKept> {
    for source in rejected_sources {
        let read = match Disk::process().read_name(source.as_path()).await {
            Ok(read) => read,
            Err(fault) if fault.cause() == crate::disk::PathFaultCause::Missing => continue,
            Err(fault) if share_left_unanswered(source, fault.cause()) => {
                return Err(BurnedEntryKept::NotReached(fault.cause()));
            }
            Err(fault) => {
                return Err(BurnedEntryKept::Failed(format!(
                    "failed to inspect rejected source {} in {}: {}",
                    source.display(),
                    job_dir.display(),
                    fault.words()
                )));
            }
        };
        if !matches!(read.kind, EntryKind::File | EntryKind::Symlink) {
            return Err(BurnedEntryKept::Failed(format!(
                "refusing to delete non-file rejected source {} in {}",
                source.display(),
                job_dir.display()
            )));
        }
        remove_burned_entry(source, Remove::File).await?;
        deleted_files.push((*source).clone());
    }
    Ok(())
}

fn deleted_burned_data_directory(job_dir: &Path) -> BurnedDataCleanupOutcome {
    tracing::info!(
        path = %job_dir.display(),
        outcome = "deleted_directory",
        "import: deleted burned download data"
    );
    BurnedDataCleanupOutcome::DeletedDirectory(job_dir.to_path_buf())
}

fn deleted_burned_data_files(
    job_dir: &Path,
    deleted_files: Vec<PathBuf>,
) -> BurnedDataCleanupOutcome {
    tracing::info!(
        path = %job_dir.display(),
        outcome = "deleted_files",
        deleted_files = ?deleted_files,
        "import: deleted burned download data"
    );
    BurnedDataCleanupOutcome::DeletedFiles(deleted_files)
}

fn skipped_burned_data_cleanup(job_dir: &Path, reason: &'static str) -> BurnedDataCleanupOutcome {
    tracing::warn!(
        path = %job_dir.display(),
        reason,
        "import: skipped burned download data cleanup"
    );
    BurnedDataCleanupOutcome::Skipped(reason)
}

fn failed_burned_data_cleanup(
    job_dir: &Path,
    error: impl std::fmt::Display,
) -> BurnedDataCleanupOutcome {
    let message = error.to_string();
    tracing::warn!(
        path = %job_dir.display(),
        error = %message,
        "import: burned download data cleanup failed"
    );
    BurnedDataCleanupOutcome::Failed(message)
}

fn unreached_burned_data_cleanup(
    job_dir: &Path,
    cause: crate::disk::PathFaultCause,
    deleted_files: Vec<PathBuf>,
) -> BurnedDataCleanupOutcome {
    tracing::warn!(
        path = %job_dir.display(),
        outcome = "not_reached",
        cause = %cause,
        deleted_files = ?deleted_files,
        "import: the share of the burned download did not answer; its data is not known to be removed"
    );
    BurnedDataCleanupOutcome::NotReached {
        cause,
        deleted_files,
    }
}

fn kept_burned_data(
    job_dir: &Path,
    kept: BurnedEntryKept,
    deleted_files: Vec<PathBuf>,
) -> BurnedDataCleanupOutcome {
    match kept {
        BurnedEntryKept::Failed(message) => failed_burned_data_cleanup(job_dir, message),
        BurnedEntryKept::NotReached(cause) => {
            unreached_burned_data_cleanup(job_dir, cause, deleted_files)
        }
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod burned_source_tests {
    use super::*;

    #[tokio::test]
    async fn deletes_dedicated_job_directory_and_sidecars() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let job_dir = temp_dir.path().join("completed/job");
        std::fs::create_dir_all(&job_dir).expect("create job directory");
        let video = job_dir.join("release/episode.mkv");
        std::fs::create_dir_all(video.parent().expect("video parent"))
            .expect("create video parent");
        std::fs::write(&video, "video").expect("write video");
        std::fs::write(job_dir.join("release/episode.nfo"), "sidecar").expect("write sidecar");

        let outcome = delete_burned_download_data_with_roots(&job_dir, &[video], &[], &[]).await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::DeletedDirectory(job_dir.clone())
        );
        assert!(!job_dir.exists());
    }

    #[tokio::test]
    async fn deletes_only_rejected_files_from_shared_root() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let shared_root = temp_dir.path().join("complete");
        std::fs::create_dir_all(&shared_root).expect("create shared root");
        let video = shared_root.join("episode.mkv");
        let sibling = shared_root.join("keep.txt");
        std::fs::write(&video, "video").expect("write video");
        std::fs::write(&sibling, "keep").expect("write sibling");

        let outcome = delete_burned_download_data_with_roots(
            &shared_root,
            std::slice::from_ref(&video),
            &[],
            &[],
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::DeletedFiles(vec![video.clone()])
        );
        assert!(!video.exists());
        assert!(shared_root.exists());
        assert!(sibling.exists());
    }

    #[tokio::test]
    async fn skips_when_job_directory_is_a_protected_root() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let job_dir = temp_dir.path().join("job");
        let video = job_dir.join("nested/episode.mkv");
        std::fs::create_dir_all(video.parent().expect("video parent"))
            .expect("create job directory");
        std::fs::write(&video, "video").expect("write video");

        let outcome = delete_burned_download_data_with_roots(
            &job_dir,
            &[video],
            std::slice::from_ref(&job_dir),
            &[],
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::Skipped("job_dir_overlaps_protected_root")
        );
        assert!(job_dir.exists());
    }

    #[tokio::test]
    async fn skips_job_directory_inside_library_root() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let library_root = temp_dir.path().join("library");
        let job_dir = library_root.join("shows/example");
        let video = job_dir.join("nested/episode.mkv");
        std::fs::create_dir_all(video.parent().expect("video parent"))
            .expect("create job directory");
        std::fs::write(&video, "video").expect("write video");

        let outcome = delete_burned_download_data_with_roots(
            &job_dir,
            std::slice::from_ref(&video),
            std::slice::from_ref(&library_root),
            &[],
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::Skipped("job_dir_overlaps_protected_root")
        );
        assert!(job_dir.exists());
        assert!(video.exists());
    }

    #[tokio::test]
    async fn skips_single_file_job_inside_protected_root() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let protected_root = temp_dir.path().join("library");
        let video = protected_root.join("show/episode.mkv");
        std::fs::create_dir_all(video.parent().expect("video parent"))
            .expect("create video parent");
        std::fs::write(&video, "video").expect("write video");

        let outcome = delete_burned_download_data_with_roots(
            &video,
            std::slice::from_ref(&video),
            std::slice::from_ref(&protected_root),
            &[],
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::Skipped("job_dir_overlaps_protected_root")
        );
        assert!(video.exists());
    }

    #[tokio::test]
    async fn skips_when_a_protected_root_is_within_the_job_directory() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let job_dir = temp_dir.path().join("job");
        let protected_root = job_dir.join("protected");
        let video = job_dir.join("nested/episode.mkv");
        std::fs::create_dir_all(&protected_root).expect("create protected root");
        std::fs::create_dir_all(video.parent().expect("video parent"))
            .expect("create video parent");
        std::fs::write(&video, "video").expect("write video");

        let outcome = delete_burned_download_data_with_roots(
            &job_dir,
            &[video],
            std::slice::from_ref(&protected_root),
            &[],
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::Skipped("job_dir_overlaps_protected_root")
        );
        assert!(job_dir.exists());
    }

    #[tokio::test]
    async fn deletes_job_directory_below_mapping_local_root() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let mapping_local_root = temp_dir.path().join("downloads");
        let job_dir = mapping_local_root.join("complete/series/show");
        let video = job_dir.join("nested/episode.mkv");
        std::fs::create_dir_all(video.parent().expect("video parent"))
            .expect("create job directory");
        std::fs::write(&video, "video").expect("write video");

        let outcome = delete_burned_download_data_with_roots(
            &job_dir,
            &[video],
            &[],
            std::slice::from_ref(&mapping_local_root),
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::DeletedDirectory(job_dir.clone())
        );
        assert!(!job_dir.exists());
        assert!(mapping_local_root.exists());
    }

    #[cfg(not(windows))]
    #[tokio::test]
    async fn skips_symlink_job_directory_without_touching_target() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let target = temp_dir.path().join("target");
        let job_dir = temp_dir.path().join("job-link");
        let video = target.join("episode.mkv");
        std::fs::create_dir_all(&target).expect("create target");
        std::fs::write(&video, "video").expect("write video");
        std::os::unix::fs::symlink(&target, &job_dir).expect("create symlink");

        let outcome = delete_burned_download_data_with_roots(
            &job_dir,
            std::slice::from_ref(&video),
            &[],
            &[],
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::Skipped("job_dir_is_symlink")
        );
        assert!(target.exists());
        assert!(video.exists());
    }

    #[tokio::test]
    async fn skips_when_rejected_source_is_outside_job_directory() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let job_dir = temp_dir.path().join("job");
        let outside_video = temp_dir.path().join("outside/episode.mkv");
        std::fs::create_dir_all(&job_dir).expect("create job directory");
        std::fs::create_dir_all(outside_video.parent().expect("outside parent"))
            .expect("create outside parent");
        std::fs::write(&outside_video, "video").expect("write outside video");

        let outcome = delete_burned_download_data_with_roots(
            &job_dir,
            std::slice::from_ref(&outside_video),
            &[],
            &[],
        )
        .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::Skipped("rejected_source_outside_job_dir")
        );
        assert!(job_dir.exists());
        assert!(outside_video.exists());
    }

    #[tokio::test]
    async fn skips_missing_job_directory() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let job_dir = temp_dir.path().join("missing");
        let video = job_dir.join("episode.mkv");

        let outcome = delete_burned_download_data_with_roots(&job_dir, &[video], &[], &[]).await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::Skipped("job_dir_missing")
        );
    }

    #[tokio::test]
    async fn deletes_rejected_single_file_job() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let video = temp_dir.path().join("episode.mkv");
        std::fs::write(&video, "video").expect("write video");

        let outcome =
            delete_burned_download_data_with_roots(&video, std::slice::from_ref(&video), &[], &[])
                .await;

        assert_eq!(
            outcome,
            BurnedDataCleanupOutcome::DeletedFiles(vec![video.clone()])
        );
        assert!(!video.exists());
    }

    mod on_a_share {
        use super::*;
        use crate::disk::PathFaultCause;
        use crate::disk::test_support::{
            CallRefusal, ConnectRefusal, LostAnswer, ShareCall, TestShare,
        };

        const JOB: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP";
        const VIDEO: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP/release/fixture.mkv";
        const NOTES: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP/release/fixture.nfo";
        const NEIGHBOUR: &str = "downloads/complete/Other.Fixture.2001-GRP/other.mkv";

        fn share_with_job() -> TestShare {
            let share = TestShare::mount();
            share.put_file(VIDEO, b"synthetic video");
            share.put_file(NOTES, b"synthetic notes");
            share.put_file(NEIGHBOUR, b"someone else's");
            share.reset_calls();
            share
        }

        async fn clean(
            share: &TestShare,
            job: &str,
            rejected: &[&str],
        ) -> BurnedDataCleanupOutcome {
            let rejected: Vec<_> = rejected.iter().map(|below| share.path(below)).collect();
            delete_burned_download_data_with_roots(&share.path(job), &rejected, &[], &[]).await
        }

        fn not_reached(cause: PathFaultCause) -> BurnedDataCleanupOutcome {
            BurnedDataCleanupOutcome::NotReached {
                cause,
                deleted_files: Vec::new(),
            }
        }

        fn assert_neighbour(share: &TestShare) {
            assert_eq!(
                share.file_bytes(NEIGHBOUR).as_deref(),
                Some(b"someone else's".as_slice())
            );
        }

        #[tokio::test]
        async fn a_job_directory_goes_and_its_neighbour_stays() {
            let share = share_with_job();
            assert_eq!(
                clean(&share, JOB, &[VIDEO]).await,
                BurnedDataCleanupOutcome::DeletedDirectory(share.path(JOB))
            );
            assert_eq!(
                share.names("downloads/complete"),
                Some(vec!["Other.Fixture.2001-GRP".to_owned()])
            );
            assert_neighbour(&share);
            assert_eq!(share.calls(ShareCall::Stat), 2);
            assert_eq!(share.calls(ShareCall::RemoveFile), 2);
            assert_eq!(share.calls(ShareCall::RemoveFolder), 2);
            // Each of the two folders is listed, and once more when emptied.
            assert_eq!(share.calls(ShareCall::List), 4);
            assert_eq!(share.calls(ShareCall::ListMore), 6);
            assert_eq!(share.total_calls(), 16);
        }

        #[tokio::test]
        async fn only_the_rejected_file_leaves_a_shared_folder() {
            let share = share_with_job();
            let rejected = "downloads/complete/fixture.mkv";
            share.put_file(rejected, b"synthetic video");
            assert_eq!(
                clean(&share, "downloads/complete", &[rejected]).await,
                BurnedDataCleanupOutcome::DeletedFiles(vec![share.path(rejected)])
            );
            assert_eq!(share.file_bytes(rejected), None);
            assert!(share.file_bytes(VIDEO).is_some());
            assert_neighbour(&share);
            assert_eq!(share.calls(ShareCall::Stat), 2);
            assert_eq!(share.calls(ShareCall::RemoveFile), 1);
            assert_eq!(share.total_calls(), 3);
        }

        #[tokio::test]
        async fn a_single_file_job_goes_alone() {
            let share = share_with_job();
            let job = "downloads/complete/fixture.mkv";
            share.put_file(job, b"synthetic video");
            assert_eq!(
                clean(&share, job, &[job]).await,
                BurnedDataCleanupOutcome::DeletedFiles(vec![share.path(job)])
            );
            assert!(share.file_bytes(VIDEO).is_some());
            assert_neighbour(&share);
        }

        #[tokio::test]
        async fn a_protected_or_container_root_in_another_spelling_is_refused() {
            let share = share_with_job();
            let rejected = [share.path(VIDEO)];
            let library = [share.path("downloads/COMPLETE/fixture.movie.2000.1080p-grp/Release")];
            for (protected, containers) in [(&library[..], &[][..]), (&[][..], &library[..])] {
                assert_eq!(
                    delete_burned_download_data_with_roots(
                        &share.path(JOB),
                        &rejected,
                        protected,
                        containers,
                    )
                    .await,
                    BurnedDataCleanupOutcome::Skipped("job_dir_overlaps_protected_root")
                );
            }
            assert!(share.file_bytes(VIDEO).is_some());
        }

        #[tokio::test]
        async fn gone_is_not_the_same_as_unreachable() {
            let share = share_with_job();
            assert_eq!(
                clean(&share, "downloads/complete/Absent.Fixture", &[]).await,
                BurnedDataCleanupOutcome::Skipped("job_dir_missing")
            );

            share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
            assert_eq!(
                clean(&share, JOB, &[VIDEO]).await,
                not_reached(PathFaultCause::HostUnreachable)
            );
            share.refuse_connections(None);
            assert!(share.file_bytes(VIDEO).is_some());
            assert!(share.file_bytes(NOTES).is_some());
            assert_neighbour(&share);

            let (job, video) = (share.path(JOB), share.path(VIDEO));
            drop(share);
            assert_eq!(
                delete_burned_download_data_with_roots(&job, &[video], &[], &[]).await,
                not_reached(PathFaultCause::ShareNotConnected)
            );
        }

        #[tokio::test]
        async fn a_refused_removal_is_a_failure_and_no_answer_is_not_reached() {
            let share = share_with_job();
            share.refuse(ShareCall::RemoveFile, Some(CallRefusal::AccessDenied));
            assert!(matches!(
                clean(&share, JOB, &[VIDEO]).await,
                BurnedDataCleanupOutcome::Failed(_)
            ));
            share.refuse(ShareCall::RemoveFile, Some(CallRefusal::TimedOut));
            assert_eq!(
                clean(&share, JOB, &[VIDEO]).await,
                not_reached(PathFaultCause::TimedOut)
            );
            assert_eq!(share.calls(ShareCall::RemoveFolder), 0);
            assert!(share.file_bytes(VIDEO).is_some());
            assert!(share.file_bytes(NOTES).is_some());
            assert_neighbour(&share);
        }

        /// The connection is lost at every call in turn: a read is asked again
        /// and the removal goes on; a change, or a listing already under way,
        /// is the last thing asked.
        #[tokio::test]
        async fn a_connection_lost_at_any_call_never_reads_as_deleted() {
            for when in [LostAnswer::BeforeItRan, LostAnswer::AfterItRan] {
                let (mut finished, mut stopped) = (0, 0);
                for nth in 1..=16 {
                    let share = share_with_job();
                    share.lose_connection_at(nth, when);
                    match clean(&share, JOB, &[VIDEO]).await {
                        BurnedDataCleanupOutcome::DeletedDirectory(path) => {
                            finished += 1;
                            assert_eq!(path, share.path(JOB));
                            assert_eq!(share.names(JOB), None, "{when:?} {nth}");
                        }
                        outcome => {
                            stopped += 1;
                            assert_eq!(outcome, not_reached(PathFaultCause::ConnectionLost));
                            assert_eq!(share.total_calls(), u64::from(nth), "{when:?} {nth}");
                        }
                    }
                    assert_neighbour(&share);
                }
                // Six reads; four changes and six listings under way.
                assert_eq!((finished, stopped), (6, 10), "{when:?}");
            }
        }

        #[tokio::test]
        async fn files_removed_before_the_share_was_lost_are_named() {
            let share = share_with_job();
            let (first, second) = ("downloads/complete/a.mkv", "downloads/complete/b.mkv");
            share.put_file(first, b"synthetic a");
            share.put_file(second, b"synthetic b");
            // Folder, file, its removal, file, its removal.
            share.lose_connection_at(5, LostAnswer::BeforeItRan);
            assert_eq!(
                clean(&share, "downloads/complete", &[first, second]).await,
                BurnedDataCleanupOutcome::NotReached {
                    cause: PathFaultCause::ConnectionLost,
                    deleted_files: vec![share.path(first)],
                }
            );
            assert_eq!(share.file_bytes(first), None);
            assert!(share.file_bytes(second).is_some());
            assert_neighbour(&share);
        }
    }
}
