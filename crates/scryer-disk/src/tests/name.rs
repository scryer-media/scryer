//! One name read with its cause, and the rename onto a free name, on the
//! local disk and on a share.

use super::*;

fn cause(read: Result<NameRead, PathFault>) -> PathFaultCause {
    read.expect_err("no reading").cause()
}

#[test]
fn a_local_name_reads_with_its_numbers_and_owner() {
    let disk = test_support::standalone();
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("synthetic.mkv");
    std::fs::write(&path, b"synthetic").expect("fixture");

    let file = disk.read_name_blocking(&path).expect("a file");
    assert_eq!((file.kind, file.size), (EntryKind::File, 9));
    assert!(file.modified.is_some() && file.identity.is_some());
    assert_eq!(file.owner.is_some(), cfg!(unix));
    assert_eq!(
        file.mark
            .same_file(&disk.fingerprint_blocking(&path).expect("mark")),
        Sameness::Same
    );
    assert_eq!(
        disk.read_name_blocking(folder.path())
            .expect("a folder")
            .kind,
        EntryKind::Directory
    );
    assert_eq!(
        cause(disk.read_name_blocking(&folder.path().join("absent.mkv"))),
        PathFaultCause::Missing
    );

    #[cfg(unix)]
    {
        let link = folder.path().join("link.mkv");
        std::os::unix::fs::symlink(&path, &link).expect("link");
        let read = disk.read_name_blocking(&link).expect("the link itself");
        assert_eq!(read.kind, EntryKind::Symlink);
    }
}

#[tokio::test]
async fn an_async_read_answers_as_the_blocking_one() {
    let disk = test_support::standalone();
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("synthetic.mkv");
    std::fs::write(&path, b"synthetic").expect("fixture");
    let read = disk.read_name(&path).await.expect("a file");
    assert_eq!((read.kind, read.size), (EntryKind::File, 9));
    assert_eq!(
        cause(disk.read_name(folder.path().join("absent.mkv")).await),
        PathFaultCause::Missing
    );
}

#[test]
fn a_local_rename_takes_a_free_name_and_refuses_an_occupied_one() {
    let disk = test_support::standalone();
    let folder = tempfile::tempdir().expect("folder");
    let at = |name: &str| folder.path().join(name);
    std::fs::write(at("source.mkv"), b"source").expect("fixture");
    std::fs::write(at("taken.mkv"), b"taken").expect("fixture");

    assert_matches!(
        disk.rename_onto_free_name_blocking(&at("source.mkv"), &at("taken.mkv")),
        FreeNameRename::Occupied
    );
    assert_eq!(std::fs::read(at("source.mkv")).expect("source"), b"source");
    assert_eq!(std::fs::read(at("taken.mkv")).expect("taken"), b"taken");

    assert_matches!(
        disk.rename_onto_free_name_blocking(&at("source.mkv"), &at("absent/dest.mkv")),
        FreeNameRename::DestinationFolderMissing
    );
    assert_matches!(
        disk.rename_onto_free_name_blocking(&at("source.mkv"), &at("dest.mkv")),
        FreeNameRename::Moved
    );
    assert!(!at("source.mkv").exists());
    assert_eq!(std::fs::read(at("dest.mkv")).expect("dest"), b"source");
    assert_matches!(
        disk.rename_onto_free_name_blocking(&at("source.mkv"), &at("other.mkv")),
        FreeNameRename::SourceMissing
    );
}

#[test]
fn a_volume_without_the_rename_says_so_and_nothing_else_is_tried() {
    const SOURCE: &str = "/srv/fixture-media/source.mkv";
    const DEST: &str = "/srv/fixture-media/dest.mkv";
    let backend = Arc::new(Scripted::default());
    backend.always_fails("rename_no_replace", io::ErrorKind::Unsupported);
    let disk = Disk::with_seams(backend.clone(), ManualClock::at(at(0)));
    assert_matches!(
        disk.rename_onto_free_name_blocking(Path::new(SOURCE), Path::new(DEST)),
        FreeNameRename::NotOffered
    );
    for operation in ["rename", "rename_claimed", "open", "hard_link"] {
        assert_eq!(backend.calls_of(operation), 0, "{operation}");
    }

    let backend = Arc::new(Scripted::default());
    backend.always_fails("rename_no_replace", io::ErrorKind::CrossesDevices);
    let disk = Disk::with_seams(backend, ManualClock::at(at(0)));
    assert_matches!(
        disk.rename_onto_free_name_blocking(Path::new(SOURCE), Path::new(DEST)),
        FreeNameRename::DifferentVolume
    );
}

