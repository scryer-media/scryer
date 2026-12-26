use super::*;
use crate::location::{
    execution::RootMoveFileMover,
    executor::{PlannedFile, PlannedTitle, TitleOutcomeCounts},
    model::TitleCheckpointPlacement,
    test_support::InMemoryLocationOperationStore,
};
use std::assert_matches;

fn title(source: &Path, destination: &Path, name: &str, size: u64) -> PlannedTitle {
    PlannedTitle {
        title_id: "title".into(),
        sequence: 0,
        classification: None,
        placement: TitleCheckpointPlacement::default(),
        outcomes: TitleOutcomeCounts::default(),
        planned_rename_sources: Default::default(),
        files: vec![PlannedFile {
            media_file_id: Some("media".into()),
            source_path: source.join(name),
            destination_path: destination.join(name),
            size_bytes: size,
            source_content: None,
        }],
    }
}

async fn resolve(
    resolver: &ConflictResolver,
    title: &PlannedTitle,
    index: usize,
) -> AppResult<VerifiedFile> {
    resolver
        .resolve(
            &RootMoveFileMover::without_permissions(),
            FileMoveRequest {
                operation_id: "op",
                title,
                file: &title.files[index],
                depth: VerificationDepth::Quick,
                progress: &CopyProgress::none(),
            },
        )
        .await
}

fn fixture(
    temp: &tempfile::TempDir,
) -> (
    Arc<InMemoryLocationOperationStore>,
    ConflictResolver,
    PlannedTitle,
) {
    let source = temp.path().join("source");
    let destination = temp.path().join("destination");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::create_dir_all(&destination).unwrap();
    let title = title(&source, &destination, "season.nfo", 8);
    let store = Arc::new(InMemoryLocationOperationStore::new());
    let resolver = ConflictResolver::new(
        store.clone(),
        BTreeMap::from([("title".into(), "AnimeTesting".into())]),
    );
    (store, resolver, title)
}

/// A comparison sink that records the highest byte count it was told about
/// and whether it was told anything at all: a pair the quick check settles
/// never reaches the full comparison, so the sink stays silent.
fn counting_progress() -> (
    CopyProgress,
    Arc<std::sync::atomic::AtomicU64>,
    Arc<std::sync::atomic::AtomicBool>,
) {
    let reads = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let count = reads.clone();
    let flag = called.clone();
    let progress = CopyProgress::none().with_comparison_sink(move |bytes, _| {
        flag.store(true, std::sync::atomic::Ordering::Relaxed);
        count.fetch_max(bytes, std::sync::atomic::Ordering::Relaxed);
    });
    (progress, reads, called)
}

#[tokio::test]
async fn different_existing_files_keep_destination_and_reuse_durable_provenance_on_resume() {
    let temp = tempfile::tempdir().unwrap();
    let (store, resolver, title) = fixture(&temp);
    std::fs::write(&title.files[0].source_path, b"incoming").unwrap();
    std::fs::write(&title.files[0].destination_path, b"original").unwrap();
    let first = resolve(&resolver, &title, 0).await.unwrap();
    assert!(first.permits_source_removal());
    assert_eq!(
        first.destination_path.file_name().unwrap(),
        "season (from AnimeTesting).nfo"
    );
    assert_eq!(
        std::fs::read(&title.files[0].destination_path).unwrap(),
        b"original"
    );
    assert_eq!(std::fs::read(&first.destination_path).unwrap(), b"incoming");
    let record = store
        .file_resolutions("op", "title")
        .await
        .unwrap()
        .remove(0);
    assert!(
        record.completed
            && record.warning.is_some()
            && record.proof_is_current(VerificationDepth::Quick).await
    );
    let resumed = ConflictResolver::new(store, resolver.contexts.clone());
    assert_eq!(
        resolve(&resumed, &title, 0).await.unwrap().destination_path,
        first.destination_path
    );
}

