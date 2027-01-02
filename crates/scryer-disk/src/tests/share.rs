//! A root served from a share: the disk service's verbs against the share
//! crate's in-memory share, with a connection the test can refuse and a
//! clock it moves.

use std::future::Future;
use std::io::{Read, Seek, SeekFrom, Write};
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use smb_share::{DialRefused, MemoryShare, NamePolicy, Share, ShareError, SharePath};

use super::*;
use crate::share::{Connect, Link as ShareLink, ShareBackend, ShareFailure, ShareTimings};

/// Connections to one in-memory share, counted, and refused on request.
struct Memory {
    share: MemoryShare,
    connections: AtomicU32,
    refusal: Mutex<Option<ShareError>>,
}

impl Connect for Memory {
    fn connect(&self) -> Pin<Box<dyn Future<Output = Result<Share, ShareError>> + Send + '_>> {
        Box::pin(async move {
            self.connections.fetch_add(1, Ordering::SeqCst);
            match self.refusal.lock().expect("refusal").clone() {
                Some(refusal) => Err(refusal),
                None => Ok(self.share.share()),
            }
        })
    }
}

/// The link's clock: where the test has moved it, in milliseconds.
static MOVED_MS: AtomicU64 = AtomicU64::new(0);

fn now() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now) + Duration::from_millis(MOVED_MS.load(Ordering::SeqCst))
}

fn timings() -> ShareTimings {
    ShareTimings {
        backoff_first: Duration::from_secs(4),
        backoff_most: Duration::from_secs(60),
        ..ShareTimings::default()
    }
}

struct Fixture {
    disk: Disk,
    memory: Arc<Memory>,
    root: PathBuf,
}

fn fixture() -> Fixture {
    let memory = Arc::new(Memory {
        share: MemoryShare::new(64 * 1024 * 1024),
        connections: AtomicU32::new(0),
        refusal: Mutex::new(None),
    });
    let root = PathBuf::from("/fixture-share/media");
    let disk = Disk::with_seams(Arc::new(SystemBackend), ManualClock::at(at(0)));
    let link = ShareLink::with_clock(Arc::clone(&memory) as Arc<dyn Connect>, timings(), now);
    disk.mount(
        root.clone(),
        Arc::new(ShareBackend::over(root.clone(), link)),
    );
    Fixture { disk, memory, root }
}

fn on_share(path: &str) -> SharePath {
    SharePath::parse(path, NamePolicy::Refuse).expect("a share path")
}

impl Fixture {
    fn stored(&self, path: &str) -> Option<Vec<u8>> {
        self.memory.share.file_bytes(&on_share(path))
    }

    fn names(&self, dir: &str) -> Vec<String> {
        self.memory
            .share
            .names(&on_share(dir))
            .expect("a folder")
            .iter()
            .map(|name| name.as_str().to_owned())
            .collect()
    }

    fn connections(&self) -> u32 {
        self.memory.connections.load(Ordering::SeqCst)
    }
}

fn failure(error: DiskError) -> ShareFailure {
    let error = io::Error::from(error);
    ShareFailure::of(&error).expect("a share's failure").clone()
}

#[test]
fn files_and_folders_are_made_read_and_listed_on_the_share() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let folder = fixture.root.join("Synthetic Title (2001)");
    let file = folder.join("synthetic.mkv");

    disk.create_dir_blocking(&folder, Parents::Create)
        .expect("folder");
    disk.write_blocking(&file, b"synthetic", Replace::Never, Access::Default)
        .expect("write");
    assert_eq!(
        fixture
            .stored("Synthetic Title (2001)/synthetic.mkv")
            .as_deref(),
        Some(&b"synthetic"[..])
    );
    assert_eq!(disk.read_blocking(&file).expect("read"), b"synthetic");
    assert_eq!(disk.uncached_blocking(&file).size(), Some(9));
    assert!(matches!(
        disk.uncached_blocking(&fixture.root),
        PathReading::Known {
            kind: EntryKind::Directory,
            ..
        }
    ));
    assert!(matches!(
        disk.uncached_blocking(&folder.join("absent.mkv")),
        PathReading::Missing { .. }
    ));

    // The listing carries what each entry is and how large.
    let listed = disk.list_blocking(&folder).expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].path, file);
    assert_eq!(listed[0].reading.kind(), Some(EntryKind::File));
    assert_eq!(listed[0].reading.size(), Some(9));
    assert_eq!(fixture.connections(), 1);
}

