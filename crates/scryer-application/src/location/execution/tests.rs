//! Executor-path tests over real temp-directory fixtures.
//!
//! These drive the committed runner ([`LocationOperationRunner`]) through the
//! seams in the parent module against real files, so the assertions are about
//! what ends up on disk and in the catalog rather than about mock call counts.

use super::*;
use crate::disk::Depth;
use crate::location::verify::{VerifiedCopier, VerifiedCopyRequest};
use std::assert_matches;

use std::sync::Mutex;

use crate::location::executor::{LocationOperationRunner, OperationRunOutcome};
use crate::location::media_server_refresh::{
    LocationMediaServerRefresh, MediaServerRefreshRequest, notify_media_servers_for_operation,
};
use crate::location::model::{
    LocationExecutionMode, LocationOperationState, LocationOperationType, TitleCheckpointState,
    VerificationDepth,
};
use crate::location::root_move::{RootMoveFileExecution, RootMoveTitleExecution};
use crate::location::test_support::{InMemoryLocationOperationStore, queued_operation};
use crate::location::verify::{CacheBypass, ReadBackHandle};

// ── Fixtures ────────────────────────────────────────────────────────────────

/// A fake catalog that records the writes a reconcile made, in order, so
/// "ownership flipped only after verification" is checkable as a sequence.
#[derive(Default)]
struct FakeCatalog {
    state: Mutex<FakeCatalogState>,
}

#[derive(Default)]
struct FakeCatalogState {
    placements: BTreeMap<String, TitlePlacementSnapshot>,
    writes: Vec<String>,
    /// Folders the folder-write checks refuse, as another title's would be.
    refused_folders: BTreeSet<String>,
}

impl FakeCatalog {
    fn with_title(title_id: &str, placement: TitlePlacementSnapshot) -> Self {
        let catalog = Self::default();
        catalog
            .state
            .lock()
            .expect("lock")
            .placements
            .insert(title_id.to_string(), placement);
        catalog
    }

    fn writes(&self) -> Vec<String> {
        self.state.lock().expect("lock").writes.clone()
    }

    fn placement(&self, title_id: &str) -> Option<TitlePlacementSnapshot> {
        self.state
            .lock()
            .expect("lock")
            .placements
            .get(title_id)
            .cloned()
    }

    fn forget(&self, title_id: &str) {
        self.state.lock().expect("lock").placements.remove(title_id);
    }
}

#[async_trait]
impl RootMoveCatalog for FakeCatalog {
    async fn title_placement(&self, title_id: &str) -> AppResult<Option<TitlePlacementSnapshot>> {
        Ok(self.placement(title_id))
    }

    async fn set_media_file_path(&self, media_file_id: &str, stored_path: &str) -> AppResult<()> {
        self.state
            .lock()
            .expect("lock")
            .writes
            .push(format!("media:{media_file_id}={stored_path}"));
        Ok(())
    }

    async fn delete_media_file(&self, media_file_id: &str) -> AppResult<()> {
        self.state
            .lock()
            .expect("lock")
            .writes
            .push(format!("delete-media:{media_file_id}"));
        Ok(())
    }

    async fn set_title_folder_path(&self, title_id: &str, stored_path: &str) -> AppResult<()> {
        let mut state = self.state.lock().expect("lock");
        state
            .writes
            .push(format!("folder:{title_id}={stored_path}"));
        if let Some(placement) = state.placements.get_mut(title_id) {
            placement.folder_path = Some(stored_path.to_string());
        }
        Ok(())
    }

    async fn check_title_folder_path(&self, _title_id: &str, stored_path: &str) -> AppResult<()> {
        if self
            .state
            .lock()
            .expect("lock")
            .refused_folders
            .contains(stored_path)
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderAlreadyOwnedTitle,
                format!("{stored_path} is already owned by another title"),
            ));
        }
        Ok(())
    }

    async fn set_title_root(&self, title_id: &str, root_folder_id: &str) -> AppResult<()> {
        let mut state = self.state.lock().expect("lock");
        state
            .writes
            .push(format!("root:{title_id}={root_folder_id}"));
        if let Some(placement) = state.placements.get_mut(title_id) {
            placement.root_folder_id = root_folder_id.to_string();
        }
        Ok(())
    }

    async fn set_title_library_and_root(
        &self,
        title_id: &str,
        library_id: &str,
        root_folder_id: &str,
        converted_facet: Option<&scryer_domain::MediaFacet>,
        drop_tag_prefixes: &[String],
    ) -> AppResult<()> {
        let mut state = self.state.lock().expect("lock");
        // One write string, facet included, so a test can assert that the facet
        // conversion landed in the same call as the library and root (FR-057).
        let facet = converted_facet.map_or_default(|facet| format!("+facet:{}", facet.as_str()));
        let dropped = if drop_tag_prefixes.is_empty() {
            String::new()
        } else {
            format!("+drop:{}", drop_tag_prefixes.join(","))
        };
        state.writes.push(format!(
            "library:{title_id}={library_id}/{root_folder_id}{facet}{dropped}"
        ));
        if let Some(placement) = state.placements.get_mut(title_id) {
            placement.library_id = library_id.to_string();
            placement.root_folder_id = root_folder_id.to_string();
        }
        Ok(())
    }

    async fn set_media_file_content_hashes(
        &self,
        media_file_id: &str,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<()> {
        self.state
            .lock()
            .expect("lock")
            .writes
            .push(format!("hashes:{media_file_id}={}", hashes.full_blake3));
        Ok(())
    }
}

/// Records every path whose permissions were applied, so FR-031's
/// "apply configured permissions at the destination" is observable.
#[derive(Default)]
struct RecordingPermissions {
    files: Mutex<Vec<String>>,
    directories: Mutex<Vec<String>>,
}

#[async_trait]
impl PlacedContentPermissions for RecordingPermissions {
    async fn apply_to_file(&self, path: &Path) -> AppResult<()> {
        self.files
            .lock()
            .expect("lock")
            .push(path_to_stored_string(path));
        Ok(())
    }

    async fn apply_to_directory(&self, path: &Path) -> AppResult<()> {
        self.directories
            .lock()
            .expect("lock")
            .push(path_to_stored_string(path));
        Ok(())
    }
}

fn write_file(path: &Path, contents: &[u8]) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create parent");
    }
    std::fs::write(path, contents).expect("write fixture");
}

/// One title, one media file, moving from `<root>/a/Movie` to
/// `<root>/b/Movie`.
fn single_title_plan(
    source_root: &Path,
    destination_root: &Path,
    file_name: &str,
    size_bytes: u64,
) -> RootMoveExecutionPlan {
    let source_folder = source_root.join("Movie");
    let destination_folder = destination_root.join("Movie");
    RootMoveExecutionPlan {
        titles: vec![RootMoveTitleExecution {
            title_id: "title-1".to_string(),
            title_name: "Movie".to_string(),
            sequence: 0,
            class: crate::location::classify::TitleLocationClass::RootMove,
            source_library_id: "lib-1".to_string(),
            source_root_id: "root-a".to_string(),
            source_folder_path: Some(path_to_stored_string(&source_folder)),
            destination_library_id: "lib-1".to_string(),
            destination_root_id: "root-b".to_string(),
            destination_folder_path: Some(path_to_stored_string(&destination_folder)),
            destination_root_path: Some(path_to_stored_string(destination_root)),
            source_root_path: Some(path_to_stored_string(source_root)),
            same_volume: None,
            files: vec![RootMoveFileExecution {
                media_file_id: Some("mf-1".to_string()),
                source_path: path_to_stored_string(source_folder.join(file_name)),
                destination_path: path_to_stored_string(destination_folder.join(file_name)),
                size_bytes,
                source_content: None,
            }],
            deduplicated_sources: Vec::new(),
            renamed_destinations: Vec::new(),
            prune_directories: vec![path_to_stored_string(&source_folder)],
            warnings: Vec::new(),
            converted_facet: None,
            dropped_tag_prefixes: Vec::new(),
            merge_target_title_id: None,
        }],
        ..RootMoveExecutionPlan::default()
    }
}

/// The same plan as a cross-library transfer: the destination library differs,
/// so the catalog flip is library + root rather than root alone (FR-056).
fn single_title_transfer_plan(
    source_root: &Path,
    destination_root: &Path,
    file_name: &str,
    size_bytes: u64,
) -> RootMoveExecutionPlan {
    let mut plan = single_title_plan(source_root, destination_root, file_name, size_bytes);
    plan.titles[0].class = crate::location::classify::TitleLocationClass::CrossLibraryTransfer;
    plan.titles[0].destination_library_id = "lib-2".to_string();
    plan
}

fn placement_for(plan: &RootMoveExecutionPlan) -> TitlePlacementSnapshot {
    let title = &plan.titles[0];
    TitlePlacementSnapshot {
        root_folder_id: title.source_root_id.clone(),
        library_id: title.source_library_id.clone(),
        folder_path: title.source_folder_path.clone(),
        media_file_paths: title
            .files
            .iter()
            .filter(|file| file.media_file_id.is_some())
            .map(|file| file.source_path.clone())
            .collect(),
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn no_copy_placement_refuses_a_self_move_without_removing_the_file() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("movie.mkv");
    write_file(&source, b"hello world");
    stage_same_filesystem_file(&source, &source, Depth::Quick, &FolderPairs::default())
        .await
        .expect_err("self move is unsafe");
    assert_eq!(std::fs::read(&source).unwrap(), b"hello world");
}

#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn valid_hardlink_performs_zero_content_reads_even_after_unjournaled_restart() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let temp = tempfile::tempdir().unwrap();
    let plan = single_title_plan(
        &temp.path().join("source"),
        &temp.path().join("dest"),
        "movie.mkv",
        11,
    );
    let file = &plan.titles[0].files[0];
    write_file(&file.source(), b"hello world");
    std::fs::set_permissions(file.source(), std::fs::Permissions::from_mode(0o000)).unwrap();
    let copier = VerifiedCopier::with_read_back_opener(Arc::new(|_| {
        panic!("hardlink attempted a verification read")
    }));
    let mover = RootMoveFileMover::new(copier.0, Arc::new(NoPlacedContentPermissions));
    let work = plan.to_work_plan();
    let progress =
        crate::location::verify::CopyProgress::from_fn(|_| panic!("hardlink copied content"))
            .with_transfer_sink(|_, _| panic!("hardlink entered a copy or verification phase"));
    for _ in 0..2 {
        let verified = mover
            .move_file(FileMoveRequest {
                operation_id: "op",
                title: &work.titles[0],
                file: &work.titles[0].files[0],
                depth: VerificationDepth::Full,
                progress: &progress,
            })
            .await
            .unwrap();
        assert!(verified.permits_source_removal());
        assert!(verified.hashes.is_none());
        assert!(
            file.source().exists(),
            "no cleanup before catalog reconciliation"
        );
        assert_eq!(
            std::fs::metadata(file.source()).unwrap().ino(),
            std::fs::metadata(file.destination()).unwrap().ino()
        );
    }
    std::fs::set_permissions(file.source(), std::fs::Permissions::from_mode(0o600)).unwrap();
}

/// A source that is a symbolic link is copied as the file it names, so a
/// destination already there (a copy whose record a crash lost) is compared
/// with that file and proven, never refused as not a regular file. The link
/// and the file it names are left as they were.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_existing_destination_is_compared_with_the_file_a_linked_source_names() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("original.mkv");
    let source = temp.path().join("movie.mkv");
    let destination = temp.path().join("copied.mkv");
    write_file(&target, b"hello world");
    write_file(&destination, b"hello world");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &source).unwrap();
    #[cfg(windows)]
    if let Err(error) = std::os::windows::fs::symlink_file(&target, &source) {
        eprintln!(
            "skipped the linked-source case: this process may not create a symbolic link ({error})"
        );
        return;
    }
    let proof = super::super::resolution::compare_existing(
        &source,
        &destination,
        &crate::location::verify::CopyProgress::none(),
        None,
        crate::location::model::VerificationDepth::Full,
    )
    .await
    .expect("a linked source is compared by the file it names");
    assert_eq!(
        proof.outcome,
        crate::location::model::FileVerificationOutcome::Verified
    );
    assert!(proof.permits_source_removal());
    assert!(
        std::fs::symlink_metadata(&source)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read(&target).unwrap(), b"hello world");

    // Other content under the destination's name is a mismatch, both kept.
    write_file(&destination, b"other bytes");
    let proof = super::super::resolution::compare_existing(
        &source,
        &destination,
        &crate::location::verify::CopyProgress::none(),
        None,
        crate::location::model::VerificationDepth::Full,
    )
    .await
    .expect("compared");
    assert!(!proof.permits_source_removal());
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn same_filesystem_placement_resumes_after_crash_before_verification_journal() {
    for symlink in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let plan = single_title_plan(
            &temp.path().join("a"),
            &temp.path().join("b"),
            "movie.mkv",
            11,
        );
        let file = &plan.titles[0].files[0];
        write_file(&file.source(), b"hello world");
        // A linked source is staged as a link of its own on unix only; on
        // Windows it takes the verified copy and lands as a regular file.
        // Making a symbolic link there needs the right to; without it the
        // linked case shows nothing.
        if symlink {
            let target = temp.path().join("original.mkv");
            std::fs::rename(file.source(), &target).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(&target, file.source()).unwrap();
            #[cfg(windows)]
            if let Err(error) = std::os::windows::fs::symlink_file(&target, file.source()) {
                eprintln!(
                    "skipped the linked-source case: this process may not create a symbolic link ({error})"
                );
                continue;
            }
        }
        let store = InMemoryLocationOperationStore::new();
        let operation = queued_operation(
            "op-1",
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            VerificationDepth::Full,
        );
        store.insert_operation(operation.clone());
        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let mover = RootMoveFileMover::without_permissions();
        let work = plan.to_work_plan();
        mover
            .move_file(FileMoveRequest {
                operation_id: "op-1",
                title: &work.titles[0],
                file: &work.titles[0].files[0],
                depth: VerificationDepth::Full,
                progress: &crate::location::verify::CopyProgress::none(),
            })
            .await
            .unwrap();
        assert!(
            file.source().exists(),
            "placement must retain a resumable source"
        );
        assert!(
            store.verifications().is_empty(),
            "simulate crash before the journal write"
        );

        let admission = RootMoveAdmission::new(&plan, &catalog);
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
        let result = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
            .run("op-1", &work)
            .await
            .unwrap();
        let title = store.checkpoint("op-1", "title-1");
        assert_eq!(
            result.state,
            LocationOperationState::Completed,
            "linked source: {symlink}; title reason {:?}, detail {:?}",
            title.as_ref().and_then(|title| title.reason_code),
            title.as_ref().and_then(|title| title.detail.clone()),
        );
        assert_eq!(std::fs::read(file.destination()).unwrap(), b"hello world");
        assert_eq!(
            std::fs::symlink_metadata(file.destination())
                .unwrap()
                .file_type()
                .is_symlink(),
            symlink && cfg!(unix)
        );
        assert!(
            std::fs::symlink_metadata(file.source()).is_err(),
            "the source name is removed, a link's own name included"
        );
        if symlink {
            assert_eq!(
                std::fs::read(temp.path().join("original.mkv")).unwrap(),
                b"hello world",
                "the file a linked source names is never removed"
            );
        }
        reconciler
            .clean_up_title(&operation, &work.titles[0])
            .await
            .unwrap();
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn no_copy_cleanup_preserves_source_if_survivor_was_replaced() {
    struct FailingReconciler;
    #[async_trait]
    impl TitleReconciler for FailingReconciler {
        async fn reconcile_title(
            &self,
            _: &LocationOperation,
            _: &PlannedTitle,
        ) -> AppResult<TitleStepOutcome> {
            Err(AppError::Repository(
                "injected failure before cleanup".into(),
            ))
        }

        async fn clean_up_title(
            &self,
            _: &LocationOperation,
            _: &PlannedTitle,
        ) -> AppResult<TitleStepOutcome> {
            unreachable!("reconciliation failure must retain the source")
        }
    }

    let temp = tempfile::tempdir().unwrap();
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        11,
    );
    let file = &plan.titles[0].files[0];
    write_file(&file.source(), b"hello world");
    let store = InMemoryLocationOperationStore::new();
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    store.insert_operation(operation.clone());
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let result = LocationOperationRunner::new(&store, &mover, &admission, &FailingReconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .unwrap();
    assert_eq!(result.state, LocationOperationState::Failed);
    assert_eq!(store.verifications().len(), 1);
    std::fs::remove_file(file.destination()).unwrap();
    write_file(&file.destination(), b"other bytes");
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
    reconciler
        .clean_up_title(&operation, &plan.titles[0].to_planned_title())
        .await
        .expect_err("a changed survivor must not authorize source deletion");
    assert_eq!(std::fs::read(file.source()).unwrap(), b"hello world");
}

/// The plan and mover for a title whose one media file already exists,
/// byte for byte, at its destination: the transfer's quick check cannot tell
/// the pair apart, the full comparison proves them identical, and the resolver
/// records the `Identical` disposition the reconciler and cleanup act on.
fn identical_pair_fixture(
    temp: &tempfile::TempDir,
    store: &Arc<InMemoryLocationOperationStore>,
) -> (RootMoveExecutionPlan, RootMoveFileMover) {
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "film.mkv",
        4,
    );
    let file = &plan.titles[0].files[0];
    write_file(&file.source(), b"same");
    write_file(&file.destination(), b"same");
    let resolver = crate::location::resolution::ConflictResolver::new(
        store.clone(),
        BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
    );
    let mover = RootMoveFileMover::without_permissions().with_resolver(Arc::new(resolver));
    (plan, mover)
}