/// At quick depth, the user's setting, an occupied destination the quick check
/// cannot tell from the source is the source's copy: it merges as identical
/// with no hash taken and nothing read end to end, and its proof supports
/// dropping the source at quick depth.
#[tokio::test]
async fn identical_existing_content_merges_at_quick_depth_without_a_whole_read() {
    let temp = tempfile::tempdir().unwrap();
    let (store, resolver, title) = fixture(&temp);
    std::fs::write(&title.files[0].source_path, b"incoming").unwrap();
    std::fs::write(&title.files[0].destination_path, b"incoming").unwrap();
    Disk::process().count_whole_reads();
    let proof = resolve(&resolver, &title, 0).await.unwrap();
    assert!(proof.permits_source_removal() && proof.hashes.is_none());
    assert!(proof.content_matched && !proof.is_link());
    assert_eq!(
        proof.depth,
        AppliedVerificationDepth::exact(VerificationDepth::Quick)
    );
    let row = store
        .file_resolutions("op", "title")
        .await
        .unwrap()
        .remove(0);
    assert_eq!(row.disposition, ResolutionDisposition::Identical);
    assert!(row.identity_hash.is_none());
    assert!(
        row.proof_supports_disposal(VerificationDepth::Quick, VersionCheck::Exact)
            .await
            .unwrap()
    );
    for path in [
        &title.files[0].source_path,
        &title.files[0].destination_path,
    ] {
        assert_eq!(Disk::process().whole_reads_of(path), 0, "{path:?}");
    }
    std::fs::remove_file(&title.files[0].source_path).unwrap();
    assert!(
        row.proof_is_current(VerificationDepth::Quick).await,
        "cleanup before a checkpoint is recoverable"
    );
    std::fs::write(&title.files[0].destination_path, b"modified").unwrap();
    assert!(!row.proof_is_current(VerificationDepth::Quick).await);
}

/// A hardlink this operation placed, whose source name its own cleanup has
/// already removed, is proven at quick depth by the retained name holding the
/// recorded version, with nothing read; a recorded hash is still held to. A
/// retained name that is gone or holds other content refuses.
#[cfg(unix)]
#[tokio::test]
async fn a_hardlink_whose_source_name_is_gone_is_proven_by_its_retained_name() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("incoming.srt");
    let destination = temp.path().join("kept.srt");
    std::fs::write(&source, b"subtitle bytes").unwrap();
    std::fs::hard_link(&source, &destination).unwrap();
    let hash = crate::location::verify::hash_existing_file(&destination)
        .await
        .unwrap()
        .full_blake3;
    let row = |identity_hash: Option<String>, version: String| FileResolution {
        operation_id: "op".into(),
        title_id: "title".into(),
        source_path: path_to_stored_string(&source),
        original_destination: path_to_stored_string(&destination),
        destination_path: path_to_stored_string(&destination),
        disposition: ResolutionDisposition::Hardlink,
        completed: true,
        source_version: Some(version.clone()),
        destination_version: Some(version),
        identity_hash,
        warning: None,
        reason_code: None,
    };
    let version = file_version(&destination).await.unwrap();
    std::fs::remove_file(&source).unwrap();
    Disk::process().count_whole_reads();
    let unhashed = row(None, version.clone());
    assert!(
        unhashed
            .proof_supports_disposal(VerificationDepth::Quick, VersionCheck::Exact)
            .await
            .unwrap()
    );
    assert_eq!(Disk::process().whole_reads_of(&destination), 0);
    let hashed = row(Some(hash), version.clone());
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        assert!(
            hashed
                .proof_supports_disposal(depth, VersionCheck::Exact)
                .await
                .unwrap(),
            "{depth:?}"
        );
    }
    let wrong = row(Some("0".repeat(64)), version.clone());
    assert!(
        !wrong
            .proof_supports_disposal(VerificationDepth::Quick, VersionCheck::Exact)
            .await
            .unwrap(),
        "a recorded hash is held to at quick depth"
    );

    std::fs::write(&destination, b"other subtitle bytes").unwrap();
    assert!(
        !unhashed
            .proof_supports_disposal(VerificationDepth::Quick, VersionCheck::Exact)
            .await
            .unwrap(),
        "a retained name holding other content refuses"
    );
    std::fs::remove_file(&destination).unwrap();
    assert!(
        !unhashed
            .proof_supports_disposal(VerificationDepth::Quick, VersionCheck::Exact)
            .await
            .unwrap(),
        "a retained name that is gone refuses"
    );
}