#[test]
fn a_written_file_takes_its_name_when_it_is_finished() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.root.join("synthetic.bin");
    let contents: Vec<u8> = (0..3 * 1024 * 1024u32)
        .map(|byte| (byte % 251) as u8)
        .collect();

    let mut handle = disk
        .open_blocking(&file, Open::create_new())
        .expect("create");
    assert!(handle.as_os_file().is_none());
    handle.write_all(&contents).expect("write");
    // Under another name until it is complete.
    assert!(!fixture.names("").contains(&"synthetic.bin".to_owned()));
    assert_eq!(fixture.names("").len(), 1);

    assert_eq!(
        disk.finish_blocking(&file, handle).expect("finish"),
        SyncOutcome::Durable
    );
    assert_eq!(fixture.names(""), ["synthetic.bin"]);
    assert_eq!(fixture.stored("synthetic.bin").expect("stored"), contents);
}

#[test]
fn a_written_file_dropped_without_a_sync_still_takes_its_name() {
    let fixture = fixture();
    let file = fixture.root.join("synthetic.nfo");
    let mut handle = fixture
        .disk
        .open_blocking(&file, Open::create_new())
        .expect("create");
    handle.write_all(b"synthetic").expect("write");
    drop(handle);
    assert_eq!(fixture.names(""), ["synthetic.nfo"]);
    assert_eq!(
        fixture.stored("synthetic.nfo").as_deref(),
        Some(&b"synthetic"[..])
    );
}

#[test]
fn a_new_file_never_replaces_one_that_took_its_name() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.root.join("synthetic.mkv");

    let mut handle = disk
        .open_blocking(&file, Open::create_new())
        .expect("create");
    handle.write_all(b"late").expect("write");
    disk.write_blocking(&file, b"first", Replace::Never, Access::Default)
        .expect("the name is taken meanwhile");

    let refused = disk
        .finish_blocking(&file, handle)
        .expect_err("the name is taken");
    assert_eq!(
        failure(refused),
        ShareFailure::Share(ShareError::AlreadyExists)
    );
    assert_eq!(
        fixture.stored("synthetic.mkv").as_deref(),
        Some(&b"first"[..])
    );
    // Nothing of the refused write is left beside it.
    assert_eq!(fixture.names(""), ["synthetic.mkv"]);

    assert!(
        disk.write_blocking(&file, b"again", Replace::Never, Access::Default)
            .is_err()
    );
    assert_eq!(
        fixture.stored("synthetic.mkv").as_deref(),
        Some(&b"first"[..])
    );
}

#[test]
fn a_new_file_is_refused_a_name_a_link_holds_and_the_link_stays() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let target = fixture.root.join("target.mkv");
    let link = fixture.root.join("link.mkv");
    disk.write_blocking(&target, b"kept", Replace::Never, Access::Default)
        .expect("fixture");
    assert!(
        fixture
            .memory
            .share
            .add_link(&on_share("link.mkv"), &on_share("target.mkv"))
    );

    let refused = disk
        .write_blocking(&link, b"new", Replace::Never, Access::Default)
        .expect_err("the link has the name");
    assert_eq!(
        failure(refused),
        ShareFailure::Share(ShareError::AlreadyExists)
    );
    let backend = ShareBackend::over(
        fixture.root.clone(),
        ShareLink::with_clock(
            Arc::clone(&fixture.memory) as Arc<dyn Connect>,
            timings(),
            now,
        ),
    );
    let refused = backend
        .write_new(&link, b"new", Access::Default)
        .expect_err("the link has the name");
    assert!(
        !refused.created,
        "nothing was made, so nothing is cleaned up"
    );
    assert_eq!(refused.error.kind(), io::ErrorKind::AlreadyExists);

    assert_eq!(fixture.names(""), ["link.mkv", "target.mkv"]);
    assert_eq!(fixture.stored("target.mkv").as_deref(), Some(&b"kept"[..]));
}