#[cfg(feature = "smb")]
mod on_a_share {
    use super::*;
    use crate::test_support::{CallRefusal, ConnectRefusal, LostAnswer, ShareCall, TestShare};

    fn mounted() -> (Disk, TestShare) {
        let disk = test_support::standalone();
        let share = TestShare::mount_on(&disk);
        (disk, share)
    }

    #[test]
    fn a_name_is_read_in_one_call_and_has_no_owner() {
        let (disk, share) = mounted();
        share.put_file("Synthetic Title/synthetic.mkv", b"synthetic");
        assert_eq!(share.total_calls(), 0);

        let path = share.path("Synthetic Title/synthetic.mkv");
        let file = disk.read_name_blocking(&path).expect("a file");
        assert_eq!((share.calls(ShareCall::Stat), share.total_calls()), (1, 1));
        assert_eq!((file.kind, file.size), (EntryKind::File, 9));
        assert_eq!(file.owner, None);
        assert!(file.identity.is_some() && file.mark.names_volume());

        let folder = disk.read_name_blocking(&share.path("Synthetic Title"));
        assert_eq!(folder.expect("a folder").kind, EntryKind::Directory);
        assert_eq!(share.total_calls(), 2);
        assert_eq!(
            cause(disk.read_name_blocking(&share.path("absent.mkv"))),
            PathFaultCause::Missing
        );
        assert_eq!(share.total_calls(), 3);

        share.set_file_numbers(false);
        let file = disk.read_name_blocking(&path).expect("a file");
        assert_eq!((file.identity, file.owner), (None, None));
        assert_eq!(file.size, 9);
        assert!(!file.mark.names_volume());
    }

    /// A numbered record holds for its own file untouched, and for nothing else:
    /// neither a copy of one length and time nor the file once it was written.
    #[test]
    fn a_numbered_record_holds_one_file_untouched() {
        let (disk, share) = mounted();
        share.put_file("synthetic.mkv", b"synthetic");
        share.put_file("copy.mkv", b"synthetic");
        let record = |name: &str| {
            let read = disk.read_name_blocking(&share.path(name)).expect("a file");
            disk.numbered_record(&read.mark)
        };
        let first = record("synthetic.mkv").expect("numbers");
        let copy = record("copy.mkv").expect("numbers");
        assert!(disk.numbered_record_holds(&first, &first));
        assert!(disk.records_number_one_file(&first, &first));
        assert!(!disk.numbered_record_holds(&copy, &first));
        assert!(!disk.records_number_one_file(&copy, &first));

        share.append("synthetic.mkv", b" more");
        let written = record("synthetic.mkv").expect("numbers");
        assert!(disk.records_number_one_file(&written, &first));
        assert!(!disk.numbered_record_holds(&written, &first));
        assert!(!disk.numbered_record_holds("not a record", &first));

        share.set_file_numbers(false);
        assert_eq!(record("copy.mkv"), None);
    }

    /// A read that follows the name keeps the same causes, in one call.
    #[test]
    fn a_followed_read_keeps_its_cause() {
        let (disk, share) = mounted();
        share.put_file("synthetic.mkv", b"synthetic");
        let path = share.path("synthetic.mkv");
        assert_eq!(disk.read_target_blocking(&path).expect("a file").size, 9);
        assert_eq!((share.calls(ShareCall::Stat), share.total_calls()), (1, 1));
        assert_eq!(
            cause(disk.read_target_blocking(&share.path("absent.mkv"))),
            PathFaultCause::Missing
        );
        share.refuse_connections(Some(ConnectRefusal::SignInRefused));
        assert_eq!(
            cause(disk.read_target_blocking(&path)),
            PathFaultCause::SignInRefused
        );
        share.refuse_connections(None);
        share.refuse(ShareCall::Stat, Some(CallRefusal::AccessDenied));
        assert_eq!(
            cause(disk.read_target_blocking(&path)),
            PathFaultCause::AccessDenied
        );
        drop(share);
        assert_eq!(
            cause(disk.read_target_blocking(&path)),
            PathFaultCause::ShareNotConnected
        );
    }