/// Every occupied candidate name is quick-checked in turn (FR-073): the
/// original holds different bytes of the same length (the samples disagree)
/// and the first rename candidate holds a different length, so both are
/// proven different without a full read and the incoming copy lands on the
/// numbered name after them.
#[tokio::test]
async fn occupied_candidate_names_are_quick_checked_without_a_full_read() {
    let temp = tempfile::tempdir().unwrap();
    let (_, resolver, title) = fixture(&temp);
    std::fs::write(&title.files[0].source_path, b"incoming").unwrap();
    std::fs::write(&title.files[0].destination_path, b"original").unwrap();
    let candidate = title.files[0]
        .destination_path
        .with_file_name("season (from AnimeTesting).nfo");
    std::fs::write(&candidate, b"different candidate").unwrap();
    let (progress, _, full_comparison) = counting_progress();
    let proof = resolver
        .resolve(
            &RootMoveFileMover::without_permissions(),
            FileMoveRequest {
                operation_id: "op",
                title: &title,
                file: &title.files[0],
                depth: VerificationDepth::Full,
                progress: &progress,
            },
        )
        .await
        .unwrap();
    assert!(
        !full_comparison.load(std::sync::atomic::Ordering::Relaxed),
        "the quick check settles both occupied names; neither earns a full comparison"
    );
    assert_eq!(
        proof.destination_path.file_name().unwrap(),
        "season (from AnimeTesting) (2).nfo"
    );
    assert!(proof.permits_source_removal());
    assert!(proof.detail.is_some());
    assert_eq!(std::fs::read(&proof.destination_path).unwrap(), b"incoming");
    assert_eq!(std::fs::read(&candidate).unwrap(), b"different candidate");
    assert_eq!(
        std::fs::read(&title.files[0].destination_path).unwrap(),
        b"original"
    );
    assert!(
        title.files[0].source_path.exists(),
        "placement never cleans the source"
    );
}

/// A size difference is proof enough: neither file is read at all.
#[tokio::test]
async fn a_size_difference_is_proven_different_without_reading_either_file() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    std::fs::write(&source, b"incoming").unwrap();
    std::fs::write(&destination, b"original bytes").unwrap();
    let (progress, _, full_comparison) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        None,
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Mismatch);
    assert!(
        proof.hashes.is_none(),
        "nothing was verified against anything"
    );
    assert!(!full_comparison.load(std::sync::atomic::Ordering::Relaxed));
}

/// Same length, different bytes inside the sampled head: the sample settles it
/// and the full comparison never starts.
#[tokio::test]
async fn a_differing_sample_is_proven_different_without_the_full_comparison() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    std::fs::write(&source, b"incoming").unwrap();
    std::fs::write(&destination, b"original").unwrap();
    let (progress, _, full_comparison) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        None,
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Mismatch);
    assert!(proof.hashes.is_none());
    assert!(!full_comparison.load(std::sync::atomic::Ordering::Relaxed));
}

/// A pair the quick check cannot tell apart is read end to end on both sides
/// before it is called identical; the proof carries the full BLAKE3.
#[tokio::test]
async fn a_quick_identical_pair_earns_the_full_comparison_of_both_sides() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    std::fs::write(&source, b"incoming").unwrap();
    std::fs::write(&destination, b"incoming").unwrap();
    let (progress, reads, full_comparison) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        None,
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Verified);
    assert!(full_comparison.load(std::sync::atomic::Ordering::Relaxed));
    assert_eq!(
        reads.load(std::sync::atomic::Ordering::Relaxed),
        16,
        "both sides are read in full"
    );
    let hashes = proof.hashes.expect("the full comparison's hashes");
    assert_eq!(
        hashes.full_blake3,
        blake3::hash(b"incoming").to_hex().to_string()
    );
    assert!(source.exists() && destination.exists());
}

/// The catalog's attested hash for a file and the mark it was stored with, as
/// the plan carries them.
fn known_content_of(path: &Path) -> KnownSourceContent {
    let metadata = std::fs::metadata(path).unwrap();
    KnownSourceContent {
        full_blake3: blake3::hash(&std::fs::read(path).unwrap())
            .to_hex()
            .to_string(),
        size_bytes: metadata.len(),
        crc: None,
        mark: Some(crate::disk::Mark::of(&metadata).to_stored()),
        media_file_id: None,
    }
}

/// The source's bytes were hashed end to end when the catalog recorded them.
/// While the file still fits the mark that hash was stored with, it stands in
/// for a second read:
/// only the destination is read, and the proof carries the full BLAKE3.
#[tokio::test]
async fn a_stored_source_hash_whose_mark_still_fits_reads_only_the_destination() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    std::fs::write(&source, b"incoming").unwrap();
    std::fs::write(&destination, b"incoming").unwrap();
    let known = known_content_of(&source);
    let (progress, reads, full_comparison) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        Some(&known),
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Verified);
    assert!(proof.permits_source_removal());
    assert!(full_comparison.load(std::sync::atomic::Ordering::Relaxed));
    assert_eq!(
        reads.load(std::sync::atomic::Ordering::Relaxed),
        8,
        "only the destination is read"
    );
    let hashes = proof.hashes.expect("the destination's hashes");
    assert_eq!(hashes.full_blake3, known.full_blake3);
    assert!(proof.detail.is_none(), "{:?}", proof.detail);
    assert!(source.exists() && destination.exists());
}