/// FR-073: a source the transfer proved byte-identical to the destination's
/// copy is redundant, so cleanup drops it outright — no recycle bin, no
/// warning — and the destination copy is the survivor the catalog row now
/// names. Running cleanup again finds nothing left to do.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_identical_source_is_dropped_outright_once_the_transfer_proves_it() {
    let temp = tempfile::tempdir().unwrap();
    let store = Arc::new(InMemoryLocationOperationStore::new());
    let (plan, mover) = identical_pair_fixture(&temp, &store);
    let file = plan.titles[0].files[0].clone();
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    store.insert_operation(operation.clone());
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);

    let outcome = LocationOperationRunner::new(&*store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(
        outcome.state,
        LocationOperationState::Completed,
        "dropping a proven-identical copy is not a warning: {:?}",
        outcome.warnings
    );
    assert_eq!(outcome.counters.dedups, 1);
    let rows = store.file_resolutions("op-1", "title-1").await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].disposition,
        crate::location::resolution::ResolutionDisposition::Identical
    );
    assert!(!file.source().exists(), "the redundant source copy is gone");
    assert_eq!(std::fs::read(file.destination()).unwrap(), b"same");
    assert!(
        catalog
            .writes()
            .iter()
            .any(|write| write == &format!("media:mf-1={}", file.destination_path)),
        "the catalog row names the surviving destination copy: {:?}",
        catalog.writes()
    );
    reconciler
        .clean_up_title(&operation, &plan.titles[0].to_planned_title())
        .await
        .expect("cleanup remains idempotent");
    assert_eq!(std::fs::read(file.destination()).unwrap(), b"same");
}

/// Three sample windows of one byte, with `middle` in the unsampled middle: the
/// quick check cannot tell two of these apart, a full comparison can.
fn sampled_alike(middle: u8) -> Vec<u8> {
    let window = crate::disk::CONTENT_SAMPLE_BYTES;
    let mut bytes = vec![7u8; 3 * window];
    bytes[window + window / 2] = middle;
    bytes
}

/// The user's depth decides an occupied destination whose head and tail agree
/// with the source's: at full depth the differing middle is found and both
/// versions are kept; at quick depth the pair merges and the source is dropped
/// at cleanup, with nothing read end to end.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_occupied_destination_the_samples_cannot_tell_apart_follows_the_depth() {
    for depth in [VerificationDepth::Full, VerificationDepth::Quick] {
        let temp = tempfile::tempdir().unwrap();
        let store = Arc::new(InMemoryLocationOperationStore::new());
        let source_bytes = sampled_alike(1);
        let destination_bytes = sampled_alike(2);
        let plan = single_title_plan(
            &temp.path().join("a"),
            &temp.path().join("b"),
            "film.mkv",
            source_bytes.len() as u64,
        );
        let file = plan.titles[0].files[0].clone();
        write_file(&file.source(), &source_bytes);
        write_file(&file.destination(), &destination_bytes);
        let resolver = crate::location::resolution::ConflictResolver::new(
            store.clone(),
            BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
        );
        // A copy, so the incoming version lands as its own file beside the
        // destination's rather than as a link to the source.
        let mover = RootMoveFileMover::without_permissions()
            .forcing_copies()
            .with_resolver(Arc::new(resolver));
        let operation = queued_operation(
            "op-1",
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            depth,
        );
        store.insert_operation(operation.clone());
        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let admission = RootMoveAdmission::new(&plan, &catalog);
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
        crate::disk::Disk::process().count_whole_reads();

        let outcome = LocationOperationRunner::new(&*store, &mover, &admission, &reconciler)
            .run("op-1", &plan.to_work_plan())
            .await
            .expect("run");

        let rows = store.file_resolutions("op-1", "title-1").await.unwrap();
        assert_eq!(rows.len(), 1, "{depth:?}");
        assert_eq!(
            std::fs::read(file.destination()).unwrap(),
            destination_bytes,
            "{depth:?}: the destination's version is never replaced"
        );
        match depth {
            VerificationDepth::Full => {
                assert_eq!(
                    rows[0].disposition,
                    crate::location::resolution::ResolutionDisposition::Preserved
                );
                let preserved = stored_path_to_path_buf(&rows[0].destination_path);
                assert_ne!(preserved, file.destination());
                assert_eq!(
                    std::fs::read(&preserved).unwrap(),
                    source_bytes,
                    "the incoming version is kept beside the destination's"
                );
            }
            VerificationDepth::Quick => {
                assert_eq!(
                    outcome.state,
                    LocationOperationState::Completed,
                    "{:?}",
                    outcome.warnings
                );
                assert_eq!(outcome.counters.dedups, 1);
                assert_eq!(
                    rows[0].disposition,
                    crate::location::resolution::ResolutionDisposition::Identical
                );
                assert!(rows[0].identity_hash.is_none());
                assert!(!file.source().exists(), "the merged source is dropped");
                for path in [file.source(), file.destination()] {
                    assert_eq!(
                        crate::disk::Disk::process().whole_reads_of(&path),
                        0,
                        "{path:?}"
                    );
                }
            }
        }
    }
}

/// Without a resolver, a destination already there that the quick check
/// matches is recorded as a content match, not a link, and its cleanup
/// compares the pair and removes the source as it does a copy's.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_quick_matched_destination_without_a_resolver_finishes_cleanup() {
    let temp = tempfile::tempdir().unwrap();
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        5,
    );
    let file = &plan.titles[0].files[0];
    write_file(&file.source(), b"first");
    write_file(&file.destination(), b"first");
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Quick,
    );
    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(operation.clone());
    let work = plan.to_work_plan();
    let verified = RootMoveFileMover::without_permissions()
        .forcing_copies()
        .move_file(FileMoveRequest {
            operation_id: "op-1",
            title: &work.titles[0],
            file: &work.titles[0].files[0],
            depth: VerificationDepth::Quick,
            progress: &crate::location::verify::CopyProgress::none(),
        })
        .await
        .expect("the existing destination is compared");
    assert!(verified.permits_source_removal());
    assert!(verified.hashes.is_none() && verified.content_matched);
    store
        .record_location_file_verification(&verified.into_record(
            crate::location::verify::FileVerificationIdentity {
                operation_id: "op-1",
                title_id: "title-1",
                media_file_id: Some("mf-1"),
            },
            chrono::Utc::now(),
        ))
        .await
        .unwrap();
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
    reconciler
        .clean_up_title(&operation, &plan.titles[0].to_planned_title())
        .await
        .expect("cleanup");
    assert!(!file.source().exists());
    assert_eq!(std::fs::read(file.destination()).unwrap(), b"first");
}

/// A record written before content matches were kept carries no hashes and no
/// match: it is still a link record. When the file numbers no longer say the
/// two names are one file, its cleanup retires the source only after the disk
/// service finds the destination holds the same content at the operation's
/// depth, and the destination and a neighbour are kept.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_old_record_without_hashes_or_a_match_retires_a_proven_source_as_a_link() {
    let temp = tempfile::tempdir().unwrap();
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        5,
    );
    let file = &plan.titles[0].files[0];
    // Separate files with equal bytes: the numbers do not say "same", so the
    // content check decides.
    write_file(&file.source(), b"first");
    write_file(&file.destination(), b"first");
    let neighbour = file.source().with_file_name("neighbour.mkv");
    write_file(&neighbour, b"other");
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Quick,
    );
    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(operation.clone());
    let record: crate::location::model::FileVerificationRecord =
        serde_json::from_value(serde_json::json!({
            "operation_id": "op-1",
            "title_id": "title-1",
            "media_file_id": "mf-1",
            "source_path": file.source_path,
            "destination_path": file.destination_path,
            "hashes": null,
            "depth": crate::location::model::AppliedVerificationDepth::exact(
                VerificationDepth::Quick,
            ),
            "outcome": crate::location::model::FileVerificationOutcome::Verified,
            "detail": null,
            "verified_at": chrono::Utc::now(),
        }))
        .expect("an old record decodes");
    assert!(!record.content_matched && record.is_link());
    store
        .record_location_file_verification(&record)
        .await
        .unwrap();
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
    reconciler
        .clean_up_title(&operation, &plan.titles[0].to_planned_title())
        .await
        .expect("a proven source is retired");
    assert!(!file.source().exists(), "the proven source is retired");
    assert_eq!(std::fs::read(file.destination()).unwrap(), b"first");
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"other");
}

/// C4: the identity proof authorizes dropping the source only while both
/// files are still the files that were compared. Whichever side changes (or
/// disappears) after the proof, the catalog is left alone and the source stays.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn copied_source_cleanup_revalidates_both_copies_after_interruption() {
    for changed in ["none", "source", "destination", "missing_destination"] {
        let temp = tempfile::tempdir().unwrap();
        let plan = single_title_plan(
            &temp.path().join("a"),
            &temp.path().join("b"),
            "movie.mkv",
            5,
        );
        let file = &plan.titles[0].files[0];
        write_file(&file.source(), b"first");
        write_file(&file.destination(), b"first");
        let unrelated = temp.path().join("unrelated.mkv");
        write_file(&unrelated, b"keep");
        let hashes = crate::location::verify::hash_existing_file(&file.source())
            .await
            .unwrap();
        let operation = queued_operation(
            "op-1",
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            VerificationDepth::Full,
        );
        let store = InMemoryLocationOperationStore::new();
        store.insert_operation(operation.clone());
        store
            .record_location_file_verification(&crate::location::model::FileVerificationRecord {
                operation_id: operation.id.clone(),
                title_id: "title-1".into(),
                media_file_id: Some("mf-1".into()),
                source_path: file.source_path.clone(),
                destination_path: file.destination_path.clone(),
                hashes: Some(hashes),
                depth: crate::location::model::AppliedVerificationDepth::exact(
                    VerificationDepth::Full,
                ),
                outcome: crate::location::model::FileVerificationOutcome::Verified,
                detail: None,
                verified_at: chrono::Utc::now(),
                content_matched: false,
            })
            .await
            .unwrap();
        match changed {
            "source" => write_file(&file.source(), b"other"),
            "destination" => write_file(&file.destination(), b"other"),
            "missing_destination" => std::fs::remove_file(file.destination()).unwrap(),
            _ => {}
        }
        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
        let result = reconciler
            .clean_up_title(&operation, &plan.titles[0].to_planned_title())
            .await;
        if changed == "none" {
            result.unwrap();
            assert!(!file.source().exists());
            assert_eq!(std::fs::read(file.destination()).unwrap(), b"first");
        } else {
            result.expect_err("changed copies must preserve the source");
            assert!(file.source().exists());
        }
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"keep");
    }
}

/// A destination rewritten in a way its recorded `file_version` cannot see —
/// the same length and timestamps, which is what a restore from backup or a
/// same-size rewrite leaves on a filesystem whose signature is length and mtime
/// — must not authorize dropping the source. The `Identical` disposal is the
/// one path with no recycle bin behind it, so the recorded identity hash has to
/// still describe the bytes that are there.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_identical_proof_whose_destination_no_longer_holds_those_bytes_keeps_the_source() {
    let temp = tempfile::tempdir().unwrap();
    let store = Arc::new(InMemoryLocationOperationStore::new());
    let (plan, mover) = identical_pair_fixture(&temp, &store);
    let file = plan.titles[0].files[0].clone();
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    store.insert_operation(operation.clone());
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
    let work = plan.to_work_plan();
    let verified = mover
        .move_file(FileMoveRequest {
            operation_id: "op-1",
            title: &work.titles[0],
            file: &work.titles[0].files[0],
            depth: VerificationDepth::Full,
            progress: &crate::location::verify::CopyProgress::none(),
        })
        .await
        .expect("initially identical");
    store
        .record_location_file_verification(&crate::location::model::FileVerificationRecord {
            operation_id: "op-1".into(),
            title_id: "title-1".into(),
            media_file_id: Some("mf-1".into()),
            source_path: file.source_path.clone(),
            destination_path: file.destination_path.clone(),
            hashes: verified.hashes.clone(),
            depth: verified.depth,
            outcome: verified.outcome,
            detail: None,
            verified_at: chrono::Utc::now(),
            content_matched: false,
        })
        .await
        .unwrap();

    // Different bytes, same length. The row is then re-stamped with the version
    // the rewritten destination carries, which is what a filesystem whose
    // signature cannot tell the two apart would have recorded — the row reads
    // as current while its identity hash describes content that is gone.
    write_file(&file.destination(), b"gone");
    let mut row = store
        .file_resolutions("op-1", "title-1")
        .await
        .unwrap()
        .remove(0);
    assert_eq!(
        row.disposition,
        crate::location::resolution::ResolutionDisposition::Identical
    );
    assert!(row.identity_hash.is_some(), "the transfer recorded a hash");
    row.destination_version = Some(
        crate::location::resolution::file_version(&file.destination())
            .await
            .unwrap(),
    );
    row.source_version = Some(
        crate::location::resolution::file_version(&file.source())
            .await
            .unwrap(),
    );
    store.save_file_resolution(&row).await.unwrap();
    assert!(
        row.proof_is_current(VerificationDepth::Quick).await,
        "the version check alone cannot see the rewrite; that is the point"
    );

    reconciler
        .clean_up_title(&operation, &plan.titles[0].to_planned_title())
        .await
        .expect_err("a proof whose bytes are gone must not authorize dropping the source");
    assert_eq!(
        std::fs::read(file.source()).unwrap(),
        b"same",
        "the source is preserved"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn changed_identical_copies_keep_the_source_and_catalog_intact() {
    for changed_copy in ["source", "destination", "missing"] {
        let temp = tempfile::tempdir().unwrap();
        let store = Arc::new(InMemoryLocationOperationStore::new());
        let (plan, mover) = identical_pair_fixture(&temp, &store);
        let file = plan.titles[0].files[0].clone();
        let operation = queued_operation(
            "op-1",
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            VerificationDepth::Full,
        );
        store.insert_operation(operation.clone());
        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
        let work = plan.to_work_plan();
        let verified = mover
            .move_file(FileMoveRequest {
                operation_id: "op-1",
                title: &work.titles[0],
                file: &work.titles[0].files[0],
                depth: VerificationDepth::Full,
                progress: &crate::location::verify::CopyProgress::none(),
            })
            .await
            .expect("initially identical");
        assert!(verified.permits_source_removal() && verified.hashes.is_some());
        store
            .record_location_file_verification(&crate::location::model::FileVerificationRecord {
                operation_id: "op-1".into(),
                title_id: "title-1".into(),
                media_file_id: Some("mf-1".into()),
                source_path: file.source_path.clone(),
                destination_path: file.destination_path.clone(),
                hashes: verified.hashes.clone(),
                depth: verified.depth,
                outcome: verified.outcome,
                detail: None,
                verified_at: chrono::Utc::now(),
                content_matched: false,
            })
            .await
            .unwrap();

        // Different lengths, so the recorded file versions cannot agree.
        match changed_copy {
            "source" => write_file(&file.source(), b"changed"),
            "destination" => write_file(&file.destination(), b"changed"),
            _ => std::fs::remove_file(file.destination()).unwrap(),
        }
        let title = plan.titles[0].to_planned_title();
        reconciler
            .reconcile_title(&operation, &title)
            .await
            .expect_err("stale before catalog writes");
        assert!(catalog.writes().is_empty(), "{changed_copy}");
        reconciler
            .clean_up_title(&operation, &title)
            .await
            .expect_err("stale before source disposal");
        assert!(file.source().exists(), "{changed_copy}: the source stays");
    }
}

/// A same-filesystem move copies no bytes; cleanup removes the old hard link
/// after the journal and catalog have made the new path durable.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn same_filesystem_moves_keep_the_no_copy_fast_path() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Completed);
    let destination = plan.titles[0].files[0].destination();
    assert_eq!(
        std::fs::read(&destination).expect("destination readable"),
        b"hello world"
    );
    assert!(!plan.titles[0].files[0].source().exists());

    let records = store.verifications();
    assert_eq!(records.len(), 1);
    assert!(
        records[0].hashes.is_none(),
        "a hard link copies no bytes, so there is nothing to hash"
    );
    assert!(records[0].outcome.permits_source_removal());
    // Nothing was recycled: cleanup only unlinks the redundant name.
    // The empty source folder was removed (FR-031).
    assert!(!source_root.join("Movie").exists());
}

/// FR-056: a transfer's catalog flip writes the destination library and the
/// destination root **together**, and never through the root-only write. A title
/// left in library A on a root of library B is a state nothing else can read, so
/// the two halves cannot be separate statements.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_cross_library_transfer_flips_library_and_root_in_one_write() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_transfer_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-transfer",
        LocationOperationType::CrossLibraryTransfer,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-transfer", &plan.to_work_plan())
        .await
        .expect("run");
    assert_eq!(outcome.state, LocationOperationState::Completed);

    let writes = catalog.writes();
    assert!(
        writes.contains(&"library:title-1=lib-2/root-b".to_string()),
        "the transfer flips library and root together: {writes:?}"
    );
    assert!(
        !writes.iter().any(|write| write.starts_with("root:")),
        "a transfer must not take the root-only write path: {writes:?}"
    );
    let placement = catalog.placement("title-1").expect("placement");
    assert_eq!(placement.library_id, "lib-2");
    assert_eq!(placement.root_folder_id, "root-b");
}

/// A destination folder the title cannot own is refused at admission, before
/// any file of the title is copied or any catalog row is written.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_refused_destination_folder_stops_the_move_before_any_file_moves() {
    let temp = tempfile::tempdir().expect("temp dir");
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        11,
    );
    let file = &plan.titles[0].files[0];
    write_file(&file.source(), b"hello world");
    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-refused",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    catalog.state.lock().expect("lock").refused_folders.insert(
        plan.titles[0]
            .destination_folder_path
            .clone()
            .expect("destination folder"),
    );
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let error = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-refused", &plan.to_work_plan())
        .await
        .expect_err("the refused folder stops the run");

    assert_eq!(
        error.validation_reason(),
        Some(
            crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderAlreadyOwnedTitle
                .code()
        )
    );
    assert_eq!(std::fs::read(file.source()).unwrap(), b"hello world");
    assert!(
        std::fs::symlink_metadata(file.destination()).is_err(),
        "nothing may be copied to a refused folder"
    );
    assert_eq!(catalog.writes(), Vec::<String>::new());
}