#[test]
fn an_exclusive_move_is_the_shares_own_and_keeps_a_taken_name() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let (source, dest, taken) = (
        fixture.root.join("source.mkv"),
        fixture.root.join("dest.mkv"),
        fixture.root.join("taken.mkv"),
    );
    for (path, bytes) in [(&source, &b"source"[..]), (&taken, &b"taken"[..])] {
        disk.write_blocking(path, bytes, Replace::Never, Access::Default)
            .expect("fixture");
    }

    assert!(disk.move_exclusive_blocking(&source, &taken).is_err());
    assert_eq!(
        fixture.stored("source.mkv").as_deref(),
        Some(&b"source"[..])
    );
    assert_eq!(fixture.stored("taken.mkv").as_deref(), Some(&b"taken"[..]));

    disk.move_exclusive_blocking(&source, &dest).expect("move");
    assert_eq!(fixture.stored("source.mkv"), None);
    assert_eq!(fixture.stored("dest.mkv").as_deref(), Some(&b"source"[..]));
    // One request each: nothing was reserved, so nothing is left behind.
    assert_eq!(fixture.names("").len(), 2);
}

#[test]
fn a_hard_link_is_made_on_the_share_or_refused_by_it() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let (source, linked) = (
        fixture.root.join("source.mkv"),
        fixture.root.join("linked.mkv"),
    );
    disk.write_blocking(&source, b"source", Replace::Never, Access::Default)
        .expect("fixture");

    assert!(matches!(
        disk.link_blocking(&source, &linked, Link::Hard),
        Ok(LinkOutcome::Linked)
    ));
    assert_eq!(
        fixture.memory.share.link_count(&on_share("source.mkv")),
        Some(2)
    );

    fixture.memory.share.set_links_supported(false);
    let other = fixture.root.join("other.mkv");
    assert!(!matches!(
        disk.link_blocking(&source, &other, Link::Hard),
        Ok(LinkOutcome::Linked)
    ));
    assert_eq!(fixture.stored("other.mkv"), None);
}

/// A library folder with a title's folder in it, and a neighbour of every
/// kind that a removal must leave alone.
fn library(fixture: &Fixture) -> PathBuf {
    let disk = &fixture.disk;
    let title = fixture.root.join("Synthetic Title (2001)");
    for folder in [
        title.join("Season 01/Subs"),
        title.join("Season 02"),
        fixture.root.join("Neighbour Title (2002)"),
    ] {
        disk.create_dir_blocking(&folder, Parents::Create)
            .expect("folder");
    }
    for file in [
        title.join("synthetic.nfo"),
        title.join("Season 01/synthetic s01e01.mkv"),
        title.join("Season 01/Subs/synthetic s01e01.srt"),
        fixture.root.join("Neighbour Title (2002)/neighbour.mkv"),
        fixture.root.join("neighbour.txt"),
    ] {
        disk.write_blocking(&file, b"synthetic", Replace::Never, Access::Default)
            .expect("file");
    }
    title
}

fn neighbours_survive(fixture: &Fixture) {
    assert_eq!(
        fixture
            .stored("Neighbour Title (2002)/neighbour.mkv")
            .as_deref(),
        Some(&b"synthetic"[..])
    );
    assert_eq!(
        fixture.stored("neighbour.txt").as_deref(),
        Some(&b"synthetic"[..])
    );
}

#[test]
fn a_file_is_removed_and_nothing_beside_it() {
    let fixture = fixture();
    let title = library(&fixture);
    let file = title.join("Season 01/synthetic s01e01.mkv");

    fixture
        .disk
        .remove_blocking(&file, Remove::File)
        .expect("remove");
    assert_eq!(fixture.names("Synthetic Title (2001)/Season 01"), ["Subs"]);
    assert_eq!(
        fixture
            .stored("Synthetic Title (2001)/Season 01/Subs/synthetic s01e01.srt")
            .as_deref(),
        Some(&b"synthetic"[..])
    );
    neighbours_survive(&fixture);

    // A folder is never taken as a file, and a file gone reads as gone.
    assert!(fixture.disk.remove_blocking(&title, Remove::File).is_err());
    assert!(matches!(
        fixture.disk.remove_blocking(&file, Remove::File),
        Ok(Removal::AlreadyAbsent)
    ));
    assert_eq!(fixture.names("Synthetic Title (2001)").len(), 3);
}

#[test]
fn only_an_empty_folder_is_removed_as_one() {
    let fixture = fixture();
    let title = library(&fixture);

    let full = fixture
        .disk
        .remove_blocking(&title.join("Season 01"), Remove::EmptyDir)
        .expect_err("it holds files");
    assert_eq!(
        failure(full),
        ShareFailure::Share(ShareError::DirectoryNotEmpty)
    );
    assert_eq!(fixture.names("Synthetic Title (2001)/Season 01").len(), 2);
    assert!(
        fixture
            .disk
            .remove_blocking(&title.join("synthetic.nfo"), Remove::EmptyDir)
            .is_err()
    );

    fixture
        .disk
        .remove_blocking(&title.join("Season 02"), Remove::EmptyDir)
        .expect("remove");
    assert_eq!(
        fixture.names("Synthetic Title (2001)"),
        ["Season 01", "synthetic.nfo"]
    );
    neighbours_survive(&fixture);
}