/// A source touched since the catalog hashed it is not the file the stored
/// hash describes: the stored hash is set aside and both sides are read. So is
/// a hash stored without a mark.
#[tokio::test]
async fn a_stored_source_hash_whose_mark_no_longer_fits_falls_back_to_reading_both_sides() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    std::fs::write(&source, b"incoming").unwrap();
    std::fs::write(&destination, b"incoming").unwrap();
    let known = known_content_of(&source);
    std::fs::File::options()
        .write(true)
        .open(&source)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000))
        .unwrap();
    let (progress, reads, _) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        Some(&known),
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Verified);
    assert_eq!(
        reads.load(std::sync::atomic::Ordering::Relaxed),
        16,
        "both sides are read in full"
    );

    let unmarked = KnownSourceContent {
        mark: None,
        ..known_content_of(&source)
    };
    let destination = temp.path().join("c");
    std::fs::write(&destination, b"incoming").unwrap();
    let (progress, reads, _) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        Some(&unmarked),
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Verified);
    assert_eq!(
        reads.load(std::sync::atomic::Ordering::Relaxed),
        16,
        "a hash stored without its mark is read again"
    );
}

/// A stored hash that no longer matches the bytes, with a mark that still fits, calls an identical pair different: the file is renamed in rather than
/// merged, and nothing is removed on the strength of a stale record.
#[tokio::test]
async fn a_stored_source_hash_that_disagrees_with_the_destination_is_a_mismatch() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    std::fs::write(&source, b"incoming").unwrap();
    std::fs::write(&destination, b"incoming").unwrap();
    let mut known = known_content_of(&source);
    known.full_blake3 = blake3::hash(b"something else").to_hex().to_string();
    let (progress, reads, _) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        Some(&known),
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Mismatch);
    assert!(!proof.permits_source_removal());
    assert!(proof.hashes.is_none());
    assert_eq!(reads.load(std::sync::atomic::Ordering::Relaxed), 8);
    assert!(source.exists() && destination.exists());
}

/// The stored hash covers the whole source, so a destination that differs
/// outside the sampled head and tail is still caught — after reading only the
/// destination.
#[tokio::test]
async fn a_stored_source_hash_detects_differences_outside_the_quick_check_samples() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    let mut bytes = vec![17; 12_000_000];
    std::fs::write(&source, &bytes).unwrap();
    bytes[4_000_000] = 19;
    std::fs::write(&destination, bytes).unwrap();
    let known = known_content_of(&source);
    let reads = Arc::new(AtomicU64::new(0));
    let count = reads.clone();
    let progress = CopyProgress::none().with_comparison_sink(move |bytes, total| {
        assert_eq!(total, 12_000_000);
        count.fetch_max(bytes, Ordering::Relaxed);
    });
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        Some(&known),
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Mismatch);
    assert_eq!(reads.load(Ordering::Relaxed), 12_000_000);
    assert!(source.exists() && destination.exists());
}