/// FR-089 on the transfer path: a title whose library this operation already
/// flipped is the operation's own footprint, not a foreign change. Without this
/// a run interrupted after a title's flip would refuse to re-enter it and the
/// resume could never converge.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_transfer_that_already_flipped_its_library_is_admitted_on_resume() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_transfer_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let operation = queued_operation(
        "op-transfer",
        LocationOperationType::CrossLibraryTransfer,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    let planned_title = plan.titles[0].to_planned_title();
    let none: BTreeSet<String> = BTreeSet::new();

    let mut placement = placement_for(&plan);
    placement.library_id = "lib-2".to_string();
    placement.root_folder_id = "root-b".to_string();
    let catalog = FakeCatalog::with_title("title-1", placement);
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let verdict = admission
        .admit_title(TitleAdmissionContext {
            operation: &operation,
            title: &planned_title,
            verified_destinations: &none,
        })
        .await
        .expect("admission");
    assert_eq!(verdict, TitleAdmission::Proceed);

    // A library this operation never named is still a stale input.
    let mut foreign = placement_for(&plan);
    foreign.library_id = "lib-9".to_string();
    let foreign_catalog = FakeCatalog::with_title("title-1", foreign);
    let foreign_admission = RootMoveAdmission::new(&plan, &foreign_catalog);
    let verdict = foreign_admission
        .admit_title(TitleAdmissionContext {
            operation: &operation,
            title: &planned_title,
            verified_destinations: &none,
        })
        .await
        .expect("admission");
    assert_matches!(
        verdict,
        TitleAdmission::Stale(_),
        "unexpected verdict: {verdict:?}"
    );
}

/// FR-032/FR-041: a same-filesystem hard link copies no bytes, so there are no
/// hashes to persist. Writing one anyway would put an unfounded value on the
/// media file and take it off the backfill queue.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_hard_link_placement_persists_no_content_hashes() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");
    std::fs::create_dir_all(
        plan.titles[0].files[0]
            .destination()
            .parent()
            .expect("destination parent"),
    )
    .expect("create destination folder");

    let catalog = Arc::new(FakeCatalog::with_title("title-1", placement_for(&plan)));
    let mover = RootMoveFileMover::without_permissions().with_catalog(catalog.clone());
    let work_plan = plan.to_work_plan();
    let planned_title = &work_plan.titles[0];

    let verified = mover
        .move_file(FileMoveRequest {
            operation_id: "op-1",
            title: planned_title,
            file: &planned_title.files[0],
            depth: VerificationDepth::Full,
            progress: &crate::location::verify::CopyProgress::none(),
        })
        .await
        .expect("rename placement");

    assert!(verified.permits_source_removal());
    assert!(
        verified.hashes.is_none(),
        "a rename streams no bytes through the hashers"
    );
    assert!(
        !catalog
            .writes()
            .iter()
            .any(|write| write.starts_with("hashes:")),
        "a rename must not write content hashes: {:?}",
        catalog.writes()
    );
}

/// US2.5 / FR-031: a cross-filesystem move copies, verifies with the real
/// copier, then flips the catalog, then recycles the source — in that order.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn cross_filesystem_moves_copy_verify_then_flip_the_catalog() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let mut plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    // Force the copy path: the fixture is one filesystem, so the mover would
    // otherwise rename. Pointing the source at a path the mover must copy from
    // is not possible in a temp dir, so the copier is exercised directly and
    // the runner is driven with a mover that always copies.
    plan.titles[0].same_volume = Some(false);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    struct AlwaysCopy {
        copier: VerifiedCopier,
        permissions: Arc<RecordingPermissions>,
    }

    #[async_trait]
    impl TitleFileMover for AlwaysCopy {
        async fn move_file(&self, request: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
            if let Some(parent) = request.file.destination_path.parent() {
                tokio::fs::create_dir_all(parent).await.expect("mkdir");
                self.permissions.apply_to_directory(parent).await?;
            }
            let verified = self
                .copier
                .copy_and_verify(VerifiedCopyRequest {
                    source: request.file.source_path.clone(),
                    destination: request.file.destination_path.clone(),
                    depth: request.depth,
                    claim: DestinationClaim::ClaimHere,
                    progress: request.progress.clone(),
                })
                .await?;
            if verified.permits_source_removal() {
                self.permissions
                    .apply_to_file(&request.file.destination_path)
                    .await?;
            }
            Ok(verified)
        }
    }

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let permissions = Arc::new(RecordingPermissions::default());
    let mover = AlwaysCopy {
        copier: VerifiedCopier::new(),
        permissions: permissions.clone(),
    };
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Completed);
    let records = store.verifications();
    assert_eq!(records.len(), 1);
    let hashes = records[0].hashes.as_ref().expect("a copy streams hashes");
    assert_eq!(hashes.size_bytes, 11);
    assert!(!hashes.full_blake3.is_empty());
    assert!(records[0].outcome.permits_source_removal());
    assert_eq!(records[0].depth.applied, VerificationDepth::Full);

    // Catalog ownership flipped, and only after the file was verified.
    assert_eq!(
        catalog.writes(),
        vec![
            format!("media:mf-1={}", plan.titles[0].files[0].destination_path),
            format!(
                "folder:title-1={}",
                plan.titles[0]
                    .destination_folder_path
                    .clone()
                    .expect("destination folder")
            ),
            "root:title-1=root-b".to_string(),
        ]
    );

    // The verified-redundant source copy is removed, not recycled: the bin
    // would only hold a second copy of what the destination already has.
    assert!(!plan.titles[0].files[0].source().exists());
    assert!(
        !source_root.join("Movie").exists(),
        "empty source dir pruned"
    );

    // FR-031: configured permissions were applied to the placed content.
    assert_eq!(
        permissions.files.lock().expect("lock").len(),
        1,
        "the placed file gets the configured modes"
    );
    assert!(!permissions.directories.lock().expect("lock").is_empty());
}

/// SC-006 at the lib level: a byte flipped after the write is detected at full
/// depth, the operation fails, and the source survives untouched (FR-044).
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn corruption_at_full_depth_blocks_source_removal() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    /// Copies, then flips a byte at the destination before verification reads
    /// it back — the injection SC-006 describes.
    struct CorruptingMover {
        copier: VerifiedCopier,
    }

    #[async_trait]
    impl TitleFileMover for CorruptingMover {
        async fn move_file(&self, request: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
            let destination = request.file.destination_path.clone();
            if let Some(parent) = destination.parent() {
                tokio::fs::create_dir_all(parent).await.expect("mkdir");
            }
            let hashes = self
                .copier
                .copy(
                    &request.file.source_path,
                    &destination,
                    DestinationClaim::ClaimHere,
                )
                .await?;
            let mut bytes = std::fs::read(&destination).expect("read back");
            bytes[0] ^= 0xFF;
            std::fs::write(&destination, &bytes).expect("corrupt");

            let assessment = self
                .copier
                .verify(
                    &request.file.source_path,
                    &destination,
                    &hashes,
                    request.depth,
                )
                .await?;
            Ok(VerifiedFile {
                source_path: request.file.source_path.clone(),
                destination_path: destination,
                hashes: Some(hashes),
                depth: assessment.depth,
                outcome: assessment.outcome,
                detail: assessment.detail,
                destination_mark: None,
                content_matched: false,
            })
        }
    }

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = CorruptingMover {
        copier: VerifiedCopier::new(),
    };
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Failed);
    let records = store.verifications();
    assert_eq!(records.len(), 1);
    assert!(!records[0].outcome.permits_source_removal());

    // The source is intact and the catalog never moved.
    assert!(plan.titles[0].files[0].source().exists());
    assert!(catalog.writes().is_empty());
    assert_eq!(
        catalog
            .placement("title-1")
            .expect("title still known")
            .root_folder_id,
        "root-a"
    );
}

/// SC-002's lib-level core: an interrupted run resumes and repeats no verified
/// work. The second run must not copy a file whose destination is already
/// recorded verified (FR-092).
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn resume_never_recopies_a_verified_file() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    /// Fails the whole run after the first file is verified, standing in for a
    /// process that died mid-operation.
    struct FailAfterFirstFile {
        inner: RootMoveFileMover,
        moved: Mutex<Vec<String>>,
        fail_after: bool,
    }

    #[async_trait]
    impl TitleFileMover for FailAfterFirstFile {
        async fn move_file(&self, request: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
            self.moved
                .lock()
                .expect("lock")
                .push(path_to_stored_string(&request.file.source_path));
            let verified = self.inner.move_file(request).await?;
            if self.fail_after {
                // The verification record has not been written yet, so record it
                // the way the runner would have, then abort.
                return Ok(verified);
            }
            Ok(verified)
        }
    }

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));

    // First run: a reconciler that fails, so the title never settles even
    // though its file was moved and its verification recorded.
    struct FailingReconciler;

    #[async_trait]
    impl TitleReconciler for FailingReconciler {
        async fn reconcile_title(
            &self,
            _operation: &LocationOperation,
            _title: &PlannedTitle,
        ) -> AppResult<TitleStepOutcome> {
            Err(AppError::Repository("interrupted".to_string()))
        }
    }

    let first_mover = FailAfterFirstFile {
        inner: RootMoveFileMover::without_permissions(),
        moved: Mutex::new(Vec::new()),
        fail_after: true,
    };
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let failing = FailingReconciler;
    let first = LocationOperationRunner::new(&store, &first_mover, &admission, &failing)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("first run");
    assert_eq!(first.state, LocationOperationState::Failed);
    assert_eq!(first_mover.moved.lock().expect("lock").len(), 1);
    assert_eq!(store.verifications().len(), 1);
    assert_eq!(
        store
            .checkpoint("op-1", "title-1")
            .expect("checkpoint")
            .state,
        TitleCheckpointState::Failed
    );

    // The interrupted operation is resumable: reset it to a non-terminal state
    // the way a restart's reconciliation would.
    let mut resumed = store.operation("op-1").expect("operation");
    resumed.state = LocationOperationState::Queued;
    resumed.completed_at = None;
    store.insert_operation(resumed);

    // Second run: the source and destination remain, and the destination
    // is already verified, so the mover must not be called at all.
    let second_mover = FailAfterFirstFile {
        inner: RootMoveFileMover::without_permissions(),
        moved: Mutex::new(Vec::new()),
        fail_after: false,
    };
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
    let second = LocationOperationRunner::new(&store, &second_mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("second run");

    assert_eq!(second.state, LocationOperationState::Completed);
    assert!(
        second_mover.moved.lock().expect("lock").is_empty(),
        "a verified destination is never moved again (FR-092)"
    );
    assert_eq!(store.verifications().len(), 1);
    assert_eq!(catalog.writes().len(), 3);
    assert_eq!(
        store.open_claim_count(),
        0,
        "a finished operation owns nothing"
    );
}

/// The state a process killed mid-copy leaves behind: the resolution row the
/// attempt saved before it started copying, and the partial it was writing
/// beside the destination.
async fn crashed_copy_fixture(
    temp: &tempfile::TempDir,
    store: &Arc<InMemoryLocationOperationStore>,
    partial_bytes: &[u8],
) -> (RootMoveExecutionPlan, RootMoveFileMover, std::path::PathBuf) {
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        11,
    );
    let file = &plan.titles[0].files[0];
    write_file(&file.source(), b"hello world");
    let destination = file.destination();
    let partial = crate::location::verify::partial_destination_path(&destination);
    write_file(&partial, partial_bytes);

    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    // The row the crashed attempt wrote before it opened the partial: this
    // operation's own record that it had claimed this destination.
    store
        .save_file_resolution(&crate::location::resolution::FileResolution {
            operation_id: "op-1".into(),
            title_id: "title-1".into(),
            source_path: crate::stored_paths::path_to_stored_string(file.source()),
            original_destination: crate::stored_paths::path_to_stored_string(&destination),
            destination_path: crate::stored_paths::path_to_stored_string(&destination),
            disposition: crate::location::resolution::ResolutionDisposition::Placed,
            completed: false,
            source_version: None,
            destination_version: None,
            identity_hash: None,
            warning: None,
            reason_code: None,
        })
        .await
        .expect("seed the crashed attempt's resolution row");

    let resolver = crate::location::resolution::ConflictResolver::new(
        store.clone(),
        BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
    );
    let mover = RootMoveFileMover::without_permissions()
        .forcing_copies()
        .with_resolver(Arc::new(resolver));
    (plan, mover, partial)
}

/// The edge case FR-033 names: "crash mid-copy → partial destination state is
/// expected and resumable". The crashed attempt's own resolution row is what
/// proves the partial under the staging name is this operation's work, so the
/// resumed run clears it, copies cleanly, and ends with the file verified
/// exactly once.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_partial_left_by_a_crashed_copy_does_not_block_the_resumed_run() {
    let temp = tempfile::tempdir().expect("temp dir");
    let store = Arc::new(InMemoryLocationOperationStore::new());
    let (plan, mover, partial) = crashed_copy_fixture(&temp, &store, b"hell").await;
    let destination = plan.titles[0].files[0].destination();
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);

    let outcome = LocationOperationRunner::new(&*store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Completed);
    assert_eq!(
        std::fs::read(&destination).expect("destination readable"),
        b"hello world",
        "the resumed copy wrote the whole file, not the crashed prefix"
    );
    assert!(!partial.exists(), "the abandoned partial is cleared");
    assert_eq!(
        store.verifications().len(),
        1,
        "the file is verified exactly once"
    );
    assert!(store.verifications()[0].outcome.permits_source_removal());
}

/// The same staging name, occupied by something this move never wrote: a user
/// file that happens to carry the suffix, or a partial another operation is
/// still writing. Nothing proves it is this operation's, so it is preserved and
/// the file fails instead — exactly what an occupied destination does.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_staging_path_this_move_never_claimed_is_preserved_rather_than_cleared() {
    let temp = tempfile::tempdir().expect("temp dir");
    let store = Arc::new(InMemoryLocationOperationStore::new());
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        11,
    );
    let file = plan.titles[0].files[0].clone();
    write_file(&file.source(), b"hello world");
    let destination = file.destination();
    let partial = crate::location::verify::partial_destination_path(&destination);
    // No resolution row: this operation has never claimed this destination, so
    // the occupant predates it.
    write_file(&partial, b"a file somebody else put here");

    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let resolver = crate::location::resolution::ConflictResolver::new(
        store.clone(),
        BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
    );
    let mover = RootMoveFileMover::without_permissions()
        .forcing_copies()
        .with_resolver(Arc::new(resolver));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);

    let outcome = LocationOperationRunner::new(&*store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Failed);
    assert_eq!(
        std::fs::read(&partial).expect("the occupant is still there"),
        b"a file somebody else put here",
        "a file this move did not write is never removed to make room for a copy"
    );
    assert!(
        !destination.exists(),
        "nothing was placed at the destination"
    );
    assert_eq!(
        std::fs::read(file.source()).expect("source readable"),
        b"hello world",
        "the source is preserved"
    );
}

/// Even with this operation's own row for the destination, an occupant that
/// cannot be an abandoned partial of this source — it is longer than the file
/// being copied — is somebody else's and is preserved.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_staging_occupant_larger_than_the_source_is_preserved() {
    let temp = tempfile::tempdir().expect("temp dir");
    let store = Arc::new(InMemoryLocationOperationStore::new());
    let (plan, mover, partial) =
        crashed_copy_fixture(&temp, &store, b"a much longer file than the source is").await;
    let file = plan.titles[0].files[0].clone();
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);

    let outcome = LocationOperationRunner::new(&*store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Failed);
    assert_eq!(
        std::fs::read(&partial).expect("the occupant is still there"),
        b"a much longer file than the source is"
    );
    assert_eq!(
        std::fs::read(file.source()).expect("source readable"),
        b"hello world",
        "the source is preserved"
    );
}

/// The narrower crash window: the copy finished and was promoted onto the
/// destination, but the process died before the verification record was
/// written. The destination proves against the source, so it is recorded and
/// the move carries on instead of failing on a name it cannot claim.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_destination_left_unrecorded_by_a_crash_is_proven_and_the_move_continues() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    let source = plan.titles[0].files[0].source();
    write_file(&source, b"hello world");
    let destination = plan.titles[0].files[0].destination();
    write_file(&destination, b"hello world");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions().forcing_copies();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Completed);
    let records = store.verifications();
    assert_eq!(records.len(), 1);
    assert!(records[0].outcome.permits_source_removal());
    assert_eq!(
        records[0].destination_path,
        plan.titles[0].files[0].destination_path
    );
    assert!(
        records[0].detail.is_none(),
        "successful comparison needs no diagnostic message"
    );
    assert!(
        records[0].hashes.is_some(),
        "proving a placed destination recovers the hashes a copy would have streamed"
    );
    assert_eq!(catalog.writes().len(), 3, "the catalog still flipped");
    assert!(
        !plan.titles[0].files[0].source().exists(),
        "the source is redundant once the destination is proven"
    );
}

/// The same window with a file that is not this operation's work: it does not
/// prove, so the title fails with the path in the detail — and the file is
/// neither replaced nor removed (C4).
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_destination_that_does_not_prove_fails_its_title_and_names_the_path() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");
    let destination = plan.titles[0].files[0].destination();
    write_file(&destination, b"a stranger's file");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions().forcing_copies();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Failed);
    assert!(
        outcome
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("movie.mkv")),
        "the failure names the file that did not prove: {:?}",
        outcome.detail
    );
    assert_eq!(
        std::fs::read(&destination).expect("destination readable"),
        b"a stranger's file",
        "a destination that did not prove is left exactly as it is"
    );
    assert!(
        plan.titles[0].files[0].source().exists(),
        "the source is never touched for an unproven destination (FR-044)"
    );
    assert!(catalog.writes().is_empty());
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn trusted_manual_completion_updates_missing_paths_without_file_work() {
    struct NoFileWork;
    #[async_trait]
    impl TitleFileMover for NoFileWork {
        async fn move_file(&self, _: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
            panic!("manual completion attempted file work");
        }
    }
    let temp = tempfile::tempdir().unwrap();
    let mut plan = single_title_plan(
        &temp.path().join("unavailable-source"),
        &temp.path().join("unavailable-destination"),
        "Season 1/episode.mkv",
        100,
    );
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let paths = std::mem::take(&mut plan.titles[0].files);
    let expected = paths[0].destination_path.clone();
    plan.catalog_paths.insert("title-1".into(), paths);
    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::UserMovedFiles,
        VerificationDepth::Full,
    ));
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
    let result = LocationOperationRunner::new(&store, &NoFileWork, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .unwrap();
    assert_eq!(result.state, LocationOperationState::Completed);
    assert!(store.verifications().is_empty());
    assert!(
        store
            .file_resolutions("op-1", "title-1")
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        catalog
            .writes()
            .iter()
            .any(|write| write.contains(&expected)),
        "catalog paths changed: {:?}",
        catalog.writes()
    );
    assert!(!temp.path().join("unavailable-destination").exists());
}

