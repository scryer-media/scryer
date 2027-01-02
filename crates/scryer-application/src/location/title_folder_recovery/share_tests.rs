use super::*;
use crate::disk::test_support::{CallRefusal, ConnectRefusal, LostAnswer, ShareCall, TestShare};

const CONTENT: &[u8] = b"synthetic media";
const SOURCE: &str = "drive/E01.mkv";
const DESTINATION: &str = "library/Example/Season 01/E01.mkv";

/// A share keeps its own permissions; there is nothing to set.
struct NoPermissions;

#[async_trait]
impl PlacedContentPermissions for NoPermissions {
    async fn apply_to_file(&self, _path: &Path) -> AppResult<()> {
        Ok(())
    }

    async fn apply_to_directory(&self, _path: &Path) -> AppResult<()> {
        Ok(())
    }
}

/// A source at a drive's root, a neighbour of it, and a library with another
/// title.
async fn fixture(share: &TestShare) -> RecoveryFile {
    share.put_file(SOURCE, CONTENT);
    share.put_file("drive/other.mkv", b"unrelated");
    share.put_file("library/Neighbor/E01.mkv", b"unrelated");
    planned(share).await.unwrap()
}

async fn planned(share: &TestShare) -> AppResult<RecoveryFile> {
    let source = share.path(SOURCE);
    Ok(RecoveryFile {
        source_version: planned_source_version(&source, CONTENT.len() as u64).await?,
        media: RecoveryMedia {
            id: "media".into(),
            title_id: "title".into(),
            file_path: path_to_stored_string(&source),
            size_bytes: CONTENT.len() as i64,
        },
        destination: path_to_stored_string(share.path(DESTINATION)),
        expected_hash: None,
        matched_by_name_and_size: false,
    })
}

/// The file steps of a recovery, in its order: folders, staging copy, proof,
/// promotion, proof.
async fn recover(file: &RecoveryFile, depth: VerificationDepth) -> AppResult<()> {
    let source = stored_path_to_path_buf(&file.media.file_path);
    let destination = stored_path_to_path_buf(&file.destination);
    if generated_destination_kind(&destination).await?.is_none() {
        let parent = destination.parent().unwrap();
        create_recovery_destination_directories(parent, &NoPermissions).await?;
        let staging = parent.join(format!(
            "{}{}",
            crate::location::title_folder_recovery::RECOVERY_STAGING_PREFIX,
            scryer_domain::Id::new().0
        ));
        crate::location::verify::recorded_copy(
            &Disk::process(),
            &source,
            &staging,
            crate::disk::placement::journaled_staging_copy(),
            &CopyProgress::none(),
        )
        .await?;
        let staged = RecoveryFile {
            destination: path_to_stored_string(&staging),
            ..file.clone()
        };
        prove_file(&staged, CopyProgress::none(), depth).await?;
        inspect_path(parent, false).await?;
        crate::fs_safety::promote_recovery_staged_file(&staging, &destination)
            .await
            .map_err(|error| relay_failure(error.to_string()))?;
    }
    prove_and_apply_recovery_permissions(file, CopyProgress::none(), depth, &NoPermissions)
        .await
        .map(|_| ())
}

fn assert_originals(share: &TestShare) {
    for (below, bytes) in [
        (SOURCE, CONTENT),
        ("drive/other.mkv", b"unrelated".as_slice()),
        ("library/Neighbor/E01.mkv", b"unrelated"),
    ] {
        assert_eq!(share.file_bytes(below).as_deref(), Some(bytes), "{below}");
    }
}

#[tokio::test]
async fn recovery_copies_on_a_share_and_keeps_the_original() {
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        let share = TestShare::mount();
        let file = fixture(&share).await;
        share.reset_calls();
        recover(&file, depth).await.unwrap();
        assert_originals(&share);
        assert_eq!(share.file_bytes(DESTINATION).as_deref(), Some(CONTENT));
        assert_eq!(
            share.names("library/Example/Season 01").unwrap(),
            ["E01.mkv"]
        );
        assert_eq!(share.calls(ShareCall::RemoveFile), 0);
        assert_eq!(share.calls(ShareCall::RemoveFolder), 0);
        // A second run proves what is there and copies nothing.
        share.reset_calls();
        recover(&file, depth).await.unwrap();
        assert_eq!(share.calls(ShareCall::StartFile), 0);
        assert_originals(&share);
    }
}