    #[test]
    fn every_trouble_of_a_share_keeps_its_cause() {
        let (disk, share) = mounted();
        share.put_file("synthetic.mkv", b"synthetic");
        let path = share.path("synthetic.mkv");
        for (refusal, expected) in [
            (
                ConnectRefusal::ConnectionRefused,
                PathFaultCause::ConnectionRefused,
            ),
            (
                ConnectRefusal::HostUnreachable,
                PathFaultCause::HostUnreachable,
            ),
            (
                ConnectRefusal::HostNotFound,
                PathFaultCause::HostUnreachable,
            ),
            (ConnectRefusal::SignInRefused, PathFaultCause::SignInRefused),
            (ConnectRefusal::ShareNotFound, PathFaultCause::ShareNotFound),
            (ConnectRefusal::TimedOut, PathFaultCause::TimedOut),
        ] {
            share.refuse_connections(Some(refusal));
            assert_eq!(cause(disk.read_name_blocking(&path)), expected);
            share.refuse_connections(None);
            assert_eq!(disk.read_name_blocking(&path).expect("back").size, 9);
        }
        for (refusal, expected) in [
            (CallRefusal::AccessDenied, PathFaultCause::AccessDenied),
            (CallRefusal::TimedOut, PathFaultCause::TimedOut),
            (CallRefusal::InUse, PathFaultCause::Other),
        ] {
            share.refuse(ShareCall::Stat, Some(refusal));
            assert_eq!(cause(disk.read_name_blocking(&path)), expected);
            share.refuse(ShareCall::Stat, None);
        }

        // One lost connection is replaced; a second one is the answer.
        share.reset_calls();
        share.lose_connection_at(1, LostAnswer::BeforeItRan);
        assert_eq!(disk.read_name_blocking(&path).expect("asked again").size, 9);
        assert_eq!(share.calls(ShareCall::Stat), 2);
        share.lose_connection_at(1, LostAnswer::BeforeItRan);
        share.lose_connection_at(2, LostAnswer::BeforeItRan);
        assert_eq!(
            cause(disk.read_name_blocking(&path)),
            PathFaultCause::ConnectionLost
        );
    }

    #[test]
    fn a_share_that_is_not_mounted_is_not_a_missing_file() {
        let (disk, share) = mounted();
        let path = share.path("synthetic.mkv");
        share.put_file("synthetic.mkv", b"synthetic");
        let folder = tempfile::tempdir().expect("folder");
        let local = folder.path().join("local.mkv");
        std::fs::write(&local, b"local").expect("fixture");
        drop(share);

        assert_eq!(
            cause(disk.read_name_blocking(&path)),
            PathFaultCause::ShareNotConnected
        );
        for (source, dest) in [(&local, &path), (&path, &local)] {
            assert_matches!(
                disk.rename_onto_free_name_blocking(source, dest),
                FreeNameRename::Failed(fault)
                    if fault.cause() == PathFaultCause::ShareNotConnected
            );
        }
        assert_eq!(std::fs::read(&local).expect("kept"), b"local");
    }