#[test]
fn a_tree_is_removed_whole_and_its_neighbours_are_not() {
    let fixture = fixture();
    let title = library(&fixture);

    fixture
        .disk
        .remove_blocking(&title, Remove::Tree)
        .expect("remove");
    assert_eq!(
        fixture.names(""),
        ["Neighbour Title (2002)", "neighbour.txt"]
    );
    neighbours_survive(&fixture);

    // A file is not a tree.
    assert!(
        fixture
            .disk
            .remove_blocking(&fixture.root.join("neighbour.txt"), Remove::Tree)
            .is_err()
    );
    neighbours_survive(&fixture);
}

#[test]
fn a_tree_with_more_names_than_are_held_at_once_is_removed_whole() {
    let fixture = fixture();
    let folder = fixture.root.join("Synthetic Title (2001)");
    fixture
        .disk
        .create_dir_blocking(&folder.join("Extras"), Parents::Create)
        .expect("folder");
    for number in 0..2_500 {
        fixture
            .disk
            .write_blocking(
                &folder.join(format!("synthetic {number:04}.jpg")),
                b"s",
                Replace::Never,
                Access::Default,
            )
            .expect("file");
    }
    fixture
        .disk
        .remove_blocking(&folder, Remove::Tree)
        .expect("remove");
    assert!(fixture.names("").is_empty());
}

#[test]
fn the_read_only_attribute_refuses_a_removal_unless_it_was_asked_to_be_cleared() {
    let fixture = fixture();
    let title = library(&fixture);
    let file = title.join("Season 01/synthetic s01e01.mkv");
    let on_share = on_share("Synthetic Title (2001)/Season 01/synthetic s01e01.mkv");
    fixture.memory.share.set_read_only(&on_share);

    let refused = fixture
        .disk
        .remove_blocking(&file, Remove::File)
        .expect_err("read-only");
    assert_eq!(failure(refused), ShareFailure::Share(ShareError::ReadOnly));
    // A tree stops at it and leaves it where it is.
    assert!(fixture.disk.remove_blocking(&title, Remove::Tree).is_err());
    assert_eq!(
        fixture.memory.share.file_bytes(&on_share).as_deref(),
        Some(&b"synthetic"[..])
    );

    fixture
        .disk
        .remove_blocking(&title, Remove::TreeEvenReadOnly)
        .expect("remove");
    assert_eq!(
        fixture.names(""),
        ["Neighbour Title (2002)", "neighbour.txt"]
    );
    neighbours_survive(&fixture);
}

#[test]
fn a_removal_that_loses_its_connection_removes_nothing_more() {
    let fixture = fixture();
    let title = library(&fixture);
    *fixture.memory.refusal.lock().expect("refusal") =
        Some(ShareError::Dial(DialRefused::Unreachable));
    fixture.memory.share.drop_after(0, 0);
    assert!(
        fixture
            .disk
            .write_blocking(
                &fixture.root.join("other.mkv"),
                b"other",
                Replace::Never,
                Access::Default
            )
            .is_err()
    );

    let lost = fixture
        .disk
        .remove_blocking(&title, Remove::Tree)
        .expect_err("unreachable");
    assert_ne!(io::Error::from(lost).kind(), io::ErrorKind::NotFound);
    assert_eq!(
        fixture
            .stored("Synthetic Title (2001)/Season 01/synthetic s01e01.mkv")
            .as_deref(),
        Some(&b"synthetic"[..])
    );
    neighbours_survive(&fixture);
}