/// The quick check samples a bounded head and tail; a difference in the
/// middle is invisible to it, and only the full comparison finds it — after
/// reading both files completely.
#[tokio::test]
async fn full_identity_detects_differences_outside_the_quick_check_samples_and_counts_both_reads() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    let mut bytes = vec![17; 12_000_000];
    std::fs::write(&source, &bytes).unwrap();
    bytes[4_000_000] = 19;
    std::fs::write(&destination, bytes).unwrap();
    let reads = Arc::new(AtomicU64::new(0));
    let count = reads.clone();
    let progress = CopyProgress::none().with_comparison_sink(move |bytes, total| {
        assert_eq!(total, 24_000_000);
        count.fetch_max(bytes, Ordering::Relaxed);
    });
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        None,
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Mismatch);
    assert_eq!(reads.load(Ordering::Relaxed), 24_000_000);
    assert!(source.exists() && destination.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn valid_hardlink_resolution_never_reads_content_and_survives_interrupted_cleanup() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let (store, resolver, title) = fixture(&temp);
    std::fs::write(&title.files[0].source_path, b"incoming").unwrap();
    std::fs::hard_link(
        &title.files[0].source_path,
        &title.files[0].destination_path,
    )
    .unwrap();
    std::fs::set_permissions(
        &title.files[0].source_path,
        std::fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    let progress = CopyProgress::none()
        .with_comparison_sink(|_, _| panic!("hardlink attempted content comparison"));
    let proof = resolver
        .resolve(
            &RootMoveFileMover::without_permissions(),
            FileMoveRequest {
                operation_id: "op",
                title: &title,
                file: &title.files[0],
                depth: VerificationDepth::Full,
                progress: &progress,
            },
        )
        .await
        .unwrap();
    assert!(proof.hashes.is_none());
    let row = store
        .file_resolutions("op", "title")
        .await
        .unwrap()
        .remove(0);
    std::fs::remove_file(&title.files[0].source_path).unwrap();
    assert!(row.proof_is_current(VerificationDepth::Quick).await);
    std::fs::set_permissions(
        &title.files[0].destination_path,
        std::fs::Permissions::from_mode(0o600),
    )
    .unwrap();
}

#[tokio::test]
async fn companions_and_nested_trickplay_follow_the_resolved_media_stem() {
    let temp = tempfile::tempdir().unwrap();
    let (_, resolver, mut title) = fixture(&temp);
    title.files[0].source_path.set_file_name("episode.mkv");
    title.files[0].destination_path.set_file_name("episode.mkv");
    std::fs::write(&title.files[0].source_path, b"incoming").unwrap();
    std::fs::write(&title.files[0].destination_path, b"original").unwrap();
    for name in ["episode.en.srt", "episode.trickplay/320/0.jpg"] {
        let source = temp.path().join("source").join(name);
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, b"sidecar").unwrap();
        title.files.push(PlannedFile {
            media_file_id: None,
            source_path: source,
            destination_path: temp.path().join("destination").join(name),
            size_bytes: 7,
            source_content: None,
        });
    }
    resolve(&resolver, &title, 0).await.unwrap();
    let subtitle = resolve(&resolver, &title, 1).await.unwrap();
    let trickplay = resolve(&resolver, &title, 2).await.unwrap();
    assert!(
        subtitle
            .destination_path
            .ends_with("episode (from AnimeTesting).en.srt")
    );
    assert!(
        trickplay
            .destination_path
            .ends_with("episode (from AnimeTesting).trickplay/320/0.jpg")
    );
}