    #[test]
    fn a_rename_takes_a_free_name_and_refuses_an_occupied_one() {
        let (disk, share) = mounted();
        share.put_file("source.mkv", b"source");
        share.put_file("taken.mkv", b"taken");
        let source = share.path("source.mkv");

        assert_matches!(
            disk.rename_onto_free_name_blocking(&source, &share.path("taken.mkv")),
            FreeNameRename::Occupied
        );
        assert_eq!(
            share.file_bytes("source.mkv").as_deref(),
            Some(&b"source"[..])
        );
        assert_eq!(
            share.file_bytes("taken.mkv").as_deref(),
            Some(&b"taken"[..])
        );
        assert_matches!(
            disk.rename_onto_free_name_blocking(&source, &share.path("absent/dest.mkv")),
            FreeNameRename::DestinationFolderMissing
        );
        share.refuse(
            ShareCall::RenameOntoFreeName,
            Some(CallRefusal::Unsupported),
        );
        assert_matches!(
            disk.rename_onto_free_name_blocking(&source, &share.path("dest.mkv")),
            FreeNameRename::NotOffered
        );
        share.refuse(
            ShareCall::RenameOntoFreeName,
            Some(CallRefusal::AccessDenied),
        );
        assert_matches!(
            disk.rename_onto_free_name_blocking(&source, &share.path("dest.mkv")),
            FreeNameRename::Failed(fault) if fault.cause() == PathFaultCause::AccessDenied
        );
        share.refuse(ShareCall::RenameOntoFreeName, None);

        share.reset_calls();
        assert_matches!(
            disk.rename_onto_free_name_blocking(&source, &share.path("dest.mkv")),
            FreeNameRename::Moved
        );
        assert_eq!(
            (
                share.calls(ShareCall::RenameOntoFreeName),
                share.total_calls()
            ),
            (1, 1)
        );
        assert_eq!(share.names("").expect("root"), ["dest.mkv", "taken.mkv"]);
        assert_eq!(
            share.file_bytes("dest.mkv").as_deref(),
            Some(&b"source"[..])
        );
        assert_matches!(
            disk.rename_onto_free_name_blocking(&source, &share.path("other.mkv")),
            FreeNameRename::SourceMissing
        );
    }

    #[test]
    fn a_listing_carries_a_files_facts_and_a_read_of_it_costs_one_call() {
        let (disk, share) = mounted();
        let path = share.path("Synthetic Title/synthetic.mkv");
        share.put_file("Synthetic Title/synthetic.mkv", b"synthetic");
        let mut listed = Vec::new();
        disk.visit_blocking(&share.path("Synthetic Title"), |entry| {
            listed.push(entry.expect("an entry").listed_file());
            std::ops::ControlFlow::Continue(())
        })
        .expect("a listing");
        assert_eq!(share.calls(ShareCall::Stat), 0);
        let facts = listed[0].expect("a share lists the facts");
        assert_eq!((listed.len(), facts.size), (1, 9));

        let (read, _) = disk
            .read_target_with_volume_blocking(&path)
            .expect("a file");
        assert_eq!(share.calls(ShareCall::Stat), 1);
        assert_eq!((read.size, read.modified), (9, Some(facts.modified)));
    }

    #[test]
    fn an_error_from_a_share_that_is_not_connected_keeps_its_cause() {
        let (disk, share) = mounted();
        let path = share.path("synthetic.mkv");
        drop(share);
        let error = disk.read_blocking(&path).expect_err("not connected");
        assert_eq!(
            disk.fault_at(&path, error).cause(),
            PathFaultCause::ShareNotConnected
        );
    }

    #[test]
    fn a_rename_between_two_shares_needs_a_copy() {
        let (disk, one) = mounted();
        let other = TestShare::mount_on(&disk);
        one.put_file("source.mkv", b"source");
        assert_matches!(
            disk.rename_onto_free_name_blocking(&one.path("source.mkv"), &other.path("dest.mkv")),
            FreeNameRename::DifferentVolume
        );
        assert_eq!(
            one.file_bytes("source.mkv").as_deref(),
            Some(&b"source"[..])
        );
        assert_eq!((one.total_calls(), other.total_calls()), (0, 0));
    }