#[test]
fn a_file_is_read_in_ranges_from_one_open_handle() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.root.join("synthetic.bin");
    let contents: Vec<u8> = (0..2 * 1024 * 1024 + 17u32)
        .map(|byte| (byte % 239) as u8)
        .collect();
    disk.write_blocking(&file, &contents, Replace::Never, Access::Default)
        .expect("fixture");

    let mut handle = disk.open_blocking(&file, Open::read()).expect("open");
    assert_eq!(handle.len().expect("len"), contents.len() as u64);
    let mut all = Vec::new();
    handle.read_to_end(&mut all).expect("read");
    assert_eq!(all, contents);

    handle.seek(SeekFrom::End(-17)).expect("seek");
    let mut tail = Vec::new();
    handle.read_to_end(&mut tail).expect("read");
    assert_eq!(tail, contents[contents.len() - 17..]);

    let mut middle = [0u8; 5];
    assert!(matches!(
        disk.read_exact_at_blocking(&file, &handle, &mut middle, 1_500_000)
            .expect("read at"),
        ReadAt::Filled
    ));
    assert_eq!(middle, contents[1_500_000..1_500_005]);
    let mut past = [0u8; 32];
    assert!(matches!(
        disk.read_exact_at_blocking(&file, &handle, &mut past, contents.len() as u64 - 4)
            .expect("read at"),
        ReadAt::Short
    ));
    assert!(handle.write_all(b"no").is_err());
}

#[test]
fn a_name_a_share_cannot_hold_is_refused_before_anything_is_asked() {
    let fixture = fixture();
    let refused = fixture
        .disk
        .write_blocking(
            &fixture.root.join("synthetic: title.mkv"),
            b"synthetic",
            Replace::Never,
            Access::Default,
        )
        .expect_err("a colon is not a share's");
    assert!(matches!(
        failure(refused),
        ShareFailure::Share(ShareError::NameInvalid(_))
    ));
    assert_eq!(fixture.connections(), 0);
}

#[test]
fn a_share_that_cannot_be_reached_is_never_a_missing_file() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.root.join("synthetic.mkv");
    disk.write_blocking(&file, b"synthetic", Replace::Never, Access::Default)
        .expect("fixture");
    assert_eq!(fixture.connections(), 1);

    // The connection is lost, and the server refuses the next one.
    *fixture.memory.refusal.lock().expect("refusal") =
        Some(ShareError::Dial(DialRefused::Unreachable));
    fixture.memory.share.drop_after(0, 0);
    let lost = disk
        .write_blocking(
            &fixture.root.join("other.mkv"),
            b"other",
            Replace::Never,
            Access::Default,
        )
        .expect_err("the connection drops under the write");
    assert_ne!(io::Error::from(lost).kind(), io::ErrorKind::NotFound);

    let reading = disk.uncached_blocking(&file);
    assert!(
        !matches!(
            reading,
            PathReading::Missing { .. } | PathReading::Known { .. }
        ),
        "{reading:?}"
    );
    assert_eq!(fixture.connections(), 2);

    // Not asked again before the wait is over, however many calls come.
    for _ in 0..5 {
        assert!(disk.read_blocking(&file).is_err());
    }
    assert_eq!(fixture.connections(), 2);

    // Once it is, and the server answers, the next call connects and works.
    *fixture.memory.refusal.lock().expect("refusal") = None;
    MOVED_MS.fetch_add(4_000, Ordering::SeqCst);
    assert_eq!(disk.read_blocking(&file).expect("read"), b"synthetic");
    assert_eq!(fixture.connections(), 3);
}

#[test]
fn a_read_is_asked_again_on_a_new_connection_when_its_own_is_lost() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.root.join("synthetic.mkv");
    disk.write_blocking(&file, b"synthetic", Replace::Never, Access::Default)
        .expect("fixture");

    fixture.memory.share.drop_after(0, 0);
    assert!(
        disk.write_blocking(
            &fixture.root.join("other.mkv"),
            b"other",
            Replace::Never,
            Access::Default
        )
        .is_err()
    );
    assert_eq!(disk.read_blocking(&file).expect("read"), b"synthetic");
    assert_eq!(fixture.connections(), 2);
}

#[test]
fn a_connection_that_never_answers_is_given_up_on() {
    struct Silent;
    impl Connect for Silent {
        fn connect(&self) -> Pin<Box<dyn Future<Output = Result<Share, ShareError>> + Send + '_>> {
            Box::pin(std::future::pending())
        }
    }
    let root = PathBuf::from("/fixture-share/silent");
    let disk = Disk::with_seams(Arc::new(SystemBackend), ManualClock::at(at(0)));
    let timings = ShareTimings {
        connect: Duration::from_millis(20),
        ..timings()
    };
    let link = ShareLink::with_clock(Arc::new(Silent), timings, now);
    disk.mount(
        root.clone(),
        Arc::new(ShareBackend::over(root.clone(), link)),
    );

    let refused = disk
        .read_blocking(&root.join("synthetic.mkv"))
        .expect_err("no answer");
    assert_eq!(failure(refused), ShareFailure::TimedOut);
}