#[tokio::test]
async fn an_inspection_reads_each_component_below_the_share_once() {
    let share = TestShare::mount();
    fixture(&share).await;
    share.reset_calls();
    inspect_path(&share.path("library/Neighbor/E01.mkv"), false)
        .await
        .unwrap();
    assert_eq!(share.calls(ShareCall::Stat), 3);
    assert_eq!(share.total_calls(), 3);

    // The inspection's own read is the version's, for a planned source.
    share.reset_calls();
    planned(&share).await.unwrap();
    assert_eq!(share.calls(ShareCall::Stat), 2);
    assert_eq!(share.total_calls(), 2);
}

#[tokio::test]
async fn recovery_tells_a_missing_path_on_a_share_from_one_that_gives_no_answer() {
    let share = TestShare::mount();
    fixture(&share).await;
    let gone = share.path("library/Gone/E01.mkv");
    inspect_path(&gone, true).await.unwrap();
    assert_eq!(
        inspect_path(&gone, false).await.unwrap_err().reason(),
        Some(crate::LocationReason::RecoveryPathUnavailable.code())
    );
    assert_eq!(planned_source_version(&gone, 1).await.unwrap(), None);

    for (refusal, code) in [
        (
            CallRefusal::AccessDenied,
            crate::FsSafetyReason::NetworkShareAccessDenied.code(),
        ),
        (
            CallRefusal::TimedOut,
            crate::FsSafetyReason::NetworkShareUnreachable.code(),
        ),
    ] {
        share.refuse(ShareCall::Stat, Some(refusal));
        for allow_missing in [true, false] {
            assert_eq!(
                inspect_path(&gone, allow_missing)
                    .await
                    .unwrap_err()
                    .reason(),
                Some(code)
            );
        }
        assert_eq!(planned(&share).await.unwrap_err().reason(), Some(code));
        share.refuse(ShareCall::Stat, None);
    }
    share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
    assert_eq!(
        planned(&share).await.unwrap_err().reason(),
        Some(crate::FsSafetyReason::NetworkShareUnreachable.code())
    );
    share.refuse_connections(None);

    let absent = Path::new("/smb/fixture-absent.invalid/media/E01.mkv");
    for allow_missing in [true, false] {
        assert_eq!(
            inspect_path(absent, allow_missing)
                .await
                .unwrap_err()
                .reason(),
            Some(crate::FsSafetyReason::NetworkShareNotConnected.code())
        );
    }
    assert_eq!(
        planned_source_version(absent, 1)
            .await
            .unwrap_err()
            .reason(),
        Some(crate::FsSafetyReason::NetworkShareNotConnected.code())
    );
    assert_originals(&share);
}

#[tokio::test]
async fn recovery_is_refused_where_a_share_gives_no_file_numbers() {
    let share = TestShare::mount();
    share.set_file_numbers(false);
    share.put_file(SOURCE, CONTENT);
    assert_eq!(
        planned(&share).await.unwrap_err().reason(),
        Some(crate::LocationReason::RecoveryFileIdentityUnavailable.code())
    );
    assert_eq!(share.file_bytes(SOURCE).as_deref(), Some(CONTENT));
}