#[tokio::test]
async fn a_companion_uses_the_longest_matching_media_stem() {
    let temp = tempfile::tempdir().unwrap();
    let (_, resolver, mut title) = fixture(&temp);
    let source = temp.path().join("source");
    let destination = temp.path().join("destination");
    title.files[0].source_path = source.join("episode.mkv");
    title.files[0].destination_path = destination.join("episode.mkv");
    for (name, media) in [
        ("episode.part1.mkv", Some("part1")),
        ("episode.part1.en.srt", None),
    ] {
        std::fs::write(source.join(name), b"incoming").unwrap();
        title.files.push(PlannedFile {
            media_file_id: media.map(str::to_string),
            source_path: source.join(name),
            destination_path: destination.join(name),
            size_bytes: 8,
            source_content: None,
        });
    }
    std::fs::write(destination.join("episode.part1.mkv"), b"original").unwrap();
    resolve(&resolver, &title, 1).await.unwrap();
    // The shorter prefix has not run: waiting for it would stall this sibling.
    let companion = tokio::time::timeout(
        crate::test_wait::TEST_WAIT_DEADLINE,
        resolve(&resolver, &title, 2),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(
        companion
            .destination_path
            .ends_with("episode.part1 (from AnimeTesting).en.srt")
    );
}

#[tokio::test]
async fn changing_files_never_produce_a_completed_identity_proof() {
    let temp = tempfile::tempdir().unwrap();
    let (_, resolver, title) = fixture(&temp);
    std::fs::write(&title.files[0].source_path, b"incoming").unwrap();
    std::fs::write(&title.files[0].destination_path, b"incoming").unwrap();
    let path = title.files[0].destination_path.clone();
    let progress = CopyProgress::none().with_comparison_sink(move |bytes, _| {
        if bytes == 0 {
            std::fs::write(&path, b"changing data").unwrap();
        }
    });
    let result = resolver
        .resolve(
            &RootMoveFileMover::without_permissions(),
            FileMoveRequest {
                operation_id: "op",
                title: &title,
                file: &title.files[0],
                depth: VerificationDepth::Full,
                progress: &progress,
            },
        )
        .await;
    // The destination now holds other content, which its full hash proves:
    // the source is placed beside it, never merged into it, and neither file
    // loses its bytes.
    let resolved = result.expect("other content is placed beside the destination");
    assert_ne!(resolved.destination_path, title.files[0].destination_path);
    assert_eq!(
        std::fs::read(&title.files[0].destination_path).unwrap(),
        b"changing data"
    );
    assert!(title.files[0].source_path.exists());
    assert!(
        resolver
            .store
            .file_resolutions("op", "title")
            .await
            .unwrap()
            .iter()
            .all(|row| row.disposition != ResolutionDisposition::Identical
                && row.identity_hash.is_none())
    );
}

/// A placement that loses its storage for the first `failures` attempts, the
/// way a destination mount that went away answers, and then places normally.
struct StorageOutage {
    failures: std::sync::atomic::AtomicU32,
    placement: RootMoveFileMover,
}

impl StorageOutage {
    fn failing(failures: u32) -> Self {
        Self {
            failures: std::sync::atomic::AtomicU32::new(failures),
            placement: RootMoveFileMover::without_permissions(),
        }
    }
}

#[async_trait::async_trait]
impl TitleFileMover for StorageOutage {
    async fn move_file(&self, request: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
        let failed = self
            .failures
            .try_update(
                std::sync::atomic::Ordering::SeqCst,
                std::sync::atomic::Ordering::SeqCst,
                |left| left.checked_sub(1),
            )
            .is_ok();
        if failed {
            return Err(AppError::Repository(
                "failed to create destination directory: Permission denied".into(),
            ));
        }
        self.placement.move_file(request).await
    }
}

async fn resolve_with(
    resolver: &ConflictResolver,
    mover: &dyn TitleFileMover,
    title: &PlannedTitle,
    index: usize,
) -> AppResult<VerifiedFile> {
    resolver
        .resolve(
            mover,
            FileMoveRequest {
                operation_id: "op",
                title,
                file: &title.files[index],
                depth: VerificationDepth::Quick,
                progress: &CopyProgress::none(),
            },
        )
        .await
}

/// Drives `companion` until it has subscribed to its media file's result, then
/// polls it once more: Pending is then a real "still waiting", not a future
/// that simply has not been polled far enough to settle yet.
async fn assert_companion_parked<F>(
    resolver: &ConflictResolver,
    title: &PlannedTitle,
    mut companion: std::pin::Pin<&mut F>,
    message: &str,
) where
    F: std::future::Future<Output = AppResult<VerifiedFile>>,
{
    tokio::select! {
        biased;
        settled = companion.as_mut() => {
            panic!("{message}: settled early (ok = {})", settled.is_ok())
        }
        () = crate::test_wait::wait_until("the companion to wait on its media file", || async {
            resolver.companions_waiting_on("op", &title.title_id, &title.files[0].source_path) > 0
        }) => {}
    }
    assert!(
        futures_util::poll!(tokio::task::unconstrained(companion.as_mut())).is_pending(),
        "{message}"
    );
}

/// A movie with one subtitle, neither of which exists at the destination yet.
fn media_with_subtitle(temp: &tempfile::TempDir) -> (ConflictResolver, PlannedTitle) {
    let (_, resolver, mut title) = fixture(temp);
    let source = temp.path().join("source");
    let destination = temp.path().join("destination");
    title.files[0].source_path = source.join("movie.mkv");
    title.files[0].destination_path = destination.join("movie.mkv");
    std::fs::write(&title.files[0].source_path, b"incoming").unwrap();
    std::fs::write(source.join("movie.en.srt"), b"sidecar").unwrap();
    title.files.push(PlannedFile {
        media_file_id: None,
        source_path: source.join("movie.en.srt"),
        destination_path: destination.join("movie.en.srt"),
        size_bytes: 7,
        source_content: None,
    });
    (resolver, title)
}

/// FR-088: a media file that meets a storage outage is retried once the
/// storage is back, so its failed attempt is not a verdict its companions may
/// settle on. They wait for the attempt that places it and follow it there.
#[tokio::test]
async fn a_transient_media_failure_keeps_its_companions_waiting_for_the_retry() {
    let temp = tempfile::tempdir().unwrap();
    let (resolver, title) = media_with_subtitle(&temp);
    let outage = StorageOutage::failing(1);

    let error = resolve_with(&resolver, &outage, &title, 0)
        .await
        .expect_err("the first attempt meets the outage");
    assert_matches!(
        error,
        AppError::Repository(_)
            | AppError::RepositoryFailure { .. }
            | AppError::RepositoryFailed { .. }
    );

    let companion = resolve_with(&resolver, &outage, &title, 1);
    tokio::pin!(companion);
    assert_companion_parked(
        &resolver,
        &title,
        companion.as_mut(),
        "the subtitle must not settle while its media file is still being retried",
    )
    .await;

    resolve_with(&resolver, &outage, &title, 0)
        .await
        .expect("the retry places the media file");
    let subtitle = tokio::time::timeout(crate::test_wait::TEST_WAIT_DEADLINE, companion)
        .await
        .expect("the placed media file releases its companion")
        .expect("the companion follows the media file");
    assert!(subtitle.destination_path.ends_with("movie.en.srt"));
}

/// The runner giving up on a media file is the verdict: a companion still
/// waiting on it settles with the explanation instead of waiting forever,
/// and its source stays where it was.
#[tokio::test]
async fn an_abandoned_media_file_releases_its_waiting_companions() {
    let temp = tempfile::tempdir().unwrap();
    let (resolver, title) = media_with_subtitle(&temp);
    let outage = StorageOutage::failing(u32::MAX);

    resolve_with(&resolver, &outage, &title, 0)
        .await
        .expect_err("the media file never places");
    let companion = resolve_with(&resolver, &outage, &title, 1);
    tokio::pin!(companion);
    assert_companion_parked(
        &resolver,
        &title,
        companion.as_mut(),
        "the companion must wait while its media file is unplaced",
    )
    .await;

    resolver.media_abandoned("op", &title, &title.files[0], FileAbandonment::GivenUp);
    let error = tokio::time::timeout(crate::test_wait::TEST_WAIT_DEADLINE, companion)
        .await
        .expect("abandoning the media file releases its companion")
        .expect_err("a companion of a media file that never moved does not move");
    assert!(
        error.to_string().contains("could not be transferred"),
        "got {error}"
    );
    assert!(title.files[1].source_path.exists());
}

/// FR-092: a media file handed back on a cancel is not a failed transfer. The
/// companion waiting on it is released as canceled, so the runner reads it as
/// the cancel it is rather than as a title failure, and its source stays put.
#[tokio::test]
async fn a_media_file_canceled_while_waiting_releases_its_companions_as_canceled() {
    let temp = tempfile::tempdir().unwrap();
    let (resolver, title) = media_with_subtitle(&temp);
    let outage = StorageOutage::failing(u32::MAX);

    resolve_with(&resolver, &outage, &title, 0)
        .await
        .expect_err("the media file meets the outage");
    let companion = resolve_with(&resolver, &outage, &title, 1);
    tokio::pin!(companion);
    assert_companion_parked(
        &resolver,
        &title,
        companion.as_mut(),
        "the companion must wait while its media file is unplaced",
    )
    .await;

    resolver.media_abandoned("op", &title, &title.files[0], FileAbandonment::Canceled);
    let error = tokio::time::timeout(crate::test_wait::TEST_WAIT_DEADLINE, companion)
        .await
        .expect("a canceled media file releases its companion")
        .expect_err("a companion of a media file that never moved does not move");
    assert_matches!(error, AppError::Canceled(_), "got {error}");
    assert!(title.files[1].source_path.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn an_existing_second_link_is_a_no_copy_placement() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("a");
    let destination = temp.path().join("b");
    std::fs::write(&source, b"incoming").unwrap();
    std::fs::hard_link(&source, &destination).unwrap();
    let (progress, reads, _) = counting_progress();
    let proof = compare_existing(
        &source,
        &destination,
        &progress,
        None,
        VerificationDepth::Full,
    )
    .await
    .unwrap();
    assert_eq!(proof.outcome, FileVerificationOutcome::Verified);
    assert_eq!(reads.load(std::sync::atomic::Ordering::Relaxed), 0);
}

#[cfg(unix)]
#[tokio::test]
async fn an_alias_of_the_only_entry_is_refused_and_preserved() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("sub")).unwrap();
    let source = temp.path().join("a");
    let alias = temp.path().join("sub").join("..").join("a");
    std::fs::write(&source, b"incoming").unwrap();
    let (progress, _, _) = counting_progress();
    let error = compare_existing(&source, &alias, &progress, None, VerificationDepth::Full)
        .await
        .expect_err("one entry under two spellings is refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::LocationReason::parse),
        Some(crate::LocationReason::SourceDestinationSamePath)
    );
    assert_eq!(std::fs::read(&source).unwrap(), b"incoming");
}

