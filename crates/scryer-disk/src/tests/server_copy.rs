//! Copies between two names on one share, made by the share's server; the
//! copies that still stream; how a file on a share is read; and what the
//! disk service says of a share that is not mounted.

use std::io::{Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::test_support::{CallRefusal, LostAnswer, ShareCall, TestShare, standalone};

const MIB: usize = 1024 * 1024;
const SOURCE: &str = "downloads/synthetic.mkv";
const DEST: &str = "library/Synthetic Title/synthetic.mkv";
const STAGED: &str = "library/Synthetic Title/synthetic.mkv.staged";
const NEIGHBOUR: &str = "library/Synthetic Title/neighbour.mkv";
/// The most one read request of the in-memory share carries.
const REQUEST: usize = 64 * 1024;

fn payload() -> Vec<u8> {
    (0..5 * MIB + 321)
        .map(|at| ((at / 7 + at / MIB) % 251) as u8)
        .collect()
}

struct Fixture {
    disk: Disk,
    share: Arc<TestShare>,
    seen: Mark,
}

/// A share holding the source and a neighbour, copied 1 MiB a step.
fn fixture() -> Fixture {
    let disk = standalone();
    let share = Arc::new(TestShare::mount_on(&disk));
    share.put_file(SOURCE, &payload());
    share.put_file(NEIGHBOUR, b"unrelated");
    share.set_copy_step_bytes(MIB as u32);
    let seen = disk
        .fingerprint_blocking(&share.path(SOURCE))
        .expect("source");
    share.reset_calls();
    Fixture { disk, share, seen }
}

impl Fixture {
    fn copy(&self, depth: Depth, watch: &Watch) -> Result<StagedCopied, StagedCopyRefusal> {
        let staged = self.share.path(STAGED);
        let how = StagedCopy {
            staged: &staged,
            seen: &self.seen,
            depth,
            sync_folder: false,
            carry_permissions: false,
            bad_handle_pauses: &[],
            chunk_bytes: MIB,
        };
        self.disk.copy_staged_blocking(
            &self.share.path(SOURCE),
            &self.share.path(DEST),
            &how,
            watch,
        )
    }

    fn prove(&self, copied: &StagedCopied, depth: Depth) -> Proof {
        self.disk.prove_content_blocking(
            &self.share.path(SOURCE),
            &self.share.path(DEST),
            &copied.content,
            depth,
            &Progress::none(),
        )
    }

    fn untouched(&self) {
        assert_eq!(self.share.file_bytes(SOURCE), Some(payload()));
        assert_eq!(
            self.share.file_bytes(NEIGHBOUR).as_deref(),
            Some(&b"unrelated"[..])
        );
    }

    /// The names beside the neighbour in the destination's folder.
    fn beside(&self) -> Vec<String> {
        let mut names = self
            .share
            .names("library/Synthetic Title")
            .expect("the folder");
        names.retain(|name| name != "neighbour.mkv");
        names
    }
}

/// The phases and byte counts a copy reported.
type Reports = Arc<std::sync::Mutex<Vec<(Phase, u64)>>>;

fn recording() -> (Watch, Reports) {
    let reports = Reports::default();
    let kept = Arc::clone(&reports);
    let watch = Watch {
        progress: Progress::to(move |phase, bytes| kept.lock().unwrap().push((phase, bytes))),
        cancel: Cancel::never(),
    };
    (watch, reports)
}

/// At quick depth no byte of the file is written from here, and only the
/// sampled ends of each file are read.
#[test]
fn a_quick_copy_on_one_share_moves_no_bytes_but_the_samples() {
    let fixture = fixture();
    let (watch, reports) = recording();
    let requests = fixture.share.read_requests();

    let copied = fixture.copy(Depth::Quick, &watch).expect("copied");

    assert_eq!(copied.by, CopyCarrier::Server);
    assert!(matches!(copied.content, CopiedContent::Ends(_)));
    assert_eq!(copied.sync, SyncOutcome::Durable);
    assert!(copied.promoted.is_some());
    let proof = fixture.prove(&copied, Depth::Quick);
    assert_eq!(
        (proof.asked, proof.fell_back, proof.verdict),
        (Depth::Quick, false, Verdict::Verified)
    );
    let share = &fixture.share;
    assert_eq!(share.calls(ShareCall::StartCopy), 1);
    assert_eq!(share.calls(ShareCall::CopyStep), 6);
    assert_eq!(share.calls(ShareCall::FinishCopy), 1);
    assert_eq!(share.calls(ShareCall::AbortCopy), 0);
    assert_eq!(share.calls(ShareCall::StartFile), 0);
    assert_eq!(share.calls(ShareCall::WriteBytes), 0);
    // Two windows of each of the two files.
    let requests = (share.read_requests() - requests) as usize;
    assert_eq!(requests, 4 * MIB / REQUEST);

    let reports = reports.lock().unwrap().clone();
    let whole = payload().len() as u64;
    let steps: Vec<u64> = (1..=5).map(|step| step * MIB as u64).collect();
    let expected: Vec<(Phase, u64)> = std::iter::once(0)
        .chain(steps)
        .chain([whole])
        .map(|bytes| (Phase::Copying, bytes))
        .chain([(Phase::Finishing, whole)])
        .collect();
    assert_eq!(reports, expected);
    assert_eq!(share.file_bytes(DEST), Some(payload()));
    assert_eq!(fixture.beside(), ["synthetic.mkv"]);
    fixture.untouched();
}

/// At full depth the source is read whole for its hashes, and the copy is
/// read whole against them.
#[test]
fn a_full_copy_on_one_share_reads_both_files_whole() {
    let fixture = fixture();
    let (watch, reports) = recording();
    fixture.disk.count_whole_reads();
    let copied = fixture.copy(Depth::Full, &watch).expect("copied");
    assert_eq!(copied.by, CopyCarrier::Server);
    let mut whole = ContentHasher::new();
    whole.update(&payload());
    assert_eq!(copied.content.hashes(), Some(&whole.finalize()));

    let proof = fixture.prove(&copied, Depth::Full);
    assert_eq!(
        (proof.asked, proof.fell_back, proof.verdict),
        (Depth::Full, false, Verdict::Verified)
    );
    assert_eq!(
        fixture.disk.whole_reads_of(&fixture.share.path(DEST)),
        1,
        "the copy is read back whole"
    );
    assert_eq!(fixture.share.calls(ShareCall::WriteBytes), 0);
    let reports = reports.lock().unwrap();
    assert!(reports.windows(2).all(|pair| pair[0].1 <= pair[1].1));
}

/// A damaged copy of a sampled part is refused at quick depth, and ends
/// alone never pass for a full proof.
#[test]
fn the_ends_prove_a_copy_at_quick_depth_and_say_so_at_full() {
    let fixture = fixture();
    let copied = fixture
        .copy(Depth::Quick, &Watch::nobody())
        .expect("copied");
    let full = fixture.prove(&copied, Depth::Full);
    assert_eq!(
        (full.asked, full.fell_back, full.verdict),
        (Depth::Full, true, Verdict::Verified)
    );
    assert!(full.detail.is_some());

    fixture.share.append(DEST, b"!");
    assert_eq!(
        fixture.prove(&copied, Depth::Quick).verdict,
        Verdict::Mismatch
    );
}

#[test]
fn an_empty_file_is_copied_by_the_server() {
    let mut fixture = fixture();
    fixture.share.put_file("downloads/empty.nfo", b"");
    let (source, dest) = (
        fixture.share.path("downloads/empty.nfo"),
        fixture.share.path("library/empty.nfo"),
    );
    fixture.seen = fixture.disk.fingerprint_blocking(&source).expect("source");
    let staged = fixture.share.path("library/empty.nfo.staged");
    let how = StagedCopy {
        staged: &staged,
        seen: &fixture.seen,
        depth: Depth::Quick,
        sync_folder: false,
        carry_permissions: false,
        bad_handle_pauses: &[],
        chunk_bytes: MIB,
    };
    let copied = fixture
        .disk
        .copy_staged_blocking(&source, &dest, &how, &Watch::nobody())
        .expect("copied");
    assert_eq!(copied.by, CopyCarrier::Server);
    assert_eq!(
        fixture.share.file_bytes("library/empty.nfo").as_deref(),
        Some(&b""[..])
    );
    assert_eq!(fixture.share.calls(ShareCall::CopyStep), 0);
}

#[test]
fn a_file_at_the_destination_is_never_replaced() {
    let fixture = fixture();
    fixture.share.put_file(DEST, b"already here");
    let refusal = fixture
        .copy(Depth::Quick, &Watch::nobody())
        .expect_err("the name is taken");
    assert_eq!(refusal.step, StagedStep::Promote);
    assert_eq!(
        fixture.share.file_bytes(DEST).as_deref(),
        Some(&b"already here"[..])
    );
    assert_eq!(fixture.beside(), ["synthetic.mkv"]);
    fixture.untouched();
}

/// A cancel is seen between two steps: the server removes the part-written
/// file by its handle.
#[test]
fn a_cancel_between_steps_gives_the_copy_up_and_leaves_nothing() {
    let fixture = fixture();
    let share = Arc::clone(&fixture.share);
    let watch = Watch {
        progress: Progress::none(),
        cancel: Cancel::when(move || share.calls(ShareCall::CopyStep) == 2),
    };
    let refusal = fixture.copy(Depth::Quick, &watch).expect_err("cancelled");
    assert!(matches!(refusal.cause, StagedCause::Cancelled));
    assert_eq!(fixture.share.calls(ShareCall::CopyStep), 2);
    assert_eq!(fixture.share.calls(ShareCall::AbortCopy), 1);
    assert!(fixture.beside().is_empty());
    fixture.untouched();
}

/// What the server said of a copy that was given up is told as it was said.
#[test]
fn an_abort_that_got_no_answer_is_not_told_as_a_removal() {
    let start = |fixture: &Fixture| {
        let mut copy = fixture
            .disk
            .start_server_copy_blocking(&fixture.share.path(SOURCE), &fixture.share.path(STAGED))
            .expect("asked")
            .expect("offered");
        assert_eq!(copy.step().expect("a step"), MIB as u64);
        copy
    };

    let removed = fixture();
    assert!(matches!(
        start(&removed).abort(),
        backend::ServerCopyAborted::Removed
    ));
    assert!(removed.beside().is_empty());

    for when in [LostAnswer::BeforeItRan, LostAnswer::AfterItRan] {
        let lost = fixture();
        let copy = start(&lost);
        lost.share.lose_connection_at(1, when);
        assert!(
            matches!(copy.abort(), backend::ServerCopyAborted::Unconfirmed(_)),
            "{when:?}"
        );
    }
}

#[test]
fn a_step_that_fails_gives_the_copy_up() {
    let fixture = fixture();
    fixture
        .share
        .refuse(ShareCall::CopyStep, Some(CallRefusal::NoRoom));
    let refusal = fixture
        .copy(Depth::Quick, &Watch::nobody())
        .expect_err("no room");
    assert_eq!(refusal.step, StagedStep::Transfer);
    assert!(matches!(
        &refusal.cause,
        StagedCause::Io(error) if error.kind() == io::ErrorKind::StorageFull
    ));
    // Only a server that copies nothing hands the file to the stream.
    assert_eq!(fixture.share.calls(ShareCall::StartFile), 0);
    assert_eq!(fixture.share.calls(ShareCall::AbortCopy), 1);
    assert!(fixture.beside().is_empty());
    fixture.untouched();
}

/// Whatever call loses the connection, before the server ran it or after:
/// the source is as it was, the destination is absent or whole, and nothing
/// else is left but the staged name.
#[test]
fn a_connection_lost_at_any_call_leaves_nothing_half_done() {
    for depth in [Depth::Quick, Depth::Full] {
        let clean = fixture();
        clean.share.reset_calls();
        clean.copy(depth, &Watch::nobody()).expect("copied");
        let calls = clean.share.total_calls() as u32;
        assert!(calls > 8, "{calls}");

        for nth in 1..=calls {
            for when in [LostAnswer::BeforeItRan, LostAnswer::AfterItRan] {
                let fixture = fixture();
                fixture.share.lose_connection_at(nth, when);
                let outcome = fixture.copy(depth, &Watch::nobody());
                let at = format!("{depth:?} call {nth} {when:?}: {outcome:?}");
                fixture.untouched();
                let dest = fixture.share.file_bytes(DEST);
                assert!(dest.is_none() || dest == Some(payload()), "{at}");
                if let Ok(copied) = &outcome {
                    assert!(dest.is_some(), "{at}");
                    let proof = fixture.prove(copied, depth);
                    assert_eq!(proof.verdict, Verdict::Verified, "{at}");
                }
                for name in fixture.beside() {
                    assert!(
                        name == "synthetic.mkv" || name == "synthetic.mkv.staged",
                        "{name} at {at}"
                    );
                }
                // What an attempt left under the staged name is cleared by the
                // next one, which then lands unless the name is already taken.
                if dest.is_none() {
                    fixture.copy(depth, &Watch::nobody()).expect(&at);
                    assert_eq!(fixture.share.file_bytes(DEST), Some(payload()), "{at}");
                    assert_eq!(fixture.beside(), ["synthetic.mkv"], "{at}");
                }
            }
        }
    }
}

/// A server that copies nothing is asked once a connection, and the file is
/// streamed.
#[test]
fn a_server_that_copies_nothing_leaves_the_copy_to_the_stream() {
    let fixture = fixture();
    fixture.share.set_server_copies(false);
    for dest in ["library/one.mkv", "library/two.mkv"] {
        let placed = fixture
            .disk
            .place_watched_blocking(
                &fixture.share.path(SOURCE),
                &fixture.share.path(dest),
                recorded_copy(Depth::Quick),
                &Watch::nobody(),
            )
            .expect("copied");
        let copied = placed.copied.expect("recorded");
        assert_eq!(copied.by, CopyCarrier::Stream);
        assert!(copied.content.hashes().is_some());
        assert_eq!(copied.proof.expect("proven").verdict, Verdict::Verified);
        assert_eq!(fixture.share.file_bytes(dest), Some(payload()));
    }
    assert_eq!(fixture.share.calls(ShareCall::StartCopy), 1);

    // A new connection may be to a server that does.
    fixture.share.set_server_copies(true);
    fixture.share.lose_connection_at(1, LostAnswer::BeforeItRan);
    assert!(
        fixture
            .disk
            .uncached_blocking(&fixture.share.path(SOURCE))
            .is(EntryKind::File),
        "a read is asked again on a new connection"
    );
    let copied = fixture
        .copy(Depth::Quick, &Watch::nobody())
        .expect("copied");
    assert_eq!(copied.by, CopyCarrier::Server);
}

/// A server that says so only at the first step leaves nothing either.
#[test]
fn a_server_that_stops_offering_at_the_first_step_is_streamed_too() {
    let fixture = fixture();
    let share = Arc::clone(&fixture.share);
    let watch = Watch {
        progress: Progress::none(),
        cancel: Cancel::when(move || {
            if share.calls(ShareCall::StartCopy) == 1 && share.calls(ShareCall::CopyStep) == 0 {
                share.set_server_copies(false);
            }
            false
        }),
    };
    let copied = fixture.copy(Depth::Quick, &watch).expect("streamed");
    assert_eq!(copied.by, CopyCarrier::Stream);
    assert_eq!(fixture.share.calls(ShareCall::CopyStep), 1);
    assert_eq!(fixture.share.calls(ShareCall::AbortCopy), 1);
    assert_eq!(fixture.share.file_bytes(DEST), Some(payload()));
    fixture.untouched();
}

/// A source written to while the server copies it is refused, whether the
/// caller keeps a reading of it or not.
#[test]
fn a_source_changed_during_the_copy_is_refused() {
    let growing = |fixture: &Fixture| {
        let share = Arc::clone(&fixture.share);
        let grown = AtomicBool::new(false);
        Watch {
            progress: Progress::to(move |_, bytes| {
                if bytes == 2 * MIB as u64 && !grown.swap(true, Ordering::SeqCst) {
                    share.append(SOURCE, b"more");
                }
            }),
            cancel: Cancel::never(),
        }
    };

    let kept = fixture();
    let refusal = kept
        .copy(Depth::Quick, &growing(&kept))
        .expect_err("changed");
    assert!(
        matches!(refusal.cause, StagedCause::SourceChanged),
        "{refusal:?}"
    );
    assert!(kept.beside().is_empty());

    let unkept = fixture();
    unkept
        .disk
        .place_watched_blocking(
            &unkept.share.path(SOURCE),
            &unkept.share.path(DEST),
            recorded_copy(Depth::Quick),
            &growing(&unkept),
        )
        .expect_err("changed");
    assert!(unkept.beside().is_empty());
}

fn recorded_copy(depth: Depth) -> Placement {
    Placement {
        method: Method::Copy,
        fallback: Fallback::None,
        replace: Replace::Never,
        verify: Verify::Recorded(Evidence {
            depth,
            landing: Landing::Staged,
        }),
        parents: Parents::Create,
    }
}

/// A recorded copy whose caller proves it has the hashes to prove it from.
#[test]
fn an_unproven_copy_by_the_server_still_has_its_hashes() {
    let fixture = fixture();
    let placed = fixture
        .disk
        .place_watched_blocking(
            &fixture.share.path(SOURCE),
            &fixture.share.path(DEST),
            recorded_copy(Depth::Unproven),
            &Watch::nobody(),
        )
        .expect("copied");
    let copied = placed.copied.expect("recorded");
    assert_eq!(copied.by, CopyCarrier::Server);
    assert!(copied.proof.is_none() && copied.content.hashes().is_some());
}

/// The plain copy lands on a share too, with its own checks.
#[test]
fn a_plain_copy_on_one_share_is_the_servers() {
    let fixture = fixture();
    let policy = Placement {
        verify: Verify::Quick,
        ..recorded_copy(Depth::Quick)
    };
    let placed = fixture
        .disk
        .place_watched_blocking(
            &fixture.share.path(SOURCE),
            &fixture.share.path(DEST),
            policy,
            &Watch::nobody(),
        )
        .expect("copied");
    assert_eq!(placed.done, Done::Copied);
    assert_eq!(fixture.share.calls(ShareCall::StartCopy), 1);
    assert_eq!(fixture.share.calls(ShareCall::WriteBytes), 0);
    assert_eq!(fixture.share.file_bytes(DEST), Some(payload()));
    assert_eq!(fixture.beside(), ["synthetic.mkv"]);
    fixture.untouched();
}

#[test]
fn a_copy_between_shares_or_with_the_local_disk_is_streamed() {
    let fixture = fixture();
    let other = TestShare::mount_on(&fixture.disk);
    other.put_folder("library");
    let local = tempfile::tempdir().expect("folder");
    std::fs::write(local.path().join("local.mkv"), payload()).expect("fixture");

    let from_share = fixture.share.path(SOURCE);
    for (source, dest) in [
        (from_share.clone(), other.path("library/across.mkv")),
        (from_share, local.path().join("down.mkv")),
        (local.path().join("local.mkv"), fixture.share.path(DEST)),
    ] {
        let placed = fixture
            .disk
            .place_watched_blocking(&source, &dest, recorded_copy(Depth::Full), &Watch::nobody())
            .expect("copied");
        let copied = placed.copied.expect("recorded");
        assert_eq!(copied.by, CopyCarrier::Stream);
        assert_eq!(copied.proof.expect("proven").verdict, Verdict::Verified);
        assert_eq!(fixture.disk.read_blocking(&dest).expect("read"), payload());
    }
    assert_eq!(fixture.share.calls(ShareCall::StartCopy), 0);
    assert_eq!(other.calls(ShareCall::StartCopy), 0);
}

/// Reads that follow one another are read ahead of, and no byte is asked for
/// twice.
#[test]
fn a_file_read_from_end_to_end_is_asked_for_once() {
    let fixture = fixture();
    let before = fixture.share.read_requests();
    let mut file = fixture
        .disk
        .open_blocking(&fixture.share.path(SOURCE), Open::read())
        .expect("open");
    let mut read = Vec::new();
    let mut piece = vec![0u8; 10_000];
    loop {
        let taken = file.read(&mut piece).expect("read");
        if taken == 0 {
            break;
        }
        read.extend_from_slice(&piece[..taken]);
    }
    assert_eq!(read, payload());
    let requests = (fixture.share.read_requests() - before) as usize;
    // Far fewer than one for each piece, and little more than one for each
    // whole request the file fills.
    let filled = payload().len().div_ceil(REQUEST);
    assert!(
        (filled..filled + 16).contains(&requests),
        "{requests} requests for {filled}"
    );
}

/// Reads that jump about, as a media probe's do, ask for their own bytes and
/// no more. A read as long as the longest request is one request, so a byte
/// read ahead of it would show as a second.
#[test]
fn scattered_reads_ask_for_their_own_bytes_only() {
    let fixture = fixture();
    let expected = payload();
    for len in [5_000, REQUEST] {
        let before = fixture.share.read_requests();
        let mut file = fixture
            .disk
            .open_blocking(&fixture.share.path(SOURCE), Open::read())
            .expect("open");
        let mut piece = vec![0u8; len];
        for nth in 1..=160usize {
            let at = (nth * 1_699_993) % (expected.len() - len);
            file.seek(SeekFrom::Start(at as u64)).expect("seek");
            file.read_exact(&mut piece).expect("read");
            assert_eq!(piece, expected[at..at + len]);
        }
        assert_eq!(fixture.share.read_requests() - before, 160, "{len}");
    }
}

/// Nothing is known of a file on a share that is not mounted, so nothing
/// answers that it is gone.
#[test]
fn a_share_that_is_not_mounted_is_never_a_missing_file() {
    let disk = standalone();
    let mounted = TestShare::mount_on(&disk);
    mounted.put_file("library/synthetic.mkv", b"synthetic");
    let path = mounted.path("library/synthetic.mkv");
    let folder = mounted.path("library");
    assert_eq!(disk.fresh_blocking(&path).exists(), Some(true));
    let root = mounted.root().to_path_buf();
    drop(mounted);
    assert!(!disk.is_network_share_root(&root));

    for reading in [
        disk.uncached_blocking(&path),
        disk.fresh_blocking(&path),
        disk.follow_blocking(&path),
        disk.follow_with_volume_blocking(&path).0,
        disk.fingerprint_blocking(&path).expect_err("no mark"),
        disk.fingerprint_followed_blocking(&path)
            .expect_err("no mark"),
    ] {
        assert_eq!(reading.exists(), None, "{reading:?}");
        assert!(matches!(
            reading,
            PathReading::Unreachable {
                cause: reason::DISK_PATH_UNREACHABLE,
                ..
            }
        ));
    }
    let unreachable = |error: DiskError| assert_eq!(error.reason(), reason::DISK_PATH_UNREACHABLE);
    unreachable(disk.list_blocking(&folder).expect_err("no listing"));
    unreachable(disk.has_entries_blocking(&folder).expect_err("no listing"));
    unreachable(disk.read_blocking(&path).expect_err("no bytes"));
    unreachable(disk.open_blocking(&path, Open::read()).expect_err("closed"));
    unreachable(disk.canonicalize_blocking(&path).expect_err("no path"));
    // A removal that removed nothing is not told as one that had nothing to
    // remove.
    for what in [Remove::File, Remove::EmptyDir, Remove::Tree] {
        unreachable(disk.remove_blocking(&path, what).expect_err("not removed"));
    }
    assert!(matches!(
        disk.visit_folder_unfollowed_blocking(&folder, |_| std::ops::ControlFlow::Continue(())),
        FolderVisit::Failed { .. }
    ));
    assert!(matches!(
        disk.remove_files_in_folder_unfollowed_blocking(&folder, &["synthetic.mkv".into()]),
        FolderFilesRemoval::Failed { .. }
    ));
    assert!(matches!(
        disk.read_link_at_blocking(&path),
        LinkRead::Unreachable(_)
    ));
}