/// T033: a fileless title completes with no filesystem work at all — no
/// verification records, no recycling, just the root reference.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn catalog_only_titles_complete_without_touching_the_filesystem() {
    let plan = RootMoveExecutionPlan {
        titles: vec![RootMoveTitleExecution {
            title_id: "title-1".to_string(),
            title_name: "Fileless".to_string(),
            sequence: 0,
            class: crate::location::classify::TitleLocationClass::CatalogOnly,
            source_library_id: "lib-1".to_string(),
            source_root_id: "root-a".to_string(),
            source_folder_path: None,
            destination_library_id: "lib-1".to_string(),
            destination_root_id: "root-b".to_string(),
            destination_folder_path: None,
            destination_root_path: None,
            source_root_path: None,
            same_volume: None,
            files: Vec::new(),
            deduplicated_sources: Vec::new(),
            renamed_destinations: Vec::new(),
            prune_directories: Vec::new(),
            warnings: Vec::new(),
            converted_facet: None,
            dropped_tag_prefixes: Vec::new(),
            merge_target_title_id: None,
        }],
        ..RootMoveExecutionPlan::default()
    };

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::CatalogOnly,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title(
        "title-1",
        TitlePlacementSnapshot {
            root_folder_id: "root-a".to_string(),
            library_id: "lib-1".to_string(),
            folder_path: None,
            media_file_paths: BTreeSet::new(),
        },
    );
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Completed);
    assert!(store.verifications().is_empty());
    assert_eq!(catalog.writes(), vec!["root:title-1=root-b".to_string()]);
    assert_eq!(
        catalog.placement("title-1").expect("known").root_folder_id,
        "root-b"
    );
}

/// FR-031: cleanup removes only *empty* source directories. A directory that
/// still holds unmanaged content is left alone and warned about.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn cleanup_leaves_a_non_empty_source_directory_alone() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");
    // Something the operation never planned for, sitting beside the media file.
    write_file(&source_root.join("Movie").join("notes.txt"), b"mine");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::CompletedWithWarnings);
    assert!(source_root.join("Movie").exists());
    assert!(source_root.join("Movie").join("notes.txt").exists());
    assert!(
        outcome.warnings.iter().any(|warning| {
            warning.contains("was kept because it still has files in it")
                && warning.contains("Movie")
        }),
        "the user is told, in plain words, which folder survived and why: {:?}",
        outcome.warnings
    );
}

/// FR-089: a catalog input that changed underneath an unprocessed title is
/// stale; the operation stops and demands a new preview.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_changed_catalog_input_stops_the_operation_as_stale() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let mut placement = placement_for(&plan);
    // Someone moved the title to a third root between preview and start.
    placement.root_folder_id = "root-c".to_string();
    let catalog = FakeCatalog::with_title("title-1", placement);
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert_eq!(outcome.state, LocationOperationState::Failed);
    assert_eq!(
        outcome.stop_reason,
        Some(crate::location::executor::StopReason::StalePlan)
    );
    assert!(plan.titles[0].files[0].source().exists());
}

/// FR-089's carve-out, stated directly: a source that vanished because *this*
/// operation already verified its destination is resumable, not stale.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_already_verified_destination_is_not_stale() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    // The source is gone and the destination is present: exactly the state an
    // interrupted rename leaves behind.
    write_file(&plan.titles[0].files[0].destination(), b"hello world");

    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    let planned_title = plan.titles[0].to_planned_title();

    let verified: BTreeSet<String> =
        std::iter::once(plan.titles[0].files[0].destination_path.clone()).collect();
    let admitted = admission
        .admit_title(TitleAdmissionContext {
            operation: &operation,
            title: &planned_title,
            verified_destinations: &verified,
        })
        .await
        .expect("admission");
    assert_eq!(admitted, TitleAdmission::Proceed);

    // Without the verification record the same missing source *is* stale.
    let none: BTreeSet<String> = BTreeSet::new();
    let admitted = admission
        .admit_title(TitleAdmissionContext {
            operation: &operation,
            title: &planned_title,
            verified_destinations: &none,
        })
        .await
        .expect("admission");
    assert_matches!(admitted, TitleAdmission::Stale(_));
}

/// A title the catalog no longer knows is a stale plan, not a crash.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_deleted_title_stales_the_plan() {
    let temp = tempfile::tempdir().expect("temp dir");
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        11,
    );
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    catalog.forget("title-1");

    let admission = RootMoveAdmission::new(&plan, &catalog);
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    let planned_title = plan.titles[0].to_planned_title();
    let none: BTreeSet<String> = BTreeSet::new();

    let admitted = admission
        .admit_title(TitleAdmissionContext {
            operation: &operation,
            title: &planned_title,
            verified_destinations: &none,
        })
        .await
        .expect("admission");

    assert_matches!(admitted, TitleAdmission::Stale(_));
}

/// A tracked file that appeared after the preview changes what the plan would
/// move, so the plan is stale.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_newly_tracked_file_stales_the_plan() {
    let temp = tempfile::tempdir().expect("temp dir");
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        11,
    );
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let mut placement = placement_for(&plan);
    placement
        .media_file_paths
        .insert("/a/Movie/extra.mkv".to_string());
    let catalog = FakeCatalog::with_title("title-1", placement);

    let admission = RootMoveAdmission::new(&plan, &catalog);
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    let planned_title = plan.titles[0].to_planned_title();
    let none: BTreeSet<String> = BTreeSet::new();

    let admitted = admission
        .admit_title(TitleAdmissionContext {
            operation: &operation,
            title: &planned_title,
            verified_destinations: &none,
        })
        .await
        .expect("admission");

    assert_matches!(admitted, TitleAdmission::Stale(_));
}

/// FR-042: when the full read-back cannot run, verification falls back to the
/// quick floor and the reduced guarantee is recorded on the operation.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_quick_floor_fallback_is_counted_on_the_operation() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let mut plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    plan.titles[0].same_volume = Some(false);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    struct CopyWithoutReadBack {
        copier: VerifiedCopier,
    }

    #[async_trait]
    impl TitleFileMover for CopyWithoutReadBack {
        async fn move_file(&self, request: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
            if let Some(parent) = request.file.destination_path.parent() {
                tokio::fs::create_dir_all(parent).await.expect("mkdir");
            }
            self.copier
                .copy_and_verify(VerifiedCopyRequest {
                    source: request.file.source_path.clone(),
                    destination: request.file.destination_path.clone(),
                    depth: request.depth,
                    claim: DestinationClaim::ClaimHere,
                    progress: request.progress.clone(),
                })
                .await
        }
    }

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = CopyWithoutReadBack {
        copier: VerifiedCopier::with_read_back_opener(Arc::new(|_path: &Path| {
            ReadBackHandle::Unsupported("this filesystem cannot be read back".to_string())
        })),
    };
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    assert!(outcome.completed());
    let records = store.verifications();
    assert_eq!(records[0].depth.applied, VerificationDepth::Quick);
    assert!(records[0].depth.fell_back);
    assert_eq!(
        store
            .operation("op-1")
            .expect("operation")
            .verification_fallback_count,
        1
    );
    // Even at the quick floor, the source is still removed: the floor is a
    // pass, just a weaker one (FR-042/044).
    assert!(!plan.titles[0].files[0].source().exists());
}

/// The cache-bypass note travels with a full verification rather than
/// downgrading it — a cached read-back is still a full read-back.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_rejected_cache_bypass_stays_a_full_verification() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source = temp.path().join("source.bin");
    let destination = temp.path().join("destination.bin");
    write_file(&source, b"hello world");

    let copier = VerifiedCopier::with_read_back_opener(Arc::new(|path: &Path| {
        match std::fs::File::open(path) {
            Ok(file) => ReadBackHandle::Ready {
                file: file.into(),
                bypass: CacheBypass::Rejected("not supported here".to_string()),
            },
            Err(error) => ReadBackHandle::Unavailable(error.to_string()),
        }
    }));

    let verified = copier
        .copy_and_verify(VerifiedCopyRequest {
            source,
            destination,
            depth: VerificationDepth::Full,
            claim: DestinationClaim::ClaimHere,
            progress: crate::location::verify::CopyProgress::none(),
        })
        .await
        .expect("copy");

    assert_eq!(verified.depth.applied, VerificationDepth::Full);
    assert!(!verified.depth.fell_back);
    assert!(verified.permits_source_removal());
    assert!(
        verified
            .detail
            .as_deref()
            .expect("detail")
            .contains("not cache-bypassed")
    );
}

// ── US9 depth, through the runner with the real copier ──────────────────────

/// Bigger than two sample windows, so the quick check's head and tail windows
/// are a real subset of the file rather than the whole of it.
const THREE_SAMPLE_WINDOWS: usize = crate::fs_integrity::IMPORT_CONTENT_PROOF_SAMPLE_BYTES * 3;

/// A cross-filesystem mover that copies with the real copier and, when asked,
/// flips one byte at the destination between the write and the read-back — the
/// injection SC-006 describes, at a caller-chosen offset so the same fixture can
/// aim inside or outside the quick check's sampled windows.
struct CopyThenCorrupt {
    copier: VerifiedCopier,
    corrupt_at: Option<usize>,
}

#[async_trait]
impl TitleFileMover for CopyThenCorrupt {
    async fn move_file(&self, request: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
        let destination = request.file.destination_path.clone();
        if let Some(parent) = destination.parent() {
            tokio::fs::create_dir_all(parent).await.expect("mkdir");
        }
        let hashes = self
            .copier
            .copy(
                &request.file.source_path,
                &destination,
                DestinationClaim::ClaimHere,
            )
            .await?;

        if let Some(offset) = self.corrupt_at {
            let mut bytes = std::fs::read(&destination).expect("read back");
            bytes[offset] ^= 0b0000_0001;
            std::fs::write(&destination, &bytes).expect("corrupt");
        }

        let assessment = self
            .copier
            .verify(
                &request.file.source_path,
                &destination,
                &hashes,
                request.depth,
            )
            .await?;
        Ok(VerifiedFile {
            source_path: request.file.source_path.clone(),
            destination_path: destination,
            hashes: Some(hashes),
            depth: assessment.depth,
            outcome: assessment.outcome,
            detail: assessment.detail,
            destination_mark: None,
            content_matched: false,
        })
    }
}

/// Writes a byte pattern so a flipped bit is a real content difference rather
/// than a coincidence of repeated bytes.
fn write_pattern_file(path: &Path, len: usize) {
    let data: Vec<u8> = Vec::from_fn(len, |index| (index % 251) as u8);
    write_file(path, &data);
}

/// Stages a one-title cross-filesystem move of a `THREE_SAMPLE_WINDOWS`-byte
/// file and runs it at `depth` with `corrupt_at` applied after the copy.
async fn run_copy_at_depth(
    temp: &Path,
    depth: VerificationDepth,
    corrupt_at: Option<usize>,
) -> (
    OperationRunOutcome,
    RootMoveExecutionPlan,
    InMemoryLocationOperationStore,
    FakeCatalog,
) {
    let source_root = temp.join("a");
    let destination_root = temp.join("b");
    let mut plan = single_title_plan(
        &source_root,
        &destination_root,
        "movie.mkv",
        THREE_SAMPLE_WINDOWS as u64,
    );
    plan.titles[0].same_volume = Some(false);
    write_pattern_file(&plan.titles[0].files[0].source(), THREE_SAMPLE_WINDOWS);

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        depth,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = CopyThenCorrupt {
        copier: VerifiedCopier::new(),
        corrupt_at,
    };
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-1", &plan.to_work_plan())
        .await
        .expect("run");

    (outcome, plan, store, catalog)
}

/// US9.2 through the runner: the operator's quick preference reaches the copy,
/// the per-file record is stamped `quick` without a fallback flag, and the
/// weaker proof still unblocks recycling the source (FR-042/043/044).
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_quick_depth_copy_records_the_reduced_guarantee_and_still_settles() {
    let temp = tempfile::tempdir().expect("temp dir");
    let (outcome, plan, store, catalog) =
        run_copy_at_depth(temp.path(), VerificationDepth::Quick, None).await;

    assert_eq!(outcome.state, LocationOperationState::Completed);
    let records = store.verifications();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].depth.applied, VerificationDepth::Quick);
    assert_eq!(records[0].depth.requested, VerificationDepth::Quick);
    assert!(
        !records[0].depth.fell_back,
        "quick was the preference, not a floor the run dropped to"
    );
    assert_eq!(
        store
            .operation("op-1")
            .expect("operation")
            .verification_fallback_count,
        0
    );
    // The copy still streams both hashes, so a quick-verified move leaves the
    // backfill queue just like a full one (FR-041).
    let hashes = records[0].hashes.as_ref().expect("a copy streams hashes");
    assert_eq!(hashes.size_bytes, THREE_SAMPLE_WINDOWS as u64);
    assert!(!hashes.full_blake3.is_empty());

    assert!(records[0].outcome.permits_source_removal());
    assert!(!plan.titles[0].files[0].source().exists());
    assert_eq!(
        catalog.writes().len(),
        3,
        "catalog flipped after verification"
    );
    assert!(!plan.titles[0].files[0].source().exists());
}

/// SC-006's quick-check half: a byte flipped inside the sampled head window is
/// caught even at the reduced depth, and a failed check refuses source removal
/// exactly as it does at full depth (FR-044).
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn corruption_inside_the_sampled_window_blocks_source_removal_at_quick_depth() {
    let temp = tempfile::tempdir().expect("temp dir");
    let (outcome, plan, store, catalog) =
        run_copy_at_depth(temp.path(), VerificationDepth::Quick, Some(7)).await;

    assert_eq!(outcome.state, LocationOperationState::Failed);
    let records = store.verifications();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].depth.applied, VerificationDepth::Quick);
    assert!(!records[0].outcome.permits_source_removal());

    assert!(plan.titles[0].files[0].source().exists());
    assert!(catalog.writes().is_empty());
    assert_eq!(
        catalog
            .placement("title-1")
            .expect("title still known")
            .root_folder_id,
        "root-a"
    );
}

/// The reduced guarantee stated as a limit, at the runner level this time: the
/// same corruption the quick check misses in the unsampled middle is caught at
/// full depth. This is why full is the default (FR-042).
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn corruption_in_the_unsampled_middle_needs_full_depth() {
    let middle = crate::fs_integrity::IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 17;

    let quick_temp = tempfile::tempdir().expect("temp dir");
    let (quick, quick_plan, quick_store, _) =
        run_copy_at_depth(quick_temp.path(), VerificationDepth::Quick, Some(middle)).await;
    assert_eq!(
        quick.state,
        LocationOperationState::Completed,
        "quick deliberately does not read the middle of the file"
    );
    assert!(
        quick_store.verifications()[0]
            .outcome
            .permits_source_removal()
    );
    assert!(!quick_plan.titles[0].files[0].source().exists());

    let full_temp = tempfile::tempdir().expect("temp dir");
    let (full, full_plan, full_store, _) =
        run_copy_at_depth(full_temp.path(), VerificationDepth::Full, Some(middle)).await;
    assert_eq!(full.state, LocationOperationState::Failed);
    assert!(
        !full_store.verifications()[0]
            .outcome
            .permits_source_removal()
    );
    assert!(full_plan.titles[0].files[0].source().exists());
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn planned_source_paths_lists_every_source() {
    let temp = tempfile::tempdir().expect("temp dir");
    let plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "movie.mkv",
        11,
    );

    assert_eq!(planned_source_paths(&plan).len(), 1);
}

// ── FR-088: media-server refresh on completion ──────────────────────────────

/// Records what the location subsystem asked the media servers to re-read.
#[derive(Default)]
struct RecordingMediaServerRefresh {
    requests: Mutex<Vec<MediaServerRefreshRequest>>,
}

impl RecordingMediaServerRefresh {
    fn requests(&self) -> Vec<MediaServerRefreshRequest> {
        self.requests.lock().expect("lock").clone()
    }
}

#[async_trait]
impl LocationMediaServerRefresh for RecordingMediaServerRefresh {
    async fn refresh_media_servers(&self, request: MediaServerRefreshRequest) -> AppResult<()> {
        self.requests.lock().expect("lock").push(request);
        Ok(())
    }
}

/// FR-088, the whole story: a real move runs to completion over real files, and
/// the media servers are asked to re-read exactly the destination folder the
/// content landed in — not the source, not the library.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_completed_move_asks_media_servers_to_re_read_the_destination_folder() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-refresh",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-refresh", &plan.to_work_plan())
        .await
        .expect("run");
    assert_eq!(outcome.state, LocationOperationState::Completed);

    let refresh = RecordingMediaServerRefresh::default();
    notify_media_servers_for_operation(&store, &refresh, "op-refresh", outcome.state).await;

    let requests = refresh.requests();
    assert_eq!(requests.len(), 1, "one notification per finished operation");
    assert_eq!(requests[0].operation_id, "op-refresh");
    assert_eq!(
        requests[0].folders,
        vec![
            plan.titles[0]
                .source_folder_path
                .clone()
                .expect("planned source folder"),
            plan.titles[0]
                .destination_folder_path
                .clone()
                .expect("planned destination folder")
        ],
        "the notification names both folders changed by the move"
    );
}