/// `version` as the same file would read with its file number moved, as on a
/// share remounted between the proof and now.
#[cfg(unix)]
fn renumbered(version: &str) -> String {
    let mut fields: Vec<String> = version.split(':').map(str::to_owned).collect();
    let number: u64 = fields[1].parse().unwrap();
    fields[1] = (number + 1).to_string();
    fields.join(":")
}

/// A stored version whose file number moved says nothing: the proof neither
/// fails on it nor holds by it, and the row's content proof at the depth
/// given settles it. Equal bytes hold; other bytes, a source that no longer
/// holds the recorded hash, or a lone name with nothing to compare against
/// do not.
#[cfg(unix)]
#[tokio::test]
async fn a_renumbered_version_is_settled_by_content() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("incoming.mkv");
    let destination = temp.path().join("kept.mkv");
    std::fs::write(&source, b"identical bytes").unwrap();
    std::fs::write(&destination, b"identical bytes").unwrap();
    let hash = crate::location::verify::hash_existing_file(&destination)
        .await
        .unwrap()
        .full_blake3;
    let row = |disposition: ResolutionDisposition, identity_hash: Option<String>| async {
        FileResolution {
            operation_id: "op".into(),
            title_id: "title".into(),
            source_path: path_to_stored_string(&source),
            original_destination: path_to_stored_string(&destination),
            destination_path: path_to_stored_string(&destination),
            disposition,
            completed: true,
            source_version: Some(renumbered(&file_version(&source).await.unwrap())),
            destination_version: Some(renumbered(&file_version(&destination).await.unwrap())),
            identity_hash,
            warning: None,
            reason_code: None,
        }
    };

    let identical = row(ResolutionDisposition::Identical, None).await;
    for check in [VersionCheck::Exact, VersionCheck::SourcePutBack] {
        assert!(
            identical
                .proof_holds_by(check, VerificationDepth::Quick)
                .await,
            "{check:?}"
        );
        assert!(
            identical
                .proof_holds_by(check, VerificationDepth::Full)
                .await,
            "{check:?}"
        );
    }
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        assert!(
            identical
                .proof_supports_disposal(depth, VersionCheck::Exact)
                .await
                .unwrap(),
            "{depth:?}"
        );
    }

    // The source rewritten with other bytes of the same length: at full
    // depth it no longer holds the recorded hash, so it is not disposed of
    // even though the destination still does.
    let hashed = row(ResolutionDisposition::Identical, Some(hash.clone())).await;
    std::fs::write(&source, b"different bytes").unwrap();
    assert!(
        !hashed
            .proof_supports_disposal(VerificationDepth::Full, VersionCheck::Exact)
            .await
            .unwrap()
    );
    assert!(!hashed.proof_is_current(VerificationDepth::Quick).await);
    std::fs::write(&source, b"identical bytes").unwrap();

    // The destination rewritten with other bytes of the same length.
    let identical = row(ResolutionDisposition::Identical, None).await;
    std::fs::write(&destination, b"different bytes").unwrap();
    assert!(!identical.proof_is_current(VerificationDepth::Quick).await);
    assert!(
        !identical
            .proof_supports_disposal(VerificationDepth::Full, VersionCheck::Exact)
            .await
            .unwrap()
    );
    std::fs::write(&destination, b"identical bytes").unwrap();

    // A hardlink whose source name is gone: only the recorded hash can hold
    // the lone name once its number moved.
    let unhashed = row(ResolutionDisposition::Hardlink, None).await;
    let linked = row(ResolutionDisposition::Hardlink, Some(hash)).await;
    std::fs::remove_file(&source).unwrap();
    assert!(!unhashed.proof_is_current(VerificationDepth::Quick).await);
    assert!(linked.proof_is_current(VerificationDepth::Quick).await);
    assert!(
        linked
            .proof_supports_disposal(VerificationDepth::Quick, VersionCheck::Exact)
            .await
            .unwrap()
    );
    assert_eq!(std::fs::read(&destination).unwrap(), b"identical bytes");
}