    #[test]
    fn a_rename_whose_answer_is_lost_is_unsettled_and_removes_nothing() {
        for (when, holds) in [
            (LostAnswer::BeforeItRan, "source.mkv"),
            (LostAnswer::AfterItRan, "dest.mkv"),
        ] {
            let (disk, share) = mounted();
            share.put_file("source.mkv", b"source");
            share.lose_connection_at(1, when);
            assert_matches!(
                disk.rename_onto_free_name_blocking(
                    &share.path("source.mkv"),
                    &share.path("dest.mkv")
                ),
                FreeNameRename::Unsettled(fault)
                    if fault.cause() == PathFaultCause::ConnectionLost
            );
            // Asked once, and nothing after it.
            assert_eq!(share.total_calls(), 1);
            assert_eq!(share.names("").expect("root"), [holds]);
            assert_eq!(share.file_bytes(holds).as_deref(), Some(&b"source"[..]));
        }

        // A connection that was never made cannot have carried it out.
        let (disk, share) = mounted();
        share.put_file("source.mkv", b"source");
        share.refuse_connections(Some(ConnectRefusal::ConnectionRefused));
        assert_matches!(
            disk.rename_onto_free_name_blocking(
                &share.path("source.mkv"),
                &share.path("dest.mkv")
            ),
            FreeNameRename::Failed(fault)
                if fault.cause() == PathFaultCause::ConnectionRefused
        );
        assert_eq!(share.names("").expect("root"), ["source.mkv"]);
    }

    #[test]
    fn the_mounts_alone_say_which_share_a_path_is_on() {
        let (disk, one) = mounted();
        let other = TestShare::mount_on(&disk);
        let local = Path::new("/srv/fixture-media/a.mkv");
        assert_eq!(
            disk.network_share_root_of(&one.path("Movies/a.mkv")),
            Some(one.root().to_path_buf())
        );
        assert_eq!(disk.network_share_root_of(local), None);
        assert!(disk.is_on_network_share(&other.path("a.mkv")));
        assert!(!disk.is_on_network_share(local));
        assert!(disk.on_same_network_share(&one.path("a.mkv"), &one.path("Movies/b.mkv")));
        assert!(!disk.on_same_network_share(&one.path("a.mkv"), &other.path("a.mkv")));
        assert!(!disk.on_same_network_share(&one.path("a.mkv"), local));
        assert!(!disk.on_same_network_share(local, local));
        assert_eq!((one.total_calls(), one.connections()), (0, 0));
    }

    #[test]
    fn a_test_share_is_unmounted_when_dropped_and_shares_no_name_with_another() {
        let disk = Disk::process();
        let one = TestShare::mount();
        let other = TestShare::mount();
        assert_ne!(one.root(), other.root());
        one.put_file("synthetic.mkv", b"one");
        other.put_file("synthetic.mkv", b"the other");
        let read = |share: &TestShare| disk.read_blocking(&share.path("synthetic.mkv"));
        assert_eq!(read(&one).expect("read"), b"one");
        assert_eq!(read(&other).expect("read"), b"the other");

        let gone = one.root().to_path_buf();
        drop(one);
        assert!(!disk.is_network_share_root(&gone));
        assert!(disk.is_network_share_root(other.root()));
        assert_eq!(read(&other).expect("read"), b"the other");
    }

    #[test]
    fn a_hard_link_is_made_or_refused_as_the_test_share_is_told() {
        let (disk, share) = mounted();
        share.put_file("source.mkv", b"source");
        let link = |name: &str| {
            disk.link_blocking(&share.path("source.mkv"), &share.path(name), Link::Hard)
        };
        assert_matches!(link("linked.mkv"), Ok(LinkOutcome::Linked));
        assert_eq!(share.link_count("source.mkv"), Some(2));
        share.refuse(ShareCall::HardLink, Some(CallRefusal::AccessDenied));
        assert_eq!(
            link("denied.mkv").expect_err("denied").reason(),
            reason::DISK_PERMISSION_DENIED
        );
        share.refuse(ShareCall::HardLink, None);
        share.set_hard_links(false);
        assert_matches!(link("unsupported.mkv"), Ok(LinkOutcome::NotPossible));
        assert_eq!(share.names("").expect("root"), ["linked.mkv", "source.mkv"]);
        assert_eq!(share.calls(ShareCall::HardLink), 3);
    }
}