/// The other half: a cancel that lands before the first title settles moved
/// nothing, so no media server is told anything. The gate is per title, from the
/// checkpoints — not "was the operation canceled?" — which is what keeps a
/// cancel that *had* already finished titles from going silent about them.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_canceled_move_that_placed_nothing_notifies_no_media_server() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-canceled",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    store
        .request_location_operation_cancel("op-canceled")
        .await
        .expect("cancel recorded");

    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);

    let outcome = LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-canceled", &plan.to_work_plan())
        .await
        .expect("a canceled run still returns an outcome");
    assert_eq!(outcome.state, LocationOperationState::Canceled);
    assert!(
        !plan.titles[0].files[0].destination().exists(),
        "nothing was placed, so there is nothing for a media server to find"
    );

    let refresh = RecordingMediaServerRefresh::default();
    notify_media_servers_for_operation(&store, &refresh, "op-canceled", outcome.state).await;
    assert!(refresh.requests().is_empty());
}

/// A run that stopped short of terminal keeps quiet: its checkpoints are durable
/// and the terminal run that eventually follows covers them, so notifying here
/// would only duplicate that.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_run_that_has_not_reached_a_terminal_state_notifies_nothing() {
    let temp = tempfile::tempdir().expect("temp dir");
    let source_root = temp.path().join("a");
    let destination_root = temp.path().join("b");
    let plan = single_title_plan(&source_root, &destination_root, "movie.mkv", 11);
    write_file(&plan.titles[0].files[0].source(), b"hello world");

    let store = InMemoryLocationOperationStore::new();
    store.insert_operation(queued_operation(
        "op-running",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    ));
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
    LocationOperationRunner::new(&store, &mover, &admission, &reconciler)
        .run("op-running", &plan.to_work_plan())
        .await
        .expect("run");

    let refresh = RecordingMediaServerRefresh::default();
    notify_media_servers_for_operation(
        &store,
        &refresh,
        "op-running",
        LocationOperationState::Moving,
    )
    .await;
    assert!(refresh.requests().is_empty());
}

/// The disk service's read of a name, links not followed.
async fn read_of(path: &Path) -> Mark {
    Disk::process().fingerprint(path).await.expect("readable")
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_real_second_link_is_a_second_link() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("movie.mkv");
    let destination = temp.path().join("linked.mkv");
    write_file(&source, b"hello world");
    std::fs::hard_link(&source, &destination).unwrap();
    assert_eq!(
        shared_inode(
            &source,
            &destination,
            &read_of(&source).await,
            &read_of(&destination).await,
            Depth::Quick,
            &FolderPairs::default()
        )
        .await
        .expect("told"),
        SharedInode::SecondLink
    );
    assert!(
        stage_same_filesystem_file(&source, &destination, Depth::Quick, &FolderPairs::default())
            .await
            .expect("an existing second link is a placement")
    );
}

/// One directory entry reached through a second spelling (here `sub/..`, as a
/// case-folding mount does with `Movie.mkv` and `movie.mkv`) shares its inode
/// with itself and has a link count of one. Removing either name would remove
/// the only entry, so it is never a second link.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_alias_of_the_only_entry_is_never_a_second_link() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("sub")).unwrap();
    let source = temp.path().join("movie.mkv");
    let alias = temp.path().join("sub").join("..").join("movie.mkv");
    write_file(&source, b"hello world");
    assert_eq!(
        shared_inode(
            &source,
            &alias,
            &read_of(&source).await,
            &read_of(&alias).await,
            Depth::Quick,
            &FolderPairs::default()
        )
        .await
        .expect("told"),
        SharedInode::OneEntry
    );
    // The staging path refuses it (canonicalize already matches here).
    stage_same_filesystem_file(&source, &alias, Depth::Quick, &FolderPairs::default())
        .await
        .expect_err("an alias of the only entry is refused");
    assert_eq!(std::fs::read(&source).unwrap(), b"hello world");
}

/// A link count of two does not make two names in one directory two entries:
/// the listing must hold both spellings exactly.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_linked_file_reached_by_an_unlisted_spelling_is_one_entry() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("sub")).unwrap();
    let source = temp.path().join("movie.mkv");
    write_file(&source, b"hello world");
    // A seeding copy elsewhere raises the link count to two.
    std::fs::hard_link(&source, temp.path().join("sub").join("seed.mkv")).unwrap();
    let alias = temp.path().join("sub").join("..").join("movie.mkv");
    assert_eq!(
        shared_inode(
            &source,
            &alias,
            &read_of(&source).await,
            &read_of(&alias).await,
            Depth::Quick,
            &FolderPairs::default()
        )
        .await
        .expect("told"),
        SharedInode::OneEntry
    );
}

/// On a volume that folds case, another spelling of a linked file's name
/// reads as the same file with another name, but the listing holds only one
/// spelling, so the pair is one entry and staging refuses it. Where the
/// volume tells case apart the other spelling is absent and there is
/// nothing to show.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn another_case_of_a_linked_name_is_one_entry() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("seed")).unwrap();
    let source = temp.path().join("Movie.mkv");
    write_file(&source, b"hello world");
    std::fs::hard_link(&source, temp.path().join("seed").join("seed.mkv")).unwrap();
    let alias = temp.path().join("movie.mkv");
    let Ok(alias_read) = Disk::process().fingerprint(&alias).await else {
        return;
    };
    assert_eq!(
        shared_inode(
            &source,
            &alias,
            &read_of(&source).await,
            &alias_read,
            Depth::Quick,
            &FolderPairs::default()
        )
        .await
        .expect("told"),
        SharedInode::OneEntry
    );
    stage_same_filesystem_file(&source, &alias, Depth::Quick, &FolderPairs::default())
        .await
        .expect_err("another spelling of the only entry is refused");
    assert_eq!(std::fs::read(&source).unwrap(), b"hello world");
}

/// File numbers never make two folders, nor do paths that resolve apart,
/// since one folder reached through two server-side spellings resolves to two
/// strings. Names in one folder, by the reads or by spelling, are two entries
/// only when they differ and that folder lists both; names in folders not
/// shown to be one are when each folder lists its own name. Resolving to one
/// path is still a finding, of one path.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn folders_are_one_only_as_the_reads_or_the_spelling_say() {
    let at = |path: &str| PathBuf::from(path);
    assert!(in_one_folder(
        Sameness::Same,
        &at("/fixture/a/movie.mkv"),
        &at("/fixture/b/movie.mkv")
    ));
    assert!(in_one_folder(
        Sameness::CannotTell,
        &at("/fixture/a/movie.mkv"),
        &at("/fixture/a/sub/../other.mkv")
    ));
    assert!(!in_one_folder(
        Sameness::CannotTell,
        &at("/fixture/a/movie.mkv"),
        &at("/fixture/b/movie.mkv")
    ));
    let resolved = |source: Option<&str>, destination: Option<&str>| Resolved {
        source: source.map(PathBuf::from),
        destination: destination.map(PathBuf::from),
    };
    assert!(resolved(Some("/fixture/a/movie.mkv"), Some("/fixture/a/movie.mkv")).one_path());
    assert!(resolved(None, None).one_path());
    assert!(!resolved(Some("/fixture/a/movie.mkv"), Some("/fixture/b/movie.mkv")).one_path());

    // Two real folders, each with its own file under one name: a listing
    // cannot show them two, since one folder under two spellings lists the
    // name in both; only setting the source aside can.
    let temp = tempfile::tempdir().unwrap();
    let (first, second) = (temp.path().join("a"), temp.path().join("b"));
    std::fs::create_dir(&first).unwrap();
    std::fs::create_dir(&second).unwrap();
    write_file(&first.join("movie.mkv"), b"hello world");
    write_file(&second.join("movie.mkv"), b"hello world");
    let (source, destination) = (first.join("movie.mkv"), second.join("movie.mkv"));
    assert!(!distinct_entries_in(Sameness::CannotTell, &source, &destination).await);
    // Other names in folders not shown one are two entries as each folder
    // lists its own name.
    write_file(&second.join("renamed.mkv"), b"hello world");
    assert!(distinct_entries_in(Sameness::CannotTell, &source, &second.join("renamed.mkv")).await);
    // A name its folder does not list is no entry of its own.
    let unlisted_elsewhere = second.join("absent.mkv");
    assert!(!distinct_entries_in(Sameness::CannotTell, &source, &unlisted_elsewhere).await);
    // Two names in one folder are two entries only as both are listed.
    write_file(&first.join("other.mkv"), b"hello world");
    let other = first.join("other.mkv");
    assert!(distinct_entries_in(Sameness::CannotTell, &source, &other).await);
    let unlisted = first.join("absent.mkv");
    assert!(!distinct_entries_in(Sameness::CannotTell, &source, &unlisted).await);
    // One folder by the reads, one name: one entry.
    assert!(!distinct_entries_in(Sameness::Same, &source, &first.join("movie.mkv")).await);
}

/// Same-named hard links of many files in two folders, as a root move that
/// keeps file names meets them: the first pair's set-aside shows the two
/// folders are two, and every other pair in them is two entries without
/// another set-aside. Every name is still there afterwards.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn one_set_aside_settles_two_folders_for_every_same_named_link() {
    let temp = tempfile::tempdir().unwrap();
    let (first, second) = (temp.path().join("a"), temp.path().join("b"));
    std::fs::create_dir(&first).unwrap();
    std::fs::create_dir(&second).unwrap();
    let names: Vec<String> = (0..6).map(|index| format!("episode-{index}.mkv")).collect();
    for name in &names {
        write_file(&first.join(name), name.as_bytes());
        std::fs::hard_link(first.join(name), second.join(name)).unwrap();
    }
    let folders = FolderPairs::default();
    for name in &names {
        let (source, destination) = (first.join(name), second.join(name));
        assert_eq!(
            shared_inode(
                &source,
                &destination,
                &read_of(&source).await,
                &read_of(&destination).await,
                Depth::Quick,
                &folders,
            )
            .await
            .expect("told"),
            SharedInode::SecondLink,
            "{name}"
        );
    }
    assert_eq!(folders.set_asides(), 1);
    for name in &names {
        assert_eq!(std::fs::read(first.join(name)).unwrap(), name.as_bytes());
        assert_eq!(std::fs::read(second.join(name)).unwrap(), name.as_bytes());
    }
}

/// Many files in one folder reached under two spellings: the first file's
/// set-aside shows the two spellings are one folder, and every other file
/// under them is refused as one entry without another set-aside. Every file
/// is still there afterwards.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn one_folder_under_two_spellings_refuses_every_same_named_file() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("a");
    std::fs::create_dir_all(folder.join("sub")).unwrap();
    let names: Vec<String> = (0..6).map(|index| format!("episode-{index}.mkv")).collect();
    for name in &names {
        write_file(&folder.join(name), name.as_bytes());
    }
    let folders = FolderPairs::default();
    for name in &names {
        let (source, alias) = (folder.join(name), folder.join("sub").join("..").join(name));
        assert!(
            !entries_apart(
                &source,
                &read_of(&source).await,
                &alias,
                &read_of(&alias).await,
                Depth::Quick,
                &folders,
            )
            .await
            .expect("told"),
            "{name}"
        );
    }
    assert_eq!(folders.set_asides(), 1);
    for name in &names {
        assert_eq!(std::fs::read(folder.join(name)).unwrap(), name.as_bytes());
    }
}

/// A read as a volume that numbers names anew gives it: kind, length and
/// times kept, no volume and no file number.
fn renumbered(mark: &Mark) -> Mark {
    let mut fields: Vec<String> = mark.to_stored().split(':').map(str::to_owned).collect();
    fields[6] = "-".to_owned();
    fields[7] = "-".to_owned();
    Mark::from_stored(&fields.join(":")).expect("a stored mark")
}

/// A linked placement read where the numbers do not say one file: a second
/// link whose names read unnumbered retires the source and keeps the
/// destination, at both depths. A neighbour in each folder is untouched.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_renumbered_link_pair_retires_the_source_and_keeps_the_destination() {
    for depth in [Depth::Quick, Depth::Full] {
        let temp = tempfile::tempdir().unwrap();
        let (first, second) = (temp.path().join("a"), temp.path().join("b"));
        write_file(&first.join("movie.mkv"), b"linked content");
        std::fs::create_dir_all(&second).unwrap();
        std::fs::hard_link(first.join("movie.mkv"), second.join("movie.mkv")).unwrap();
        write_file(&first.join("neighbour.mkv"), b"neighbour");
        write_file(&second.join("neighbour.mkv"), b"neighbour");
        let (source, destination) = (first.join("movie.mkv"), second.join("movie.mkv"));
        let folders = FolderPairs::default();

        retire_unnumbered_link_source(
            &source,
            &renumbered(&read_of(&source).await),
            &destination,
            &renumbered(&read_of(&destination).await),
            "a/movie.mkv",
            depth,
            &folders,
        )
        .await
        .expect("a proven second entry retires the source");

        assert!(std::fs::symlink_metadata(&source).is_err(), "{depth:?}");
        assert_eq!(std::fs::read(&destination).unwrap(), b"linked content");
        assert_eq!(
            std::fs::read(first.join("neighbour.mkv")).unwrap(),
            b"neighbour"
        );
        assert_eq!(
            std::fs::read(second.join("neighbour.mkv")).unwrap(),
            b"neighbour"
        );
        assert_eq!(
            std::fs::read_dir(&first).unwrap().count(),
            1,
            "nothing set aside is left behind at {depth:?}"
        );
    }
}

/// One folder reached under two spellings, read unnumbered, holds the only
/// copy: the set-aside shows one entry, so the source stays and the cleanup
/// is refused; a later file in the same folders is refused without another
/// set-aside. A neighbour is untouched.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_unnumbered_link_under_two_spellings_keeps_the_only_copy() {
    for depth in [Depth::Quick, Depth::Full] {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("a");
        std::fs::create_dir_all(folder.join("sub")).unwrap();
        write_file(&folder.join("movie.mkv"), b"only copy");
        write_file(&folder.join("later.mkv"), b"later copy");
        write_file(&folder.join("neighbour.mkv"), b"neighbour");
        let folders = FolderPairs::default();
        for name in ["movie.mkv", "later.mkv"] {
            let (source, alias) = (folder.join(name), folder.join("sub").join("..").join(name));
            let error = retire_unnumbered_link_source(
                &source,
                &renumbered(&read_of(&source).await),
                &alias,
                &renumbered(&read_of(&alias).await),
                name,
                depth,
                &folders,
            )
            .await
            .expect_err("one entry is never retired");
            assert_eq!(
                error
                    .validation_reason()
                    .and_then(crate::LocationReason::parse),
                Some(crate::LocationReason::SourceDestinationSamePath),
                "{name} at {depth:?}"
            );
        }
        assert_eq!(folders.set_asides(), 1, "{depth:?}");
        assert_eq!(
            std::fs::read(folder.join("movie.mkv")).unwrap(),
            b"only copy"
        );
        assert_eq!(
            std::fs::read(folder.join("later.mkv")).unwrap(),
            b"later copy"
        );
        assert_eq!(
            std::fs::read(folder.join("neighbour.mkv")).unwrap(),
            b"neighbour"
        );
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 4, "{depth:?}");
    }
}

/// A linked source an interrupted retire left at its set-aside name, beside a
/// destination that is a separate file (the content lane) or a second link
/// to it (the numbers lane): it is put back and retired from the start, the
/// destination and a neighbour are kept, and nothing is left at the
/// set-aside name, at both depths.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_linked_source_left_set_aside_is_put_back_and_retired() {
    for second_link in [false, true] {
        for depth in [Depth::Quick, Depth::Full] {
            let temp = tempfile::tempdir().unwrap();
            let (first, second) = (temp.path().join("a"), temp.path().join("b"));
            let (source, destination) = (first.join("movie.mkv"), second.join("movie.mkv"));
            write_file(&source, b"linked content");
            std::fs::create_dir_all(&second).unwrap();
            if second_link {
                std::fs::hard_link(&source, &destination).unwrap();
            } else {
                write_file(&destination, b"linked content");
            }
            write_file(&first.join("neighbour.mkv"), b"neighbour");
            let aside = crate::disk::aside_path_for(&source);
            std::fs::rename(&source, &aside).unwrap();
            let folders = FolderPairs::default();

            retire_linked_source(&source, &destination, "a/movie.mkv", depth, &folders)
                .await
                .expect("the put-back source is retired");

            let case = format!("second link {second_link} at {depth:?}");
            assert!(std::fs::symlink_metadata(&source).is_err(), "{case}");
            assert!(std::fs::symlink_metadata(&aside).is_err(), "{case}");
            assert_eq!(std::fs::read(&destination).unwrap(), b"linked content");
            assert_eq!(
                std::fs::read(first.join("neighbour.mkv")).unwrap(),
                b"neighbour"
            );
            assert_eq!(std::fs::read_dir(&first).unwrap().count(), 1, "{case}");
        }
    }
}

/// A linked source left at its set-aside name whose destination is gone,
/// or is the same entry under another spelling: it is put back at its own
/// name and nothing is removed. A neighbour is untouched.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_linked_source_left_set_aside_without_a_second_entry_is_put_back_and_kept() {
    for alias in [false, true] {
        for depth in [Depth::Quick, Depth::Full] {
            let temp = tempfile::tempdir().unwrap();
            let folder = temp.path().join("a");
            std::fs::create_dir_all(folder.join("sub")).unwrap();
            let source = folder.join("movie.mkv");
            write_file(&source, b"only copy");
            write_file(&folder.join("neighbour.mkv"), b"neighbour");
            let destination = if alias {
                folder.join("sub").join("..").join("movie.mkv")
            } else {
                temp.path().join("b").join("movie.mkv")
            };
            let aside = crate::disk::aside_path_for(&source);
            std::fs::rename(&source, &aside).unwrap();
            let folders = FolderPairs::default();

            retire_linked_source(&source, &destination, "a/movie.mkv", depth, &folders)
                .await
                .expect_err("one entry is never retired");

            let case = format!("alias {alias} at {depth:?}");
            assert_eq!(std::fs::read(&source).unwrap(), b"only copy", "{case}");
            assert!(std::fs::symlink_metadata(&aside).is_err(), "{case}");
            assert_eq!(
                std::fs::read(folder.join("neighbour.mkv")).unwrap(),
                b"neighbour"
            );
        }
    }
}