#[tokio::test]
async fn recovery_refuses_a_hard_link_and_a_changed_file_on_a_share() {
    let share = TestShare::mount();
    let mut file = fixture(&share).await;
    let linked = share.path("drive/linked.mkv");
    let made = Disk::process()
        .link(&share.path(SOURCE), &linked, crate::disk::Link::Hard)
        .await
        .unwrap();
    assert_eq!(made, crate::disk::LinkOutcome::Linked);
    // Making the second name may change the file's record.
    file.source_version = planned(&share).await.unwrap().source_version;
    file.destination = path_to_stored_string(&linked);
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        assert_eq!(
            recover(&file, depth).await.unwrap_err().reason(),
            Some(crate::LocationReason::RecoveryIndependentCopyRequired.code())
        );
    }

    let occupied = TestShare::mount();
    occupied.put_file(DESTINATION, b"different media");
    let mut other = fixture(&occupied).await;
    for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
        assert_eq!(
            recover(&other, depth).await.unwrap_err().reason(),
            Some(crate::LocationReason::RecoveryDestinationContentMismatch.code())
        );
    }
    other.source_version = file.source_version;
    assert_eq!(
        recover(&other, VerificationDepth::Full)
            .await
            .unwrap_err()
            .reason(),
        Some(crate::LocationReason::RecoverySourceChanged.code())
    );
}

/// A source that is gone is looked for by its recorded hash or its name; the
/// listing says what each entry is, so only the first folder is inspected.
#[tokio::test]
async fn a_missing_source_is_found_in_its_folder_on_a_share() {
    use crate::location::title_folder_recovery::{MissingSourceMatch, locate_hashed_destination};
    let share = TestShare::mount();
    share.put_file(DESTINATION, CONTENT);
    share.put_file("library/Example/notes.txt", b"longer than the media is");
    let folder = share.path("library/Example");
    let size = CONTENT.len() as u64;
    share.reset_calls();
    let named = MissingSourceMatch::Name(std::ffi::OsStr::new("E01.mkv"));
    let found = locate_hashed_destination(&folder, size, named, None).await;
    assert_eq!(found.unwrap(), share.path(DESTINATION));
    assert_eq!(share.calls(ShareCall::Stat), 2);
    assert_eq!(share.calls(ShareCall::List), 2);
    // Each listing is one reply of entries and one that ends it.
    assert_eq!(share.calls(ShareCall::ListMore), 4);
    assert_eq!(share.total_calls(), 8);

    let hash = blake3::hash(CONTENT).to_hex().to_string();
    let hashed = || MissingSourceMatch::FullHash(&hash);
    let found = locate_hashed_destination(&folder, size, hashed(), None).await;
    assert_eq!(found.unwrap(), share.path(DESTINATION));

    share.refuse(ShareCall::List, Some(CallRefusal::AccessDenied));
    let refused = locate_hashed_destination(&folder, size, hashed(), None).await;
    assert_eq!(
        refused.unwrap_err().reason(),
        Some(crate::FsSafetyReason::NetworkShareAccessDenied.code())
    );
}

/// Whichever call loses the connection, every original stays whole, what is
/// under the destination's name is the whole file, and a second run finishes.
#[tokio::test]
async fn recovery_loses_no_file_whichever_answer_a_share_loses() {
    let share = TestShare::mount();
    let file = fixture(&share).await;
    share.reset_calls();
    recover(&file, VerificationDepth::Quick).await.unwrap();
    let calls = u32::try_from(share.total_calls()).unwrap();
    assert!(calls > 0);
    for nth in 1..=calls {
        for when in [LostAnswer::BeforeItRan, LostAnswer::AfterItRan] {
            let share = TestShare::mount();
            let file = fixture(&share).await;
            share.lose_connection_at(nth, when);
            let recovered = recover(&file, VerificationDepth::Quick).await;
            assert_originals(&share);
            match share.file_bytes(DESTINATION) {
                Some(bytes) => assert_eq!(bytes, CONTENT, "{when:?} {nth}"),
                None => assert!(recovered.is_err(), "{when:?} {nth}"),
            }
            recover(&file, VerificationDepth::Full)
                .await
                .unwrap_or_else(|error| panic!("{when:?} {nth}: {error}"));
            assert_eq!(share.file_bytes(DESTINATION).as_deref(), Some(CONTENT));
            assert_originals(&share);
        }
    }
}