#[test]
fn a_root_on_a_share_reports_the_shares_own_space() {
    let fx = fixture();
    let deep = fx
        .disk
        .capacity_probe(&fx.root.join("a/b.mkv"))
        .expect("the share's space");
    assert_eq!(deep.space.total_bytes, 64 * 1024 * 1024);
    assert!(deep.space.available_bytes <= deep.space.total_bytes);
    let top = fx.disk.capacity_probe(&fx.root).expect("the share's space");
    assert!(deep.filesystem_id.is_some());
    assert_eq!(deep.filesystem_id, top.filesystem_id);
}

#[test]
fn a_share_that_cannot_be_reached_reports_no_space_and_says_why() {
    let fx = fixture();
    *fx.memory.refusal.lock().expect("refusal") = Some(ShareError::SignInRefused);
    let refused = fx.disk.capacity_probe(&fx.root).expect_err("no space");
    assert_eq!(
        crate::ShareProblem::of(&refused),
        Some(crate::ShareProblem::SignInRefused)
    );
}

#[test]
fn only_a_folder_under_the_network_root_is_a_network_share() {
    let fx = fixture();
    // The fixture's root is mounted, but not where shares appear.
    assert!(!fx.disk.is_network_share_root(&fx.root));
    assert!(!fx.disk.unmount_network_share(&fx.root));
    assert!(fx.disk.network_share_roots().is_empty());

    let root = PathBuf::from("/smb/nas/media");
    let link = ShareLink::with_clock(Arc::clone(&fx.memory) as Arc<dyn Connect>, timings(), now);
    fx.disk.mount(
        root.clone(),
        Arc::new(ShareBackend::over(root.clone(), link)),
    );
    assert!(fx.disk.is_network_share_root(&root));
    assert!(fx.disk.is_on_network_share(&root.join("Movies/a.mkv")));
    assert!(
        !fx.disk
            .is_on_network_share(Path::new("/smb/nas/other/a.mkv"))
    );
    assert!(
        !fx.disk
            .is_on_network_share(Path::new("/smb/nas/media-2/a.mkv"))
    );
    assert_eq!(fx.disk.network_share_roots(), vec![root.clone()]);

    assert!(fx.disk.unmount_network_share(&root));
    assert!(!fx.disk.unmount_network_share(&root));
    assert!(!fx.disk.is_on_network_share(&root.join("Movies/a.mkv")));
    assert!(fx.disk.network_share_roots().is_empty());
}

#[test]
fn the_folders_that_lead_to_a_share_are_listed_like_any_folder() {
    let fx = fixture();
    let listed = |dir: &str| -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = fx
            .disk
            .list_blocking(Path::new(dir))
            .unwrap_or_else(|error| panic!("list {dir}: {error}"))
            .into_iter()
            .filter(|entry| entry.reading.kind() == Some(EntryKind::Directory))
            .map(|entry| entry.path)
            .collect();
        paths.sort();
        paths
    };
    // With no share under it, a folder that is not there is still an error.
    assert!(fx.disk.list_blocking(Path::new("/smb")).is_err());

    for root in ["/smb/nas/media", "/smb/nas/tv", "/smb/other:4450/films"] {
        let root = PathBuf::from(root);
        let link =
            ShareLink::with_clock(Arc::clone(&fx.memory) as Arc<dyn Connect>, timings(), now);
        fx.disk.mount(
            root.clone(),
            Arc::new(ShareBackend::over(root.clone(), link)),
        );
    }

    assert_eq!(
        listed("/smb"),
        [PathBuf::from("/smb/nas"), PathBuf::from("/smb/other:4450")]
    );
    assert_eq!(
        listed("/smb/nas"),
        [
            PathBuf::from("/smb/nas/media"),
            PathBuf::from("/smb/nas/tv")
        ]
    );
    let top = listed("/");
    assert_eq!(
        top.iter().filter(|path| *path == Path::new("/smb")).count(),
        1
    );
    assert!(top.len() > 1, "the real folders are still listed: {top:?}");

    // The share itself is listed from the share.
    fx.disk
        .create_dir_blocking(Path::new("/smb/nas/media/Movies"), Parents::Create)
        .expect("a folder on the share");
    assert_eq!(
        listed("/smb/nas/media"),
        [PathBuf::from("/smb/nas/media/Movies")]
    );

    // A folder beside the servers is not invented.
    assert!(fx.disk.list_blocking(Path::new("/smb/absent")).is_err());
}