/// Two separate files whose numbers do not say one file and whose content
/// differs are both kept, and the cleanup is refused as changed, at both
/// depths. A neighbour is untouched.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_unnumbered_link_pair_with_other_content_keeps_both() {
    for depth in [Depth::Quick, Depth::Full] {
        let temp = tempfile::tempdir().unwrap();
        let (first, second) = (temp.path().join("a"), temp.path().join("b"));
        write_file(&first.join("movie.mkv"), b"source bytes");
        write_file(&second.join("movie.mkv"), b"others bytes");
        write_file(&first.join("neighbour.mkv"), b"neighbour");
        let (source, destination) = (first.join("movie.mkv"), second.join("movie.mkv"));
        let folders = FolderPairs::default();

        let error = retire_unnumbered_link_source(
            &source,
            &renumbered(&read_of(&source).await),
            &destination,
            &renumbered(&read_of(&destination).await),
            "a/movie.mkv",
            depth,
            &folders,
        )
        .await
        .expect_err("other content is never retired");

        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LocationReason::parse),
            Some(crate::LocationReason::SourceDestinationChangedBeforeCleanup),
            "{depth:?}"
        );
        assert_eq!(folders.set_asides(), 0, "{depth:?}");
        assert_eq!(std::fs::read(&source).unwrap(), b"source bytes");
        assert_eq!(std::fs::read(&destination).unwrap(), b"others bytes");
        assert_eq!(
            std::fs::read(first.join("neighbour.mkv")).unwrap(),
            b"neighbour"
        );
    }
}

/// Another spelling of the only entry, in a folder spelled another way, read
/// on a volume whose reads tell neither the files nor the folders apart, is
/// one entry and refused; the file is still there afterwards.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn an_alias_of_the_only_entry_where_the_reads_cannot_tell_is_refused() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("a");
    std::fs::create_dir_all(folder.join("sub")).unwrap();
    let source = folder.join("movie.mkv");
    write_file(&source, b"hello world");
    let alias = folder.join("sub").join("..").join("movie.mkv");
    assert!(!distinct_entries_in(Sameness::CannotTell, &source, &alias).await);
    // A read with no volume and no file number tells the files apart no
    // more than the folders.
    let unnumbered = Mark::from_stored("mark1:f:11:-:-:-:-:-:-").expect("a stored mark");
    assert_eq!(
        regular_file_sameness(&unnumbered, &unnumbered),
        Sameness::CannotTell
    );
    // Reads that do not say one file send the pair to its content.
    assert_eq!(
        shared_inode(
            &source,
            &alias,
            &unnumbered,
            &unnumbered,
            Depth::Quick,
            &FolderPairs::default()
        )
        .await
        .expect("told"),
        SharedInode::Distinct
    );
    stage_same_filesystem_file(&source, &alias, Depth::Quick, &FolderPairs::default())
        .await
        .expect_err("an alias of the only entry is refused");
    assert_eq!(std::fs::read(&source).unwrap(), b"hello world");
}

#[cfg_attr(unit_test_group = "6", test)]
fn a_shared_inode_needs_a_known_link_count_of_two() {
    assert_eq!(shared_inode_decision(true, true), SharedInode::SecondLink);
    assert_eq!(shared_inode_decision(true, false), SharedInode::OneEntry);
    // A read that gave no link count, as a stored mark carries none, is
    // never taken for two names.
    let uncounted = Mark::from_stored("mark1:f:5:-:-:-:u1:7:-").expect("a stored mark");
    assert!(!uncounted.has_other_names());
    assert_eq!(
        shared_inode_decision(true, uncounted.has_other_names()),
        SharedInode::OneEntry
    );
    assert_eq!(shared_inode_decision(false, true), SharedInode::Distinct);
}

/// Mounts that synthesize inodes (CIFS without serverino, mergerfs, rclone)
/// can report one dev/ino for two different files. The disk service does not
/// say one file for reads of other lengths, so the pair falls through to the
/// content comparison instead of a no-copy placement or a refusal.
#[cfg_attr(unit_test_group = "6", test)]
fn a_shared_inode_with_different_lengths_is_compared_by_content() {
    let five = Mark::from_stored("mark1:f:5:-:-:-:u1:7:-").expect("a stored mark");
    let six = Mark::from_stored("mark1:f:6:-:-:-:u1:7:-").expect("a stored mark");
    assert!(five.numbers_say_one_file(&five));
    assert!(!five.numbers_say_one_file(&six));
    assert!(!six.numbers_say_one_file(&five));
    assert_eq!(
        shared_inode_decision(five.numbers_say_one_file(&six), true),
        SharedInode::Distinct
    );
}

/// A catalog holding real media rows, so "is another row already at this
/// path" is answered from the rows the reconcile has written so far. With
/// `lists_rows` off it answers each question by itself, the way a catalog
/// without a title listing does.
#[derive(Default)]
struct RowCatalog {
    lists_rows: bool,
    rows: Mutex<Vec<(String, String)>>,
    writes: Mutex<Vec<String>>,
    row_reads: Mutex<usize>,
    grouped_writes: Mutex<usize>,
}

impl RowCatalog {
    fn new(lists_rows: bool, rows: &[(&str, &str)]) -> Self {
        Self {
            lists_rows,
            rows: Mutex::new(
                rows.iter()
                    .map(|(id, path)| (id.to_string(), path.to_string()))
                    .collect(),
            ),
            ..Self::default()
        }
    }
}

#[async_trait]
impl RootMoveCatalog for RowCatalog {
    async fn has_other_media_at_path(
        &self,
        _title_id: &str,
        path: &str,
        excluding_id: &str,
    ) -> AppResult<bool> {
        *self.row_reads.lock().unwrap() += 1;
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .any(|(id, row_path)| id != excluding_id && row_path == path))
    }

    async fn media_file_paths_for_title(
        &self,
        _title_id: &str,
    ) -> AppResult<Option<Vec<(String, String)>>> {
        if !self.lists_rows {
            return Ok(None);
        }
        *self.row_reads.lock().unwrap() += 1;
        Ok(Some(self.rows.lock().unwrap().clone()))
    }

    async fn title_placement(&self, _title_id: &str) -> AppResult<Option<TitlePlacementSnapshot>> {
        Ok(None)
    }

    async fn set_media_file_path(&self, media_file_id: &str, stored_path: &str) -> AppResult<()> {
        for (id, path) in self.rows.lock().unwrap().iter_mut() {
            if id == media_file_id {
                *path = stored_path.to_string();
            }
        }
        self.writes
            .lock()
            .unwrap()
            .push(format!("media:{media_file_id}={stored_path}"));
        Ok(())
    }

    async fn set_media_file_paths(&self, paths: &[(String, String)]) -> AppResult<()> {
        *self.grouped_writes.lock().unwrap() += 1;
        for (media_file_id, stored_path) in paths {
            self.set_media_file_path(media_file_id, stored_path).await?;
        }
        Ok(())
    }

    async fn delete_media_file(&self, media_file_id: &str) -> AppResult<()> {
        self.rows
            .lock()
            .unwrap()
            .retain(|(id, _)| id != media_file_id);
        self.writes
            .lock()
            .unwrap()
            .push(format!("delete-media:{media_file_id}"));
        Ok(())
    }

    async fn set_title_folder_path(&self, title_id: &str, stored_path: &str) -> AppResult<()> {
        self.writes
            .lock()
            .unwrap()
            .push(format!("folder:{title_id}={stored_path}"));
        Ok(())
    }

    async fn check_title_folder_path(&self, _title_id: &str, _stored_path: &str) -> AppResult<()> {
        Ok(())
    }

    async fn set_title_root(&self, title_id: &str, root_folder_id: &str) -> AppResult<()> {
        self.writes
            .lock()
            .unwrap()
            .push(format!("root:{title_id}={root_folder_id}"));
        Ok(())
    }

    async fn set_title_library_and_root(
        &self,
        title_id: &str,
        library_id: &str,
        root_folder_id: &str,
        _converted_facet: Option<&scryer_domain::MediaFacet>,
        _drop_tag_prefixes: &[String],
    ) -> AppResult<()> {
        self.writes
            .lock()
            .unwrap()
            .push(format!("library:{title_id}={library_id}/{root_folder_id}"));
        Ok(())
    }
}

/// Reconciling a title judges each identical copy against the catalog as the
/// writes before it left it, and writes the same rows in the same order
/// whether the catalog answers from one listing of the title or one question
/// at a time.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn reconcile_writes_the_same_rows_from_one_listing_as_from_per_file_reads() {
    use crate::location::resolution::{FileResolution, ResolutionDisposition, file_version};

    async fn run(lists_rows: bool) -> (Vec<String>, Vec<(String, String)>, usize, usize) {
        let temp = tempfile::tempdir().unwrap();
        let source_root = temp.path().join("a");
        let destination_root = temp.path().join("b");
        let mut plan = single_title_plan(&source_root, &destination_root, "unused.mkv", 4);
        let source_folder = source_root.join("Movie");
        let destination_folder = destination_root.join("Movie");
        let stored = |path: PathBuf| path_to_stored_string(&path);
        let occupied = stored(destination_folder.join("occupied.mkv"));
        let shared = stored(destination_folder.join("shared.mkv"));
        // (media file, source name, resolved destination, disposition)
        let p2 = stored(source_folder.join("two.mkv"));
        let specs: Vec<(&str, String, String, ResolutionDisposition)> = vec![
            (
                "mf-1",
                stored(source_folder.join("one.mkv")),
                stored(destination_folder.join("one.mkv")),
                ResolutionDisposition::Placed,
            ),
            // Another row already sits at this destination: the copy goes.
            (
                "mf-2",
                p2.clone(),
                occupied.clone(),
                ResolutionDisposition::Identical,
            ),
            // Nothing sits here yet: the row is repointed.
            (
                "mf-3",
                stored(source_folder.join("three.mkv")),
                shared.clone(),
                ResolutionDisposition::Identical,
            ),
            // The row before it now sits here: this copy goes.
            (
                "mf-4",
                stored(source_folder.join("four.mkv")),
                shared.clone(),
                ResolutionDisposition::Identical,
            ),
            // Only the removed row sat here: the row is repointed.
            (
                "mf-5",
                stored(source_folder.join("five.mkv")),
                p2.clone(),
                ResolutionDisposition::Identical,
            ),
            (
                "mf-6",
                stored(source_folder.join("six.mkv")),
                stored(destination_folder.join("six.mkv")),
                ResolutionDisposition::Placed,
            ),
        ];
        let store = InMemoryLocationOperationStore::new();
        let mut files = Vec::new();
        for (media_file_id, source, destination, _) in &specs {
            write_file(&stored_path_to_path_buf(source), b"same");
            write_file(&stored_path_to_path_buf(destination), b"same");
            files.push(RootMoveFileExecution {
                media_file_id: Some(media_file_id.to_string()),
                source_path: source.clone(),
                destination_path: destination.clone(),
                size_bytes: 4,
                source_content: None,
            });
        }
        for (_, source, destination, disposition) in &specs {
            store
                .save_file_resolution(&FileResolution {
                    operation_id: "op-1".to_string(),
                    title_id: "title-1".to_string(),
                    source_path: source.clone(),
                    original_destination: destination.clone(),
                    destination_path: destination.clone(),
                    disposition: disposition.clone(),
                    completed: true,
                    source_version: Some(
                        file_version(&stored_path_to_path_buf(source))
                            .await
                            .unwrap(),
                    ),
                    destination_version: Some(
                        file_version(&stored_path_to_path_buf(destination))
                            .await
                            .unwrap(),
                    ),
                    identity_hash: None,
                    warning: None,
                    reason_code: None,
                })
                .await
                .unwrap();
        }
        plan.titles[0].files = files;
        let initial: Vec<(&str, &str)> = std::iter::once(("mf-other", occupied.as_str()))
            .chain(
                specs
                    .iter()
                    .map(|(id, source, _, _)| (*id, source.as_str())),
            )
            .collect();
        let catalog = RowCatalog::new(lists_rows, &initial);
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &store);
        let operation = queued_operation(
            "op-1",
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            VerificationDepth::Full,
        );
        reconciler
            .reconcile_title(&operation, &plan.titles[0].to_planned_title())
            .await
            .expect("reconcile");
        // Paths are relative to each run's own temp directory.
        let root = path_to_stored_string(temp.path());
        let strip = |value: &str| value.replace(&root, "<tmp>");
        let writes = catalog
            .writes
            .lock()
            .unwrap()
            .iter()
            .map(|write| strip(write))
            .collect();
        let rows = catalog
            .rows
            .lock()
            .unwrap()
            .iter()
            .map(|(id, path)| (id.clone(), strip(path)))
            .collect();
        let reads = *catalog.row_reads.lock().unwrap();
        let grouped = *catalog.grouped_writes.lock().unwrap();
        (writes, rows, reads, grouped)
    }

    let (old_writes, old_rows, old_reads, _) = run(false).await;
    let (new_writes, new_rows, new_reads, new_grouped) = run(true).await;
    assert_eq!(new_writes, old_writes);
    assert_eq!(new_rows, old_rows);
    assert!(old_writes.contains(&"delete-media:mf-2".to_string()));
    assert!(old_writes.contains(&"delete-media:mf-4".to_string()));
    // Stored paths keep the platform's own separator.
    let repointed = ["<tmp>", "a", "Movie", "two.mkv"].join(std::path::MAIN_SEPARATOR_STR);
    assert!(
        old_writes
            .iter()
            .any(|write| *write == format!("media:mf-5={repointed}")),
        "{old_writes:?}"
    );
    assert_eq!(old_reads, 4, "one question per identical copy");
    assert_eq!(new_reads, 1, "one listing for the title");
    assert!(new_grouped >= 1, "consecutive path writes go out together");
}

// ── Cleanup after a recorded copy ────────────────────────────────────────────

/// One title whose media files are each copied across filesystems (forced) and
/// proven at `depth`, then recorded the way the runner records them. With
/// `with_row` the copy goes through the resolver, which leaves the completed
/// resolution row holding both files' versions; without it no row exists and
/// cleanup has nothing tying the proof to the files.
async fn copied_files_awaiting_cleanup(
    temp: &Path,
    depth: VerificationDepth,
    with_row: bool,
    names: &[&str],
) -> (
    RootMoveExecutionPlan,
    Arc<InMemoryLocationOperationStore>,
    LocationOperation,
    Vec<VerifiedFile>,
) {
    // Counted from before the copies, on the owner every step here uses.
    crate::disk::Disk::process().count_whole_reads();
    let mut plan = single_title_plan(&temp.join("a"), &temp.join("b"), names[0], 0);
    let template = plan.titles[0].files[0].clone();
    plan.titles[0].files = names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let source = stored_path_to_path_buf(&template.source_path).with_file_name(name);
            let destination =
                stored_path_to_path_buf(&template.destination_path).with_file_name(name);
            RootMoveFileExecution {
                media_file_id: Some(format!("mf-{}", index + 1)),
                source_path: path_to_stored_string(&source),
                destination_path: path_to_stored_string(&destination),
                size_bytes: THREE_SAMPLE_WINDOWS as u64,
                source_content: None,
            }
        })
        .collect();
    for file in &plan.titles[0].files {
        write_pattern_file(&file.source(), THREE_SAMPLE_WINDOWS);
    }
    let store = Arc::new(InMemoryLocationOperationStore::new());
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        depth,
    );
    store.insert_operation(operation.clone());
    let mover = RootMoveFileMover::without_permissions().forcing_copies();
    let mover = if with_row {
        mover.with_resolver(Arc::new(
            crate::location::resolution::ConflictResolver::new(
                store.clone(),
                BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
            ),
        ))
    } else {
        mover
    };
    let work = plan.to_work_plan();
    let mut copies = Vec::new();
    for file in &work.titles[0].files {
        let verified = mover
            .move_file(FileMoveRequest {
                operation_id: "op-1",
                title: &work.titles[0],
                file,
                depth,
                progress: &crate::location::verify::CopyProgress::none(),
            })
            .await
            .expect("copy");
        assert!(verified.permits_source_removal());
        assert!(verified.hashes.is_some(), "a copy streams its hashes");
        copies.push(verified);
    }
    (plan, store, operation, copies)
}

async fn record_copy(
    store: &InMemoryLocationOperationStore,
    verified: &VerifiedFile,
    media_file_id: &str,
    outcome: crate::location::model::FileVerificationOutcome,
) {
    store
        .record_location_file_verification(&crate::location::model::FileVerificationRecord {
            operation_id: "op-1".into(),
            title_id: "title-1".into(),
            media_file_id: Some(media_file_id.into()),
            source_path: path_to_stored_string(&verified.source_path),
            destination_path: path_to_stored_string(&verified.destination_path),
            hashes: verified.hashes.clone(),
            depth: verified.depth,
            outcome,
            detail: None,
            verified_at: chrono::Utc::now(),
            content_matched: false,
        })
        .await
        .unwrap();
}

fn whole_reads(path: &Path) -> usize {
    crate::disk::Disk::process().whole_reads_of(path)
}

/// Rewrites one byte in the unsampled middle: the length stays, the version
/// moves, and only a whole-file read could see the content change.
fn rewrite_middle(path: &Path) {
    let mut bytes = std::fs::read(path).unwrap();
    let middle = crate::fs_integrity::IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 17;
    bytes[middle] ^= 0xff;
    std::fs::write(path, bytes).unwrap();
}

/// A copy proven at copy time, with a resolution row recording both files'
/// versions, is cleaned up on the version check and a comparison of the two
/// files at the operation's depth: at quick depth both are sampled, and at
/// full depth the hashes the copy streamed and read back answer, so neither
/// file is read end to end at either depth. The source is removed.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn cleanup_after_a_recorded_copy_compares_both_files_at_the_operations_depth() {
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        let temp = tempfile::tempdir().unwrap();
        let (plan, store, operation, copies) =
            copied_files_awaiting_cleanup(temp.path(), depth, true, &["Emberfall.mkv"]).await;
        record_copy(
            &store,
            &copies[0],
            "mf-1",
            crate::location::model::FileVerificationOutcome::Verified,
        )
        .await;
        let file = plan.titles[0].files[0].clone();
        let row = store.file_resolutions("op-1", "title-1").await.unwrap();
        assert_eq!(row.len(), 1);
        assert!(row[0].completed);
        assert!(row[0].source_version.is_some() && row[0].destination_version.is_some());
        let (source_reads, destination_reads) = (
            whole_reads(&file.source()),
            whole_reads(&file.destination()),
        );

        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
        reconciler
            .clean_up_title(&operation, &plan.titles[0].to_planned_title())
            .await
            .expect("cleanup");

        assert_eq!(
            whole_reads(&file.source()) - source_reads,
            0,
            "{depth:?}: the source is not read whole again"
        );
        assert_eq!(
            whole_reads(&file.destination()) - destination_reads,
            0,
            "{depth:?}: the destination is not read whole again"
        );
        assert!(!file.source().exists(), "{depth:?}: the source is removed");
        assert_eq!(
            std::fs::read(file.destination()).unwrap().len(),
            THREE_SAMPLE_WINDOWS
        );
    }
}

/// Without a resolution row, cleanup compares the two files at the recorded
/// depth, and that comparison is what decides. At full depth the copy's
/// hashes answer for a file that has not moved, so neither is read whole; a
/// change in the unsampled middle of the source moves its mark, so the source
/// alone is read again, and the change keeps it. At
/// quick depth neither is read whole, and such a change is beyond the quick
/// check: the cleanup goes ahead, as a quick copy proof would have.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn cleanup_without_a_resolution_row_compares_both_files_at_the_recorded_depth() {
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        for changed in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let (plan, store, operation, copies) =
                copied_files_awaiting_cleanup(temp.path(), depth, false, &["Cinderwake.mkv"]).await;
            record_copy(
                &store,
                &copies[0],
                "mf-1",
                crate::location::model::FileVerificationOutcome::Verified,
            )
            .await;
            assert!(
                store
                    .file_resolutions("op-1", "title-1")
                    .await
                    .unwrap()
                    .is_empty()
            );
            let file = plan.titles[0].files[0].clone();
            if changed {
                rewrite_middle(&file.source());
            }
            let (source_reads, destination_reads) = (
                whole_reads(&file.source()),
                whole_reads(&file.destination()),
            );

            let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
            let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
            let result = reconciler
                .clean_up_title(&operation, &plan.titles[0].to_planned_title())
                .await;

            let whole = usize::from(changed && depth == VerificationDepth::Full);
            assert_eq!(
                whole_reads(&file.source()) - source_reads,
                whole,
                "{depth:?} changed={changed}: the source is read whole only once it moved, at full depth"
            );
            assert_eq!(
                whole_reads(&file.destination()) - destination_reads,
                0,
                "{depth:?} changed={changed}: the destination is not read whole again"
            );
            if changed && depth == VerificationDepth::Full {
                let error = result.expect_err("a changed source is kept");
                assert_eq!(
                    error
                        .validation_reason()
                        .and_then(crate::LocationReason::parse),
                    Some(crate::LocationReason::SourceDestinationChangedBeforeCleanup)
                );
                assert!(file.source().exists(), "{depth:?}: the source is preserved");
            } else {
                result.expect("cleanup");
                assert!(!file.source().exists(), "{depth:?}: the source is removed");
            }
        }
    }
}

/// Equal bytes are not two entries. After a recorded copy, a destination that
/// has become the source's own entry under another spelling (its folder now a
/// link to the source's folder) checks as the same content, and removing the
/// source would remove the only copy. A destination that has become a second
/// name of the source's file is one file too. Either way the file is done
/// with nothing removed.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn cleanup_after_a_copy_keeps_a_source_its_destination_names_under_another_spelling() {
    for alias in ["folder_link", "hard_link"] {
        let temp = tempfile::tempdir().unwrap();
        let (plan, store, operation, copies) = copied_files_awaiting_cleanup(
            temp.path(),
            VerificationDepth::Full,
            false,
            &["Hollowmere.mkv"],
        )
        .await;
        record_copy(
            &store,
            &copies[0],
            "mf-1",
            crate::location::model::FileVerificationOutcome::Verified,
        )
        .await;
        let file = plan.titles[0].files[0].clone();
        let (source, destination) = (file.source(), file.destination());
        let source_bytes = std::fs::read(&source).unwrap();
        match alias {
            "folder_link" => {
                let folder = destination.parent().unwrap();
                std::fs::remove_dir_all(folder).unwrap();
                std::os::unix::fs::symlink(source.parent().unwrap(), folder).unwrap();
            }
            _ => {
                std::fs::remove_file(&destination).unwrap();
                std::fs::hard_link(&source, &destination).unwrap();
            }
        }

        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
        reconciler
            .clean_up_title(&operation, &plan.titles[0].to_planned_title())
            .await
            .unwrap_or_else(|error| panic!("{alias}: one file is done: {error:?}"));

        assert_eq!(std::fs::read(&source).unwrap(), source_bytes, "{alias}");
        assert_eq!(
            std::fs::read(&destination).unwrap(),
            source_bytes,
            "{alias}"
        );
    }
}

/// A cleanup interrupted after it set the source aside leaves the source's
/// name empty. Resumed, it puts the file back before it reads the source:
/// a separate copy is then cleaned up as usual; a pair that was one entry
/// (the destination's folder a link to the source's) has its destination's
/// name filled again and is done with nothing removed. A set-aside file that
/// cannot go back is kept where it is, and the cleanup is blocked naming it.
/// With a resolution row the file is put back the same way and ends the same
/// way: the rename moved only its change time, which the row's proof does
/// not compare in the pass that put the file back.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_resumed_cleanup_puts_back_a_source_it_had_set_aside() {
    use std::os::unix::fs::PermissionsExt;
    for (case, with_row) in [
        ("separate", false),
        ("one_entry", false),
        ("cannot_go_back", false),
        ("separate", true),
        ("one_entry", true),
        ("cannot_go_back", true),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let (plan, store, operation, copies) = copied_files_awaiting_cleanup(
            temp.path(),
            VerificationDepth::Full,
            with_row,
            &["Larkspire.mkv"],
        )
        .await;
        record_copy(
            &store,
            &copies[0],
            "mf-1",
            crate::location::model::FileVerificationOutcome::Verified,
        )
        .await;
        let file = plan.titles[0].files[0].clone();
        let (source, destination) = (file.source(), file.destination());
        let source_bytes = std::fs::read(&source).unwrap();
        if case == "one_entry" {
            let folder = destination.parent().unwrap();
            std::fs::remove_dir_all(folder).unwrap();
            std::os::unix::fs::symlink(source.parent().unwrap(), folder).unwrap();
            if with_row {
                // A row written while the two names were one entry: the copy
                // it recorded is gone with the folder the link replaced, so
                // both versions are those of the one file.
                let mut row = store
                    .file_resolutions("op-1", "title-1")
                    .await
                    .unwrap()
                    .remove(0);
                for (version, path) in [
                    (&mut row.source_version, &source),
                    (&mut row.destination_version, &destination),
                ] {
                    *version = Some(
                        crate::location::resolution::file_version(path)
                            .await
                            .unwrap(),
                    );
                }
                store.save_file_resolution(&row).await.unwrap();
            }
        }
        let aside = crate::disk::aside_path_for(&source);
        std::fs::rename(&source, &aside).unwrap();
        let folder = source.parent().unwrap().to_path_buf();
        if case == "cannot_go_back" {
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
        }

        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
        let result = reconciler
            .clean_up_title(&operation, &plan.titles[0].to_planned_title())
            .await;
        if case == "cannot_go_back" {
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        match case {
            "separate" => {
                // The rename out and back moves only the source's change
                // time, so a row's recorded version still fits it.
                result.unwrap_or_else(|error| panic!("{case} {with_row}: cleanup: {error:?}"));
                assert!(
                    !source.exists(),
                    "{case} {with_row}: the put-back source is removed"
                );
                assert!(!aside.exists(), "{case}");
                assert_eq!(std::fs::read(&destination).unwrap(), source_bytes);
            }
            "one_entry" => {
                result.unwrap_or_else(|error| {
                    panic!("{case} {with_row}: one entry is done with nothing removed: {error:?}")
                });
                assert!(!aside.exists(), "{case} {with_row}");
                assert_eq!(
                    std::fs::read(&source).unwrap(),
                    source_bytes,
                    "{case} {with_row}: the file is back at its name"
                );
                assert_eq!(
                    std::fs::read(&destination).unwrap(),
                    source_bytes,
                    "{case}: the destination's name holds the file again"
                );
            }
            _ => {
                let error = result.expect_err("a set-aside file that cannot go back blocks");
                assert_eq!(
                    error.reason().and_then(crate::LocationReason::parse),
                    Some(crate::LocationReason::SetAsideSourceNotPutBack),
                    "{case}: {error:?}"
                );
                assert_eq!(
                    error.refusal_facts(),
                    &[crate::RefusalFact {
                        key: crate::error_reasons::location::LEFT_BEHIND_PATH_FACT,
                        value: crate::RefusalFactValue::Text(aside.display().to_string()),
                    }]
                );
                assert!(!source.exists(), "{case}");
                assert_eq!(
                    std::fs::read(&aside).unwrap(),
                    source_bytes,
                    "{case}: the set-aside file is kept"
                );
            }
        }
    }
}

/// Outside a pass that put the source back, a row's versions are held whole.
/// A same-length rewrite in the middle of the source, or of the destination,
/// with its modification time set back to the recorded one leaves only the
/// change time moved: that keeps the source, at either depth, although the
/// quick comparison would not have sampled the rewrite.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_rewrite_with_its_modification_time_restored_keeps_the_source() {
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        for changed in ["source", "destination"] {
            let case = format!("{depth:?}/{changed}");
            let temp = tempfile::tempdir().unwrap();
            let (plan, store, operation, copies) =
                copied_files_awaiting_cleanup(temp.path(), depth, true, &["Thornmere.mkv"]).await;
            record_copy(
                &store,
                &copies[0],
                "mf-1",
                crate::location::model::FileVerificationOutcome::Verified,
            )
            .await;
            let file = plan.titles[0].files[0].clone();
            let original = std::fs::read(file.source()).unwrap();
            let path = match changed {
                "source" => file.source(),
                _ => file.destination(),
            };
            let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
            rewrite_middle(&path);
            std::fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(modified)
                .unwrap();
            let row = store
                .file_resolutions("op-1", "title-1")
                .await
                .unwrap()
                .remove(0);
            assert!(
                row.proof_is_current(VerificationDepth::Quick).await,
                "{case}: only the change time moved"
            );
            assert!(
                !row.proof_is_unchanged(VerificationDepth::Quick).await,
                "{case}"
            );

            let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
            let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
            let error = reconciler
                .clean_up_title(&operation, &plan.titles[0].to_planned_title())
                .await
                .expect_err("a rewrite with its modification time restored keeps the source");

            assert_eq!(
                error
                    .validation_reason()
                    .and_then(crate::LocationReason::parse),
                Some(crate::LocationReason::FileChangedBeforeSourceCleanup),
                "{case}"
            );
            assert!(file.source().exists(), "{case}: source preserved");
            if changed == "destination" {
                assert_eq!(std::fs::read(file.source()).unwrap(), original, "{case}");
            }
        }
    }
}

/// With a recorded proof, a source or destination that changed after the copy
/// keeps the source, through the version check, without reading either file
/// whole. A change the versions cannot see (a row re-stamped to the changed
/// file's version) still meets the comparison at the operation's depth, which
/// keeps the source too.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_changed_copy_keeps_the_source_at_cleanup_with_a_recorded_proof() {
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        for changed in ["source", "destination", "destination_restamped"] {
            let temp = tempfile::tempdir().unwrap();
            let (plan, store, operation, copies) =
                copied_files_awaiting_cleanup(temp.path(), depth, true, &["Ashgrove.mkv"]).await;
            record_copy(
                &store,
                &copies[0],
                "mf-1",
                crate::location::model::FileVerificationOutcome::Verified,
            )
            .await;
            let file = plan.titles[0].files[0].clone();
            let original = std::fs::read(file.source()).unwrap();
            let expected_reason = match changed {
                "source" => {
                    rewrite_middle(&file.source());
                    crate::LocationReason::FileChangedBeforeSourceCleanup
                }
                "destination" => {
                    rewrite_middle(&file.destination());
                    crate::LocationReason::FileChangedBeforeSourceCleanup
                }
                _ => {
                    // Inside the sampled head, then the row re-stamped with
                    // the rewritten destination's version, as a filesystem
                    // whose version cannot see the rewrite would have left it.
                    let mut bytes = std::fs::read(file.destination()).unwrap();
                    bytes[7] ^= 0xff;
                    std::fs::write(file.destination(), bytes).unwrap();
                    let mut row = store
                        .file_resolutions("op-1", "title-1")
                        .await
                        .unwrap()
                        .remove(0);
                    row.destination_version = Some(
                        crate::location::resolution::file_version(&file.destination())
                            .await
                            .unwrap(),
                    );
                    store.save_file_resolution(&row).await.unwrap();
                    assert!(row.proof_is_current(VerificationDepth::Quick).await);
                    crate::LocationReason::SourceDestinationChangedBeforeCleanup
                }
            };
            let (source_reads, destination_reads) = (
                whole_reads(&file.source()),
                whole_reads(&file.destination()),
            );

            let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
            let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
            let error = reconciler
                .clean_up_title(&operation, &plan.titles[0].to_planned_title())
                .await
                .expect_err("a changed copy keeps the source");

            assert_eq!(
                error.validation_reason(),
                Some(expected_reason.code()),
                "{depth:?}/{changed}"
            );
            assert!(
                file.source().exists(),
                "{depth:?}/{changed}: source preserved"
            );
            if changed != "source" {
                assert_eq!(std::fs::read(file.source()).unwrap(), original);
            }
            // A version that moved refuses before anything is read; a
            // rewrite the versions cannot see is read whole at full depth.
            if depth == VerificationDepth::Quick || changed != "destination_restamped" {
                assert_eq!(whole_reads(&file.source()), source_reads);
                assert_eq!(whole_reads(&file.destination()), destination_reads);
            }
        }
    }
}

/// A linked source that took a verified copy is proven by the file it names,
/// at the operation's depth: unchanged, only the link's own name goes and the
/// file it names is kept. A change the depth reads keeps the link: a first
/// byte at either depth, a rewrite in the middle at full depth. A link that
/// names nothing holds no data, so its name goes beside the verified copy, and
/// is kept where that copy changed; a link that now names a folder is refused
/// as a changed source.
///
/// A stored version that carries no file number, as every one does on
/// Windows, keeps and removes the same links. The content proof that settles
/// it runs first, so a change is refused there, under that check's reason.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_linked_source_with_a_copy_is_cleaned_up_by_the_file_it_names() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Behind {
        Unchanged,
        FirstByte,
        Middle,
        Nothing,
        NothingAndCopyChanged,
        Folder,
    }
    let cases = [
        (VerificationDepth::Full, Behind::Unchanged),
        (VerificationDepth::Quick, Behind::Unchanged),
        (VerificationDepth::Full, Behind::FirstByte),
        (VerificationDepth::Quick, Behind::FirstByte),
        (VerificationDepth::Full, Behind::Middle),
        (VerificationDepth::Full, Behind::Nothing),
        (VerificationDepth::Quick, Behind::Nothing),
        (VerificationDepth::Full, Behind::NothingAndCopyChanged),
        (VerificationDepth::Quick, Behind::NothingAndCopyChanged),
        (VerificationDepth::Full, Behind::Folder),
    ];
    // Windows versions never carry a number, so both passes are one there.
    for ((depth, behind), numbered) in cases
        .into_iter()
        .flat_map(|case| [(case, cfg!(unix)), (case, false)])
    {
        let case = format!("{depth:?}/{behind:?}/numbered={numbered}");
        let temp = tempfile::tempdir().unwrap();
        let plan = single_title_plan(
            &temp.path().join("a"),
            &temp.path().join("b"),
            "Emberfall.mkv",
            THREE_SAMPLE_WINDOWS as u64,
        );
        let file = plan.titles[0].files[0].clone();
        let named = temp.path().join("named.mkv");
        write_pattern_file(&named, THREE_SAMPLE_WINDOWS);
        std::fs::create_dir_all(file.source().parent().unwrap()).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&named, file.source()).unwrap();
        #[cfg(windows)]
        if let Err(error) = std::os::windows::fs::symlink_file(&named, file.source()) {
            eprintln!("skipped: this process may not create a symbolic link ({error})");
            return;
        }
        let store = Arc::new(InMemoryLocationOperationStore::new());
        let operation = queued_operation(
            "op-1",
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            depth,
        );
        store.insert_operation(operation.clone());
        let mover = RootMoveFileMover::without_permissions()
            .forcing_copies()
            .with_resolver(Arc::new(
                crate::location::resolution::ConflictResolver::new(
                    store.clone(),
                    BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
                ),
            ));
        let work = plan.to_work_plan();
        let verified = mover
            .move_file(FileMoveRequest {
                operation_id: "op-1",
                title: &work.titles[0],
                file: &work.titles[0].files[0],
                depth,
                progress: &crate::location::verify::CopyProgress::none(),
            })
            .await
            .expect("copy");
        assert!(
            verified.hashes.is_some(),
            "{case}: the linked source took a copy"
        );
        record_copy(
            &store,
            &verified,
            "mf-1",
            crate::location::model::FileVerificationOutcome::Verified,
        )
        .await;
        if cfg!(unix) && !numbered {
            let mut row = store
                .file_resolutions("op-1", "title-1")
                .await
                .unwrap()
                .remove(0);
            let version = row.destination_version.take().expect("a recorded version");
            let rest = version.splitn(3, ':').nth(2).expect("a unix version");
            row.destination_version = Some(format!("0:0:{rest}"));
            store.save_file_resolution(&row).await.unwrap();
        }
        match behind {
            Behind::Unchanged => {}
            // The first byte lies in a sampled window, so the check made at
            // cleanup reads the change through the link at either depth.
            Behind::FirstByte => {
                let mut bytes = std::fs::read(&named).unwrap();
                bytes[0] ^= 0xff;
                std::fs::write(&named, bytes).unwrap();
            }
            // Outside every sampled window, the same length: only a read of
            // the whole file sees it.
            Behind::Middle => rewrite_middle(&named),
            Behind::Nothing => std::fs::remove_file(&named).unwrap(),
            Behind::NothingAndCopyChanged => {
                std::fs::remove_file(&named).unwrap();
                rewrite_middle(&file.destination());
            }
            Behind::Folder => {
                std::fs::remove_file(&named).unwrap();
                std::fs::create_dir(&named).unwrap();
            }
        }

        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
        let result = reconciler
            .clean_up_title(&operation, &plan.titles[0].to_planned_title())
            .await;

        let link = std::fs::symlink_metadata(file.source());
        match behind {
            Behind::Unchanged | Behind::Nothing => {
                result.unwrap_or_else(|error| panic!("{case}: cleanup: {error:?}"));
                assert!(link.is_err(), "{case}: the link's own name is removed");
            }
            Behind::FirstByte | Behind::Middle | Behind::NothingAndCopyChanged | Behind::Folder => {
                let error = result.expect_err(&format!("{case}: the link is kept"));
                let expected = match behind {
                    _ if !numbered || behind == Behind::NothingAndCopyChanged => {
                        crate::LocationReason::FileChangedBeforeSourceCleanup
                    }
                    Behind::Folder => crate::LocationReason::SourceChangedBeforeCleanup,
                    _ => crate::LocationReason::SourceDestinationChangedBeforeCleanup,
                };
                assert_eq!(
                    error
                        .validation_reason()
                        .and_then(crate::LocationReason::parse),
                    Some(expected),
                    "{case}"
                );
                assert!(
                    link.unwrap().file_type().is_symlink(),
                    "{case}: the link is preserved"
                );
            }
        }
        match behind {
            Behind::Nothing | Behind::NothingAndCopyChanged => {
                assert!(std::fs::symlink_metadata(&named).is_err())
            }
            Behind::Folder => assert!(named.is_dir(), "{case}: the folder is kept"),
            _ => assert_eq!(
                std::fs::read(&named).unwrap().len(),
                THREE_SAMPLE_WINDOWS,
                "{case}: the file the link names is never removed"
            ),
        }
        assert_eq!(
            std::fs::read(file.destination()).unwrap().len(),
            THREE_SAMPLE_WINDOWS,
            "{case}: the copy is kept"
        );
    }
}

/// A title that holds a file and a relative link to it, both placed as links
/// of their own by a move on one volume, completes with the resolver
/// recording each: placing one stages the other's file under a new name,
/// which must not read as the link's source having changed.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_link_and_its_target_in_one_title_move_as_links_and_complete() {
    let temp = tempfile::tempdir().unwrap();
    let mut plan = single_title_plan(
        &temp.path().join("a"),
        &temp.path().join("b"),
        "Emberfall.mkv",
        11,
    );
    let mut linked = plan.titles[0].files[0].clone();
    linked.media_file_id = Some("mf-2".to_string());
    linked.source_path = linked
        .source_path
        .replace("Emberfall.mkv", "Emberfall.Extra.mkv");
    linked.destination_path = linked
        .destination_path
        .replace("Emberfall.mkv", "Emberfall.Extra.mkv");
    // The link first, so it is placed before the file it names moves.
    plan.titles[0].files.insert(0, linked);
    let target = plan.titles[0].files[1].clone();
    let link = plan.titles[0].files[0].clone();
    write_file(&target.source(), b"hello world");
    std::os::unix::fs::symlink("Emberfall.mkv", link.source()).unwrap();

    let store = Arc::new(InMemoryLocationOperationStore::new());
    let operation = queued_operation(
        "op-1",
        LocationOperationType::RootMove,
        LocationExecutionMode::MoveWithScryer,
        VerificationDepth::Full,
    );
    store.insert_operation(operation.clone());
    let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
    let mover = RootMoveFileMover::without_permissions().with_resolver(Arc::new(
        crate::location::resolution::ConflictResolver::new(
            store.clone(),
            BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
        ),
    ));
    let work = plan.to_work_plan();
    let admission = RootMoveAdmission::new(&plan, &catalog);
    let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
    let result = LocationOperationRunner::new(&*store, &mover, &admission, &reconciler)
        .run("op-1", &work)
        .await
        .unwrap();
    let title = store.checkpoint("op-1", "title-1");
    assert_eq!(
        result.state,
        LocationOperationState::Completed,
        "title reason {:?}, detail {:?}",
        title.as_ref().and_then(|title| title.reason_code),
        title.as_ref().and_then(|title| title.detail.clone()),
    );
    assert_eq!(std::fs::read(target.destination()).unwrap(), b"hello world");
    assert!(
        std::fs::symlink_metadata(link.destination())
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read(link.destination()).unwrap(), b"hello world");
    assert!(std::fs::symlink_metadata(link.source()).is_err());
    assert!(std::fs::symlink_metadata(target.source()).is_err());
}

/// For unchanged files, cleanup removes and keeps exactly the same sources
/// whether it decides from the recorded proof or from a full re-read: a
/// verified copy's source goes, a copy recorded as a mismatch and a copy with
/// no record keep theirs, and the destinations are untouched either way.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn cleanup_removes_and_keeps_the_same_sources_with_or_without_a_recorded_proof() {
    async fn run(depth: VerificationDepth, with_row: bool) -> (bool, Vec<(String, bool, usize)>) {
        let temp = tempfile::tempdir().unwrap();
        let names = ["Emberfall.mkv", "Cinderwake.mkv", "Ashgrove.mkv"];
        let (plan, store, operation, copies) =
            copied_files_awaiting_cleanup(temp.path(), depth, with_row, &names).await;
        record_copy(
            &store,
            &copies[0],
            "mf-1",
            crate::location::model::FileVerificationOutcome::Verified,
        )
        .await;
        record_copy(
            &store,
            &copies[1],
            "mf-2",
            crate::location::model::FileVerificationOutcome::Mismatch,
        )
        .await;
        let catalog = FakeCatalog::with_title("title-1", placement_for(&plan));
        let reconciler = RootMoveReconciler::new(&plan, &catalog, &*store);
        let ok = reconciler
            .clean_up_title(&operation, &plan.titles[0].to_planned_title())
            .await
            .is_ok();
        let files = plan.titles[0]
            .files
            .iter()
            .map(|file| {
                (
                    file.destination()
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                    file.source().exists(),
                    std::fs::read(file.destination()).unwrap().len(),
                )
            })
            .collect();
        (ok, files)
    }

    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        let old = run(depth, false).await;
        let new = run(depth, true).await;
        assert_eq!(new, old, "{depth:?}");
        assert!(new.0, "{depth:?}: cleanup succeeds");
        assert_eq!(
            new.1,
            vec![
                ("Emberfall.mkv".to_string(), false, THREE_SAMPLE_WINDOWS),
                ("Cinderwake.mkv".to_string(), true, THREE_SAMPLE_WINDOWS),
                ("Ashgrove.mkv".to_string(), true, THREE_SAMPLE_WINDOWS),
            ],
            "{depth:?}"
        );
    }
}

/// At full depth a copy whose streamed hash disagrees with the full hash the
/// catalog already holds for the source, while the source still carries the
/// signature that hash was recorded against, is a mismatch: the source keeps
/// its place, the resolution row is not completed, and the catalog's stored
/// hash is left as it was, so a retry planned from the catalog over the same
/// files is refused the same way. A stored hash that agrees passes, a quick
/// copy is not compared against it, and both persist the streamed hash once.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_full_copy_that_disagrees_with_the_stored_full_hash_keeps_the_source() {
    for (depth, stored_matches, expect_verified) in [
        (VerificationDepth::Full, false, false),
        (VerificationDepth::Full, true, true),
        (VerificationDepth::Quick, false, true),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let mut plan = single_title_plan(
            &temp.path().join("a"),
            &temp.path().join("b"),
            "Emberfall.mkv",
            THREE_SAMPLE_WINDOWS as u64,
        );
        let source = plan.titles[0].files[0].source();
        write_pattern_file(&source, THREE_SAMPLE_WINDOWS);
        let original = std::fs::read(&source).unwrap();
        let actual = crate::location::verify::hash_existing_file(&source)
            .await
            .unwrap();
        let stored_mark =
            crate::disk::Mark::of(&std::fs::symlink_metadata(&source).unwrap()).to_stored();
        let stored_hash = if stored_matches {
            actual.full_blake3.clone()
        } else {
            "0".repeat(actual.full_blake3.len())
        };
        let store = Arc::new(InMemoryLocationOperationStore::new());
        store.insert_operation(queued_operation(
            "op-1",
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
            depth,
        ));
        let catalog = Arc::new(FakeCatalog::with_title("title-1", placement_for(&plan)));
        let hash_writes = |catalog: &FakeCatalog| -> Vec<String> {
            catalog
                .writes()
                .into_iter()
                .filter_map(|write| write.strip_prefix("hashes:mf-1=").map(str::to_string))
                .collect()
        };

        // A refused copy is retried; a passing one is not.
        let attempts = if expect_verified { 1 } else { 2 };
        let mut refusals = Vec::new();
        for attempt in 0..attempts {
            // Each attempt is planned from what the catalog holds now: the
            // last hash persisted for the media file, else the one it had.
            let planned_hash = hash_writes(&catalog)
                .last()
                .cloned()
                .unwrap_or_else(|| stored_hash.clone());
            plan.titles[0].files[0].source_content =
                Some(crate::location::model::KnownSourceContent {
                    full_blake3: planned_hash,
                    size_bytes: THREE_SAMPLE_WINDOWS as u64,
                    crc: None,
                    mark: Some(stored_mark.clone()),
                    media_file_id: None,
                });
            let mover = RootMoveFileMover::without_permissions()
                .forcing_copies()
                .with_catalog(catalog.clone())
                .with_resolver(Arc::new(
                    crate::location::resolution::ConflictResolver::new(
                        store.clone(),
                        BTreeMap::from([("title-1".to_string(), "Movies".to_string())]),
                    ),
                ));
            let work = plan.to_work_plan();
            let verified = mover
                .move_file(FileMoveRequest {
                    operation_id: "op-1",
                    title: &work.titles[0],
                    file: &work.titles[0].files[0],
                    depth,
                    progress: &crate::location::verify::CopyProgress::none(),
                })
                .await
                .expect("copy");

            assert_eq!(
                verified.permits_source_removal(),
                expect_verified,
                "{depth:?}, stored hash matches: {stored_matches}, attempt {attempt}"
            );
            let rows = store.file_resolutions("op-1", "title-1").await.unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].completed, expect_verified);
            assert_eq!(
                std::fs::read(&source).unwrap(),
                original,
                "the copy never touches the source"
            );
            if expect_verified {
                assert_eq!(
                    hash_writes(&catalog),
                    vec![actual.full_blake3.clone()],
                    "{depth:?}: a passing copy persists its streamed hash once"
                );
            } else {
                assert_eq!(
                    verified.outcome,
                    crate::location::model::FileVerificationOutcome::Mismatch
                );
                assert!(
                    hash_writes(&catalog).is_empty(),
                    "attempt {attempt}: a refused copy leaves the stored hash as it was"
                );
                refusals.push(verified.outcome);
            }
        }
        if !expect_verified {
            // Each refusal is a verification mismatch, which the runner
            // reports under the content-mismatch reason code.
            assert_eq!(
                refusals,
                vec![crate::location::model::FileVerificationOutcome::Mismatch; 2],
                "the retry is refused for the same reason"
            );
        }
    }
}

/// A link that did not prove and could not be removed is refused with its
/// own reason and the path it was left at as a fact; a link removed, already
/// gone or left alone stays a source that changed, and no link at all is
/// the copy's to make.
#[cfg_attr(unit_test_group = "6", test)]
fn an_unproven_link_that_could_not_be_removed_names_where_it_was_left() {
    use crate::disk::{Doubt, LinkAfter, Mark, Unproven};
    use crate::error_reasons::location;
    let destination = Path::new("/srv/fixture-media/Fixture Show/Fixture Show - S01E01.mkv");
    let unproven = |after| {
        Some(Unproven {
            doubt: Doubt::OtherFile {
                linked: Mark::on_volume(7),
            },
            after,
        })
    };

    assert!(!unproven_link_answer(destination, None).unwrap());

    let left =
        unproven_link_answer(destination, unproven(LinkAfter::NotRemoved)).expect_err("refused");
    assert_eq!(
        left.validation_reason()
            .and_then(crate::LocationReason::parse),
        Some(crate::LocationReason::UnprovenLinkNotRemoved)
    );
    let AppError::ValidationRefused { facts, .. } = &left else {
        panic!("{left:?}");
    };
    assert_eq!(
        facts,
        &[crate::RefusalFact::new(
            location::LEFT_BEHIND_PATH_FACT,
            path_to_stored_string(destination),
        )]
    );
    assert!(!crate::location::executor::move_error_is_transient(&left));

    // A link that could not be read back and could not be removed is still
    // left at the name, and says so the same way.
    let dir = tempfile::tempdir().unwrap();
    let unread = || {
        crate::disk::Disk::process()
            .list_blocking(&dir.path().join("missing"))
            .expect_err("a missing folder cannot be listed")
    };
    let left_unread = unproven_link_answer(
        destination,
        Some(Unproven {
            doubt: Doubt::Unread(unread()),
            after: LinkAfter::NotRemoved,
        }),
    )
    .expect_err("refused");
    assert_eq!(
        left_unread
            .validation_reason()
            .and_then(crate::LocationReason::parse),
        Some(crate::LocationReason::UnprovenLinkNotRemoved)
    );
    let AppError::ValidationRefused { facts, .. } = &left_unread else {
        panic!("{left_unread:?}");
    };
    assert_eq!(
        facts,
        &[crate::RefusalFact::new(
            location::LEFT_BEHIND_PATH_FACT,
            path_to_stored_string(destination),
        )]
    );
    // When the name did not stay, the failed read is still the answer.
    let cannot_inspect = unproven_link_answer(
        destination,
        Some(Unproven {
            doubt: Doubt::Unread(unread()),
            after: LinkAfter::Removed,
        }),
    )
    .expect_err("refused");
    assert_matches!(
        cannot_inspect,
        AppError::Repository(_),
        "{cannot_inspect:?}"
    );

    for after in [
        LinkAfter::Removed,
        LinkAfter::AlreadyGone,
        LinkAfter::LeftAlone,
    ] {
        let changed = unproven_link_answer(destination, unproven(after)).expect_err("refused");
        assert_eq!(
            changed
                .validation_reason()
                .and_then(crate::LocationReason::parse),
            Some(crate::LocationReason::SourceChangedDuringFilePlacement),
            "{after:?}"
        );
    }
}

/// The removal both a verified copy's cleanup and an identical source's take:
/// one entry reached under a second spelling keeps its only name at either
/// depth, and a redundant source in another folder still goes while its
/// destination stays.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_copied_source_is_removed_only_beside_a_second_entry() {
    for depth in [crate::disk::Depth::Quick, crate::disk::Depth::Full] {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("a");
        std::fs::create_dir_all(folder.join("sub")).unwrap();
        let source = folder.join("movie.mkv");
        write_file(&source, b"only copy");
        let alias = folder.join("sub").join("..").join("movie.mkv");
        let read = read_copied_source(&source).await.unwrap().expect("source");
        let kept = remove_copied_source(&source, &read.mark, &alias, depth).await;
        assert!(!matches!(kept, Ok(true)), "{depth:?}: {kept:?}");
        assert_eq!(std::fs::read(&source).unwrap(), b"only copy", "{depth:?}");

        let other = temp.path().join("b");
        std::fs::create_dir_all(&other).unwrap();
        let destination = other.join("movie.mkv");
        write_file(&destination, b"only copy");
        let read = read_copied_source(&source).await.unwrap().expect("source");
        assert!(
            remove_copied_source(&source, &read.mark, &destination, depth)
                .await
                .unwrap(),
            "{depth:?}"
        );
        assert!(!source.exists(), "{depth:?}");
        assert_eq!(std::fs::read(&destination).unwrap(), b"only copy");
    }
}

/// One folder reached under two spellings, a linked folder here and a
/// case-folded spelling, holds one entry under one name. Where the reads
/// cannot tell the folders apart, the listing cannot show the two names two
/// entries, since the folder lists the name under both spellings.
#[cfg(unix)]
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn one_folder_under_two_spellings_is_never_two_entries_by_listing() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("Folder");
    std::fs::create_dir(&folder).unwrap();
    write_file(&folder.join("movie.mkv"), b"hello world");
    let linked = temp.path().join("linked");
    std::os::unix::fs::symlink(&folder, &linked).unwrap();
    let (source, alias) = (folder.join("movie.mkv"), linked.join("movie.mkv"));
    assert!(!distinct_entries_in(Sameness::CannotTell, &source, &alias).await);
    let folded = temp.path().join("folder").join("movie.mkv");
    assert!(!distinct_entries_in(Sameness::CannotTell, &source, &folded).await);
    assert_eq!(std::fs::read(&source).unwrap(), b"hello world");
}

/// Two names on a network share are told apart by its listing, as on a disk.
#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn two_names_on_a_network_share_are_two_entries_as_listed() {
    let share = scryer_disk::test_support::TestShare::mount();
    share.put_file("a/movie.mkv", b"synthetic");
    share.put_file("a/other.mkv", b"synthetic");
    let source = share.path("a/movie.mkv");
    let listed = |name: &str| {
        let destination = share.path(name);
        let source = source.clone();
        async move {
            crate::test_wait::within_deadline(
                "the listing",
                distinct_entries_in(Sameness::Same, &source, &destination),
            )
            .await
        }
    };
    assert!(listed("a/other.mkv").await);
    assert!(!listed("a/absent.mkv").await);

    share.refuse(
        scryer_disk::test_support::ShareCall::List,
        Some(scryer_disk::test_support::CallRefusal::AccessDenied),
    );
    assert!(
        !listed("a/other.mkv").await,
        "a refused listing shows nothing"
    );
}
