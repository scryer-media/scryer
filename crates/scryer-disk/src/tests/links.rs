//! Links as a library holds them: listings that report links as regular
//! files, judging a link that leads nowhere, and swapping a link for a
//! folder of links. Against the scripted backend first, then on synthetic
//! folders in a temporary directory.

use super::*;
use crate::links::{LinkRead, LinkRemoval, MissingPath, MissingPathPass, VolumeToken};

const SHOW: &str = "/srv/fixture-media/Fixture Show";

fn link_stat() -> RawStat {
    RawStat {
        kind: EntryKind::Symlink,
        len: 0,
        modified: None,
        identity: None,
        links: None,
        extra: Default::default(),
    }
}

/// A folder on the volume with this device number.
fn dir_on(device: u64) -> RawStat {
    let mut stat = dir();
    stat.extra.device = Some(device);
    stat
}

/// A folder on the Windows volume with this serial.
fn dir_on_serial(serial: u64) -> RawStat {
    let mut stat = dir();
    stat.extra.serial = Some(serial);
    stat
}

fn token(device: u64) -> VolumeToken {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.stat_is("/probe", Ok(dir_on(device)));
    disk.follow_with_volume_blocking(&p("/probe"))
        .1
        .expect("a volume")
}

fn judge(disk: &Disk, path: &str, anchor: &str, seen_on: Option<&VolumeToken>) -> MissingPath {
    let mut pass = MissingPathPass::default();
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(disk.judge_missing_path(&p(path), &p(anchor), seen_on, &mut pass))
}

#[test]
fn a_listing_that_hides_links_reads_each_listed_file_once() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    *backend.hides_links.lock().unwrap() = true;
    backend.lists(
        SHOW,
        &[
            ("linked.mkv", Some(EntryKind::File)),
            ("plain.mkv", Some(EntryKind::File)),
            ("Season 01", Some(EntryKind::Directory)),
        ],
    );
    backend.stat_is(&format!("{SHOW}/linked.mkv"), Ok(link_stat()));
    backend.stat_is(&format!("{SHOW}/plain.mkv"), Ok(file(5)));

    let listed = disk.list_blocking(&p(SHOW)).unwrap();
    let kinds: Vec<_> = listed.iter().map(|entry| entry.reading.kind()).collect();
    assert_eq!(
        kinds,
        vec![
            Some(EntryKind::Symlink),
            Some(EntryKind::File),
            Some(EntryKind::Directory)
        ]
    );
    // One question of the root, one read per listed file, none per folder.
    assert_eq!(backend.calls_of("statfs"), 1);
    assert_eq!(backend.calls_of("lstat"), 2);

    // The root's answer is kept: the next listing does not ask again.
    disk.list_blocking(&p(SHOW)).unwrap();
    assert_eq!(backend.calls_of("statfs"), 1);
}

#[test]
fn a_visit_where_links_hide_reads_a_listed_file_only_when_its_kind_is_asked() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    *backend.hides_links.lock().unwrap() = true;
    backend.lists(
        SHOW,
        &[
            ("linked.mkv", Some(EntryKind::File)),
            ("Season 01", Some(EntryKind::Directory)),
        ],
    );
    backend.stat_is(&format!("{SHOW}/linked.mkv"), Ok(link_stat()));
    let mut kinds = Vec::new();
    disk.visit_blocking(&p(SHOW), |entry| {
        kinds.push(entry.unwrap().kind().unwrap());
        ControlFlow::Continue(())
    })
    .unwrap();
    assert_eq!(kinds, vec![EntryKind::Symlink, EntryKind::Directory]);
    assert_eq!(backend.calls_of("statfs"), 1);
    assert_eq!(backend.calls_of("lstat"), 1);

    // Not asking a kind costs nothing.
    disk.visit_blocking(&p(SHOW), |_| ControlFlow::Continue(()))
        .unwrap();
    assert_eq!(backend.calls_of("lstat"), 1);
}

#[test]
fn a_visit_by_name_first_reads_only_a_listed_file_whose_name_could_be_a_folder() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    *backend.hides_links.lock().unwrap() = true;
    backend.lists(
        SHOW,
        &[
            ("Fixture.Show.S01E01.mkv", Some(EntryKind::File)),
            ("linked.mkv", Some(EntryKind::File)),
            ("poster.jpg", Some(EntryKind::File)),
            ("Season 02", Some(EntryKind::File)),
            ("Season 01", Some(EntryKind::Directory)),
        ],
    );
    backend.stat_is(&format!("{SHOW}/linked.mkv"), Ok(link_stat()));
    backend.stat_is(&format!("{SHOW}/Season 02"), Ok(link_stat()));
    let named_a_file = |path: &Path| path.extension().is_some();
    let mut kinds = Vec::new();
    disk.visit_blocking(&p(SHOW), |entry| {
        kinds.push(entry.unwrap().kind_by_name_first(named_a_file).unwrap());
        ControlFlow::Continue(())
    })
    .unwrap();
    assert_eq!(
        kinds,
        vec![
            EntryKind::File,
            EntryKind::File,
            EntryKind::File,
            EntryKind::Symlink,
            EntryKind::Directory
        ]
    );
    // Only the name that says nothing is read.
    assert_eq!(
        backend.paths_of("lstat"),
        vec![p(&format!("{SHOW}/Season 02"))]
    );
    assert_eq!(backend.calls_of("statfs"), 1);

    // A folder of files named as files does not ask the root at all.
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    *backend.hides_links.lock().unwrap() = true;
    backend.lists(SHOW, &[("Fixture.Show.S01E01.mkv", Some(EntryKind::File))]);
    disk.visit_blocking(&p(SHOW), |entry| {
        assert_eq!(
            entry.unwrap().kind_by_name_first(named_a_file).unwrap(),
            EntryKind::File
        );
        ControlFlow::Continue(())
    })
    .unwrap();
    assert_eq!(backend.calls_of("lstat"), 0);
    assert_eq!(backend.calls_of("statfs"), 0);
}

#[cfg(unix)]
#[test]
fn a_volume_token_from_a_callers_own_stat_is_the_one_the_disk_reads() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Fixture.Show.S01E01.mkv");
    std::fs::write(&file, b"video").unwrap();
    let (_, read) = Disk::process().follow_with_volume_blocking(&file);
    let own = VolumeToken::of_metadata(&std::fs::metadata(&file).unwrap());
    assert!(own.is_some());
    assert_eq!(own, read);
}

#[test]
fn a_listing_that_shows_links_costs_no_read_per_file() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.lists(
        SHOW,
        &[
            ("linked.mkv", Some(EntryKind::Symlink)),
            ("plain.mkv", Some(EntryKind::File)),
        ],
    );
    let listed = disk.list_blocking(&p(SHOW)).unwrap();
    assert_eq!(listed[0].reading.kind(), Some(EntryKind::Symlink));
    assert_eq!(listed[1].reading.kind(), Some(EntryKind::File));
    assert_eq!(backend.calls_of("lstat"), 0);
    assert_eq!(backend.calls_of("statfs"), 1);

    // A listing of folders alone never asks.
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.lists(SHOW, &[("Season 01", Some(EntryKind::Directory))]);
    disk.list_blocking(&p(SHOW)).unwrap();
    assert_eq!(backend.calls_of("statfs"), 0);
}

#[test]
fn a_link_read_tells_a_link_from_what_is_not_one() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.links_to("/srv/fixture-media/a.mkv", "/mnt/fixture-remote/a.mkv");
    assert!(matches!(
        disk.read_link_at_blocking(&p("/srv/fixture-media/a.mkv")),
        LinkRead::Link(target) if target == p("/mnt/fixture-remote/a.mkv")
    ));
    // Windows says "not a link" with an error number the fake cannot give;
    // the on-disk tests cover it there.
    #[cfg(not(windows))]
    {
        backend.fails(
            "read_link",
            "/srv/fixture-media/b.mkv",
            io::ErrorKind::InvalidInput,
        );
        assert!(matches!(
            disk.read_link_at_blocking(&p("/srv/fixture-media/b.mkv")),
            LinkRead::NotALink
        ));
    }
    backend.fails(
        "read_link",
        "/srv/fixture-media/c.mkv",
        io::ErrorKind::NotFound,
    );
    assert!(matches!(
        disk.read_link_at_blocking(&p("/srv/fixture-media/c.mkv")),
        LinkRead::Missing
    ));
    backend.fails(
        "read_link",
        "/srv/fixture-media/d.mkv",
        io::ErrorKind::PermissionDenied,
    );
    assert!(matches!(
        disk.read_link_at_blocking(&p("/srv/fixture-media/d.mkv")),
        LinkRead::Unreachable(_)
    ));
}

#[test]
fn a_volume_token_is_read_from_the_device_or_the_serial_alone() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    // A filesystem that numbers no files still names its device.
    let mut unnumbered = file(5);
    unnumbered.extra.inode = None;
    unnumbered.identity = None;
    backend.stat_is("/srv/fixture-media/a.mkv", Ok(unnumbered));
    backend.stat_is("/srv/fixture-media/b", Ok(dir_on_serial(0xbeef)));
    let (_, device) = disk.follow_with_volume_blocking(&p("/srv/fixture-media/a.mkv"));
    let (_, serial) = disk.follow_with_volume_blocking(&p("/srv/fixture-media/b"));
    assert!(device.is_some() && serial.is_some());
    assert_ne!(device, serial);
    assert_eq!(
        VolumeToken::from_stored(device.clone().unwrap().as_str()),
        device.unwrap()
    );
    backend.stat_is("/srv/fixture-media/c", Ok(dir()));
    assert_eq!(
        disk.follow_with_volume_blocking(&p("/srv/fixture-media/c"))
            .1,
        None
    );
}

#[test]
fn a_dead_link_is_gone_only_from_a_folder_on_the_volume_it_was_seen_on() {
    let link = "/srv/fixture-media/Fixture Movie/movie.mkv";
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.links_to(link, "/mnt/fixture-remote/movies/Fixture Movie/movie.mkv");
    // The target's own folder is gone; the one above it is there on volume 7.
    backend.stat_is("/mnt/fixture-remote/movies", Ok(dir_on(7)));
    let seen = token(7);
    assert_eq!(
        judge(&disk, link, "/srv/fixture-media", Some(&seen)),
        MissingPath::TargetGone
    );
    // Seen on another volume: an unmounted share's mount point is all that is
    // left, so it is out of reach, not gone.
    assert_eq!(
        judge(&disk, link, "/srv/fixture-media", Some(&token(9))),
        MissingPath::Unavailable
    );
    // Never seen alive: nothing to compare.
    assert_eq!(
        judge(&disk, link, "/srv/fixture-media", None),
        MissingPath::Unavailable
    );
}

#[test]
fn a_dead_link_whose_nearest_folder_names_no_volume_is_unavailable() {
    let link = "/srv/fixture-media/Fixture Movie/movie.mkv";
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.links_to(link, "/mnt/fixture-remote/movie.mkv");
    backend.stat_is("/mnt/fixture-remote", Ok(dir()));
    assert_eq!(
        judge(&disk, link, "/srv/fixture-media", Some(&token(7))),
        MissingPath::Unavailable
    );
}

#[test]
fn a_dead_link_through_a_link_that_leads_nowhere_is_unavailable() {
    let link = "/srv/fixture-media/Fixture Movie/movie.mkv";
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.links_to(link, "/mnt/fixture-remote/movies/movie.mkv");
    // `movies` is missing when followed and a link when not.
    backend.stats_in_turn(
        &p("/mnt/fixture-remote/movies"),
        &[Err(io::ErrorKind::NotFound), Ok(link_stat())],
    );
    backend.stat_is("/mnt/fixture-remote", Ok(dir_on(7)));
    assert_eq!(
        judge(&disk, link, "/srv/fixture-media", Some(&token(7))),
        MissingPath::Unavailable
    );
}

// The fake gives "not a link" as an error kind, which Windows does not read.
#[cfg(not(windows))]
#[test]
fn a_missing_file_that_is_not_a_link_is_plainly_gone() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.fails(
        "read_link",
        "/srv/fixture-media/Fixture Movie/movie.mkv",
        io::ErrorKind::InvalidInput,
    );
    assert_eq!(
        judge(
            &disk,
            "/srv/fixture-media/Fixture Movie/movie.mkv",
            "/srv/fixture-media",
            None
        ),
        MissingPath::Gone
    );
}

#[test]
fn a_file_below_a_dead_linked_folder_is_judged_by_that_folder_s_target() {
    let path = "/srv/fixture-media/Fixture Show/Season 01/episode.mkv";
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.fails("read_link", path, io::ErrorKind::NotFound);
    // The file and `Season 01` read missing; the show folder is a link whose
    // target is gone from a folder on volume 7.
    backend.stat_is(SHOW, Ok(link_stat()));
    backend.links_to(SHOW, "/mnt/fixture-remote/shows/Fixture Show");
    backend.stat_is("/mnt/fixture-remote/shows", Ok(dir_on(7)));
    let anchor = "/srv/fixture-media";
    // `follow` of the show folder reads missing: no `stat` is scripted for it
    // apart from the `lstat` answer, so script the followed read in turn.
    backend.stats_in_turn(&p(SHOW), &[Ok(link_stat()), Err(io::ErrorKind::NotFound)]);
    assert_eq!(
        judge(&disk, path, anchor, Some(&token(7))),
        MissingPath::TargetGone
    );
}

/// A file below a linked folder that leads somewhere is judged where the
/// link leads: the empty mount point of an unmounted volume keeps it, and a
/// folder on the volume it was seen on that lacks it retires it.
#[test]
fn a_file_below_a_live_linked_folder_is_judged_where_the_link_leads() {
    let path = "/srv/fixture-media/Fixture Show/Season 01/episode.mkv";
    let anchor = "/srv/fixture-media";
    let season = "/srv/fixture-media/Fixture Show/Season 01";
    let script = |backend: &Scripted, mount_device: u64| {
        backend.fails("read_link", path, io::ErrorKind::NotFound);
        // `Season 01` is a link, not followed; followed it is a folder.
        backend.stats_in_turn(&p(season), &[Ok(link_stat()), Ok(dir_on(mount_device))]);
        backend.resolves_to(season, "/mnt/fixture-season");
    };

    // Linked straight to a mount point whose volume is not mounted: the
    // mount point is an empty folder on the system volume.
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    script(&backend, 1);
    backend.stat_is("/mnt/fixture-season", Ok(dir_on(1)));
    assert_eq!(
        judge(&disk, path, anchor, Some(&token(7))),
        MissingPath::Unavailable
    );

    // Linked to a folder on the volume the file was seen on, which no longer
    // holds it.
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    script(&backend, 7);
    backend.stat_is("/mnt/fixture-season", Ok(dir_on(7)));
    assert_eq!(
        judge(&disk, path, anchor, Some(&token(7))),
        MissingPath::TargetGone
    );
    assert_eq!(backend.calls_of("canonicalize"), 1);
}

/// A relative link target is read against the link's folder as resolved,
/// not as spelled: `..` climbs out of where the folder really is.
#[test]
fn a_relative_dead_link_is_judged_against_its_folder_s_real_place() {
    let link = "/srv/fixture-media/Fixture Movie/movie.mkv";
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.links_to(link, "../store/movie.mkv");
    // The movie folder is itself linked into the remote store.
    backend.resolves_to(
        "/srv/fixture-media/Fixture Movie",
        "/mnt/fixture-remote/movies/Fixture Movie",
    );
    backend.stat_is("/mnt/fixture-remote/movies/store", Ok(dir_on(7)));
    assert_eq!(
        judge(&disk, link, "/srv/fixture-media", Some(&token(7))),
        MissingPath::TargetGone
    );
    // Read against the spelled folder, the target would lie under the
    // library, which names no volume here.
    assert!(
        !backend
            .paths_of("stat")
            .iter()
            .any(|path| path.starts_with("/srv/fixture-media/store"))
    );
}

#[test]
fn a_file_below_a_folder_that_is_there_is_plainly_gone() {
    let path = "/srv/fixture-media/Fixture Show/Season 01/episode.mkv";
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.fails("read_link", path, io::ErrorKind::NotFound);
    backend.stat_is(SHOW, Ok(dir()));
    assert_eq!(
        judge(&disk, path, "/srv/fixture-media", Some(&token(7))),
        MissingPath::Gone
    );
}

#[test]
fn one_pass_reads_each_folder_above_dead_targets_once() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    for name in ["a", "b", "c"] {
        backend.links_to(
            &format!("/srv/fixture-media/Fixture Movie/{name}.mkv"),
            &format!("/mnt/fixture-remote/movies/gone/{name}.mkv"),
        );
    }
    backend.stat_is("/mnt/fixture-remote/movies", Ok(dir_on(7)));
    let seen = token(7);
    let mut pass = MissingPathPass::default();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    for name in ["a", "b", "c"] {
        let path = p(&format!("/srv/fixture-media/Fixture Movie/{name}.mkv"));
        assert_eq!(
            runtime.block_on(disk.judge_missing_path(
                &path,
                &p("/srv/fixture-media"),
                Some(&seen),
                &mut pass
            )),
            MissingPath::TargetGone
        );
    }
    let probed = |at: &str| {
        backend
            .paths_of("stat")
            .iter()
            .filter(|path| path.as_path() == Path::new(at))
            .count()
    };
    assert_eq!(probed("/mnt/fixture-remote/movies/gone"), 1);
    assert_eq!(probed("/mnt/fixture-remote/movies"), 1);
}

#[test]
fn removing_a_link_keeps_anything_that_is_not_one() {
    let (disk, backend) = owner(&ManualClock::at(at(0)));
    backend.stat_is("/srv/fixture-media/a", Ok(link_stat()));
    backend.stat_is("/srv/fixture-media/b", Ok(dir()));
    assert_eq!(
        disk.remove_link_blocking(&p("/srv/fixture-media/a"))
            .unwrap(),
        LinkRemoval::Removed
    );
    assert_eq!(
        disk.remove_link_blocking(&p("/srv/fixture-media/b"))
            .unwrap(),
        LinkRemoval::NotALink
    );
    assert_eq!(
        disk.remove_link_blocking(&p("/srv/fixture-media/c"))
            .unwrap(),
        LinkRemoval::AlreadyAbsent
    );
    assert_eq!(
        backend.paths_of("remove_file"),
        vec![p("/srv/fixture-media/a")]
    );
    assert!(backend.paths_of("remove_dir").is_empty());
}

#[cfg(any(unix, windows))]
mod on_disk {
    use super::*;
    use crate::links::{BuiltFolderRemoval, LinkResolution};
    use crate::{LinkFolderPlan, LinkSwap, LinkSwapNames, LinkSwapSettle};

    fn real() -> Disk {
        Disk::with_seams(Arc::new(SystemBackend), ManualClock::at(at(0)))
    }

    /// The disk with the fixture's library folder installed as a library
    /// root, so writes below it are judged.
    fn library(fixture: &Fixture) -> Disk {
        let disk = real();
        disk.set_volumes([(fixture.root.join("library"), VolumeClass::LibraryRoot)]);
        disk
    }

    /// How a fixture links a folder.
    #[derive(Clone, Copy)]
    enum FolderLink {
        Symbolic,
        /// A Windows junction, which needs no right to make.
        #[cfg(windows)]
        Junction,
    }

    /// Link the folder `target` at `link`. False where the platform refuses:
    /// Windows makes a symbolic link only with the right to.
    fn link_folder(target: &Path, link: &Path, how: FolderLink) -> bool {
        match how {
            #[cfg(unix)]
            FolderLink::Symbolic => std::os::unix::fs::symlink(target, link).is_ok(),
            #[cfg(windows)]
            FolderLink::Symbolic => std::os::windows::fs::symlink_dir(target, link).is_ok(),
            #[cfg(windows)]
            FolderLink::Junction => std::process::Command::new("cmd")
                .arg("/C")
                .arg("mklink")
                .arg("/J")
                .arg(link)
                .arg(target)
                .output()
                .is_ok_and(|done| done.status.success()),
        }
    }

    /// Link the file `target` at `link`, as [`link_folder`] links a folder.
    fn link_file(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        return std::os::unix::fs::symlink(target, link).is_ok();
        #[cfg(windows)]
        return std::os::windows::fs::symlink_file(target, link).is_ok();
    }

    /// A folder's own path, every link in it resolved, spelled as the disk
    /// spells a resolved path.
    fn resolved(path: &Path) -> PathBuf {
        std::fs::canonicalize(path).unwrap()
    }

    struct Fixture {
        _temp: tempfile::TempDir,
        root: PathBuf,
        target: PathBuf,
        link: PathBuf,
        names: LinkSwapNames,
        /// Whether this platform lets the fixture make links to files.
        file_links: bool,
    }

    /// A folder of synthetic files outside the library and a symbolic link
    /// to it in the library; `None` where links cannot be made.
    fn fixture() -> Option<Fixture> {
        fixture_with(FolderLink::Symbolic)
    }

    fn fixture_with(how: FolderLink) -> Option<Fixture> {
        let temp = tempfile::tempdir().unwrap();
        // Unix fixtures compare paths the disk resolved, so the root is
        // spelled resolved; a Windows root keeps the drive spelling a
        // junction is made with.
        #[cfg(unix)]
        let root = temp.path().canonicalize().unwrap();
        #[cfg(windows)]
        let root = temp.path().to_path_buf();
        let target = root.join("remote").join("Fixture Show");
        std::fs::create_dir_all(target.join("Season 01")).unwrap();
        std::fs::write(target.join("Season 01").join("episode.mkv"), b"fixture").unwrap();
        std::fs::create_dir_all(root.join("library")).unwrap();
        let link = root.join("library").join("Fixture Show");
        if !link_folder(&target, &link, how) {
            eprintln!("this platform refuses the fixture's folder link; skipped");
            return None;
        }
        let file_links = link_file(
            &target.join("Season 01").join("episode.mkv"),
            &root.join("probe.mkv"),
        );
        let names = LinkSwapNames {
            staging: root.join("library").join(".fixture-staging"),
            aside: root.join("library").join(".fixture-aside"),
        };
        Some(Fixture {
            _temp: temp,
            root,
            target,
            link,
            names,
            file_links,
        })
    }

    fn plan(fixture: &Fixture) -> LinkFolderPlan {
        LinkFolderPlan {
            folders: vec![rel("Season 01")],
            links: vec![(
                rel("Season 01/episode.mkv"),
                fixture.target.join(rel("Season 01/episode.mkv")),
            )],
        }
    }

    fn is_link(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
    }

    fn is_real_dir(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
    }

    fn absent(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_err()
    }

    fn converted(fixture: &Fixture) -> bool {
        is_real_dir(&fixture.link)
            && is_link(&fixture.link.join(rel("Season 01/episode.mkv")))
            && absent(&fixture.names.staging)
            && absent(&fixture.names.aside)
            && std::fs::read(fixture.target.join(rel("Season 01/episode.mkv"))).unwrap()
                == b"fixture"
    }

    fn untouched(fixture: &Fixture) -> bool {
        is_link(&fixture.link)
            && absent(&fixture.names.staging)
            && absent(&fixture.names.aside)
            && std::fs::read(fixture.target.join(rel("Season 01/episode.mkv"))).unwrap()
                == b"fixture"
    }

    /// Swap the fixture's folder link for a folder of links. Where files
    /// cannot be linked the swap says so and leaves the link as it is.
    fn swaps_its_link(fixture: &Fixture) {
        let raw = std::fs::read_link(&fixture.link).unwrap();
        // Converting under an installed root: the link's own folder is real,
        // so the names the swap makes are not refused.
        let swap = library(fixture).replace_link_with_folder_blocking(
            &fixture.link,
            &raw,
            &plan(fixture),
            &fixture.names,
        );
        if fixture.file_links {
            assert!(matches!(swap, LinkSwap::Replaced), "{swap:?}");
            assert!(converted(fixture));
        } else {
            assert!(matches!(swap, LinkSwap::LinksNotPossible), "{swap:?}");
            assert!(untouched(fixture));
        }
    }

    #[test]
    fn a_swap_replaces_the_link_with_a_folder_of_links() {
        let Some(fixture) = fixture() else {
            return;
        };
        swaps_its_link(&fixture);
    }

    #[test]
    fn a_swap_of_a_link_that_changed_leaves_it_as_it_is() {
        let Some(fixture) = fixture() else {
            return;
        };
        let swap = real().replace_link_with_folder_blocking(
            &fixture.link,
            Path::new("/elsewhere"),
            &plan(&fixture),
            &fixture.names,
        );
        assert!(matches!(swap, LinkSwap::LinkChanged), "{swap:?}");
        assert!(untouched(&fixture));
    }

    #[test]
    fn a_staging_folder_left_by_an_earlier_swap_stops_a_new_one() {
        let Some(fixture) = fixture() else {
            return;
        };
        std::fs::create_dir(&fixture.names.staging).unwrap();
        let raw = std::fs::read_link(&fixture.link).unwrap();
        let swap = real().replace_link_with_folder_blocking(
            &fixture.link,
            &raw,
            &plan(&fixture),
            &fixture.names,
        );
        assert!(matches!(swap, LinkSwap::Failed { .. }), "{swap:?}");
        assert!(is_link(&fixture.link));
        assert!(is_real_dir(&fixture.names.staging));
    }

    /// Build the staging folder a swap fills. False where files cannot be
    /// linked.
    fn fill_staging(fixture: &Fixture) -> bool {
        std::fs::create_dir_all(fixture.names.staging.join("Season 01")).unwrap();
        fixture.file_links
            && link_file(
                &fixture.target.join(rel("Season 01/episode.mkv")),
                &fixture.names.staging.join(rel("Season 01/episode.mkv")),
            )
    }

    #[test]
    fn settling_a_swap_cut_short_while_filling_undoes_it() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::Undone);
        assert!(untouched(&fixture));
    }

    #[test]
    fn settling_keeps_a_staging_folder_with_no_link_beside_it() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        std::fs::remove_file(&fixture.link).unwrap();
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::LeftAsIs);
        assert!(is_link(
            &fixture.names.staging.join(rel("Season 01/episode.mkv"))
        ));
    }

    #[test]
    fn settling_keeps_every_link_in_a_staging_folder_holding_anything_else() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        std::fs::write(fixture.names.staging.join("operator.txt"), b"kept").unwrap();
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::LeftAsIs);
        assert!(is_link(
            &fixture.names.staging.join(rel("Season 01/episode.mkv"))
        ));
        assert_eq!(
            std::fs::read(fixture.names.staging.join("operator.txt")).unwrap(),
            b"kept"
        );
        assert!(is_link(&fixture.link));
    }

    #[test]
    fn settling_a_swap_cut_short_after_setting_the_link_aside_puts_it_back() {
        let Some(fixture) = fixture() else {
            return;
        };
        std::fs::rename(&fixture.link, &fixture.names.aside).unwrap();
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::Undone);
        assert!(untouched(&fixture));
    }

    #[test]
    fn settling_a_swap_cut_short_between_the_renames_finishes_it() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        std::fs::rename(&fixture.link, &fixture.names.aside).unwrap();
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::Finished);
        assert!(converted(&fixture));
    }

    #[test]
    fn settling_a_swap_cut_short_inside_the_rename_fallback_finishes_it() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        std::fs::rename(&fixture.link, &fixture.names.aside).unwrap();
        // The fallback reserved the link's name with an empty folder.
        std::fs::create_dir(&fixture.link).unwrap();
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::Finished);
        assert!(converted(&fixture));
    }

    #[test]
    fn settling_keeps_a_folder_at_the_link_s_name_that_holds_anything() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        std::fs::rename(&fixture.link, &fixture.names.aside).unwrap();
        std::fs::create_dir(&fixture.link).unwrap();
        std::fs::write(fixture.link.join("operator.nfo"), b"kept").unwrap();
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::LeftAsIs);
        assert_eq!(
            std::fs::read(fixture.link.join("operator.nfo")).unwrap(),
            b"kept"
        );
        assert!(is_link(&fixture.names.aside));
        assert!(is_real_dir(&fixture.names.staging));
    }

    #[test]
    fn settling_a_swap_cut_short_before_removing_the_link_finishes_it() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        std::fs::rename(&fixture.link, &fixture.names.aside).unwrap();
        std::fs::rename(&fixture.names.staging, &fixture.link).unwrap();
        let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
        assert_eq!(settle, LinkSwapSettle::Finished);
        assert!(converted(&fixture));
    }

    #[test]
    fn clearing_a_built_folder_keeps_what_is_not_a_link_and_its_folders() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fill_staging(&fixture) {
            return;
        }
        std::fs::create_dir(fixture.names.staging.join("Extras")).unwrap();
        std::fs::write(
            fixture.names.staging.join(rel("Extras/operator.txt")),
            b"kept",
        )
        .unwrap();
        let removal = real().remove_links_and_empty_folders_blocking(&fixture.names.staging);
        let BuiltFolderRemoval::Kept { kept } = removal else {
            panic!("{removal:?}");
        };
        assert!(kept.contains(&fixture.names.staging.join(rel("Extras/operator.txt"))));
        assert!(kept.contains(&fixture.names.staging));
        assert!(absent(&fixture.names.staging.join("Season 01")));
        assert_eq!(
            std::fs::read(fixture.names.staging.join(rel("Extras/operator.txt"))).unwrap(),
            b"kept"
        );
        // Nothing behind a link was touched.
        assert_eq!(
            std::fs::read(fixture.target.join(rel("Season 01/episode.mkv"))).unwrap(),
            b"fixture"
        );
    }

    #[test]
    fn a_relative_link_resolves_against_its_own_resolved_folder() {
        let Some(fixture) = fixture() else {
            return;
        };
        // A link spelled relative to a folder reached through another link.
        let via = fixture.root.join("via");
        assert!(link_folder(
            &fixture.root.join("library"),
            &via,
            FolderLink::Symbolic
        ));
        let relative = fixture.root.join(rel("library/Relative Show"));
        assert!(link_folder(
            &rel("../remote/Fixture Show"),
            &relative,
            FolderLink::Symbolic
        ));
        let LinkResolution::Resolved(found) =
            real().resolve_link_blocking(&via.join("Relative Show"))
        else {
            panic!("not resolved");
        };
        assert_eq!(found.raw, rel("../remote/Fixture Show"));
        assert_eq!(found.spelled, resolved(&fixture.target));
        assert_eq!(found.resolved, resolved(&fixture.target));
        assert_eq!(found.kind, EntryKind::Directory);
        assert!(found.spelling_resolves_alike);

        // A link to nothing leads nowhere.
        let dead = fixture.root.join(rel("library/Dead Show"));
        assert!(link_folder(
            &fixture.root.join(rel("remote/Gone Show")),
            &dead,
            FolderLink::Symbolic
        ));
        assert!(matches!(
            real().resolve_link_blocking(&dead),
            LinkResolution::LeadsNowhere { .. }
        ));
        assert!(matches!(
            real().resolve_link_blocking(&fixture.target),
            LinkResolution::NotALink
        ));
    }

    #[test]
    fn a_folder_moves_onto_a_free_name_and_never_over_one() {
        let Some(fixture) = fixture() else {
            return;
        };
        let disk = real();
        let source = fixture.root.join(rel("library/folder"));
        std::fs::create_dir(&source).unwrap();
        disk.move_folder_to_free_name_blocking(&source, &fixture.root.join(rel("library/moved")))
            .unwrap();
        assert!(is_real_dir(&fixture.root.join(rel("library/moved"))));
        std::fs::create_dir(&source).unwrap();
        let error = disk
            .move_folder_to_free_name_blocking(&source, &fixture.root.join(rel("library/moved")))
            .unwrap_err();
        assert!(error.left().is_none());
        assert!(is_real_dir(&source));
    }

    /// A relative path from its `/`-separated spelling, one component each.
    fn rel(spelled: &str) -> PathBuf {
        spelled.split('/').collect()
    }

    #[test]
    fn removing_a_folder_link_keeps_what_it_leads_to() {
        let Some(fixture) = fixture() else {
            return;
        };
        assert_eq!(
            real().remove_link_blocking(&fixture.link).unwrap(),
            LinkRemoval::Removed
        );
        assert!(absent(&fixture.link));
        assert_eq!(
            std::fs::read(fixture.target.join(rel("Season 01/episode.mkv"))).unwrap(),
            b"fixture"
        );
    }

    fn moving(replace: Replace) -> Placement {
        Placement {
            method: Method::Move,
            fallback: Fallback::None,
            replace,
            verify: Verify::Quick,
            parents: Parents::Create,
        }
    }

    /// Every file and folder of the fixture's link target, with its bytes.
    fn target_tree(fixture: &Fixture) -> Vec<(PathBuf, Option<Vec<u8>>)> {
        let mut tree = Vec::new();
        let mut folders = vec![fixture.target.clone()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                let at = path.strip_prefix(&fixture.target).unwrap().to_path_buf();
                if path.is_dir() {
                    folders.push(path);
                    tree.push((at, None));
                } else {
                    tree.push((at, Some(std::fs::read(&path).unwrap())));
                }
            }
        }
        tree.sort();
        tree
    }

    /// Placements, folders and writes into a title folder that is a link
    /// below the library root are refused with nothing written through it.
    fn refuses_writes_behind(fixture: &Fixture) {
        let disk = library(fixture);
        let before = target_tree(fixture);
        let incoming = fixture.root.join("incoming");
        std::fs::create_dir_all(&incoming).unwrap();
        let source = incoming.join("episode-two.mkv");
        std::fs::write(&source, b"incoming").unwrap();
        let inside = fixture.link.join(rel("Season 01/episode-two.mkv"));
        let season = fixture.link.join("Season 02");

        let placed = disk
            .place_blocking(&source, &inside, moving(Replace::Never))
            .expect_err("behind a link");
        assert_eq!(placed.refused, Refused::LinkNotFollowed);
        let placed = disk
            .place_blocking(
                &source,
                &season.join("episode-three.mkv"),
                moving(Replace::Never),
            )
            .expect_err("behind a link");
        assert_eq!(placed.refused, Refused::LinkNotFollowed);
        let made = disk.create_dir_blocking(&season, Parents::Create);
        assert_eq!(made.unwrap_err().reason(), reason::DISK_LINK_NOT_FOLLOWED);
        let written = disk.write_durable_blocking(
            &fixture.link.join("tvshow.nfo"),
            b"nfo",
            Replace::Allowed,
            Access::Default,
        );
        assert_eq!(
            written.unwrap_err().reason(),
            reason::DISK_LINK_NOT_FOLLOWED
        );
        let moved = disk.move_replacing_blocking(&source, &inside);
        assert_eq!(moved.unwrap_err().reason(), reason::DISK_LINK_NOT_FOLLOWED);

        assert_eq!(target_tree(fixture), before);
        assert_eq!(std::fs::read(&source).unwrap(), b"incoming");
        assert!(is_link(&fixture.link));
    }

    #[test]
    fn nothing_is_written_behind_a_linked_title_folder() {
        let Some(fixture) = fixture() else {
            return;
        };
        refuses_writes_behind(&fixture);
    }

    /// Once converted, the same title folder takes the placement.
    #[test]
    fn a_converted_title_folder_takes_placements() {
        let Some(fixture) = fixture() else {
            return;
        };
        if !fixture.file_links {
            return;
        }
        swaps_its_link(&fixture);
        let source = fixture.root.join("episode-two.mkv");
        std::fs::write(&source, b"incoming").unwrap();
        let dest = fixture.link.join(rel("Season 02/episode-two.mkv"));
        library(&fixture)
            .place_blocking(&source, &dest, moving(Replace::Never))
            .expect("placed");
        assert_eq!(std::fs::read(&dest).unwrap(), b"incoming");
        assert!(absent(&fixture.target.join("Season 02")));
    }

    /// A library root that is itself a link, and a file that is a link in a
    /// real folder, still take placements.
    #[test]
    fn a_linked_root_and_a_linked_file_in_a_real_folder_take_placements() {
        let Some(fixture) = fixture() else {
            return;
        };
        let real_root = fixture.root.join("real-root");
        std::fs::create_dir_all(real_root.join("Fixture Film")).unwrap();
        let linked_root = fixture.root.join("linked-root");
        assert!(link_folder(&real_root, &linked_root, FolderLink::Symbolic));
        let disk = real();
        disk.set_volumes([(linked_root.clone(), VolumeClass::LibraryRoot)]);
        let source = fixture.root.join("film.mkv");
        std::fs::write(&source, b"film").unwrap();
        let dest = linked_root.join(rel("Fixture Film/film.mkv"));
        disk.place_blocking(&source, &dest, moving(Replace::Never))
            .expect("placed under a linked root");
        assert_eq!(
            std::fs::read(real_root.join(rel("Fixture Film/film.mkv"))).unwrap(),
            b"film"
        );

        if !fixture.file_links {
            return;
        }
        let elsewhere = fixture.root.join("elsewhere.mkv");
        std::fs::write(&elsewhere, b"elsewhere").unwrap();
        let linked_file = linked_root.join(rel("Fixture Film/linked.mkv"));
        assert!(link_file(&elsewhere, &linked_file));
        let replacement = fixture.root.join("replacement.mkv");
        std::fs::write(&replacement, b"replacement").unwrap();
        disk.place_blocking(&replacement, &linked_file, moving(Replace::Allowed))
            .expect("the linked file is replaced");
        assert!(!is_link(&linked_file));
        assert_eq!(std::fs::read(&linked_file).unwrap(), b"replacement");
        assert_eq!(std::fs::read(&elsewhere).unwrap(), b"elsewhere");
    }

    /// A real title folder spelled in another letter case, on a volume
    /// that folds case, takes placements: no link is on the way. Skipped
    /// where the temporary volume keeps case.
    #[test]
    fn a_real_folder_spelled_in_another_case_takes_placements() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap().join("library");
        std::fs::create_dir_all(root.join("Fixture Show")).unwrap();
        let other_case = root.join("FIXTURE SHOW");
        if std::fs::symlink_metadata(&other_case).is_err() {
            eprintln!("the temporary volume keeps letter case; skipped");
            return;
        }
        let disk = real();
        disk.set_volumes([(root.clone(), VolumeClass::LibraryRoot)]);
        let source = temp.path().join("episode.mkv");
        std::fs::write(&source, b"episode").unwrap();
        let dest = other_case.join(rel("Season 01/episode.mkv"));
        disk.place_blocking(&source, &dest, moving(Replace::Never))
            .expect("placed into the real folder");
        assert_eq!(
            std::fs::read(root.join(rel("Fixture Show/Season 01/episode.mkv"))).unwrap(),
            b"episode"
        );
    }

    #[cfg(windows)]
    mod junctions {
        use super::*;

        #[test]
        fn nothing_is_written_behind_a_junction_title_folder() {
            refuses_writes_behind(&junction());
        }

        fn junction() -> Fixture {
            fixture_with(FolderLink::Junction).expect("a junction needs no right to make")
        }

        #[test]
        fn removing_a_junction_keeps_what_it_leads_to() {
            let fixture = junction();
            assert_eq!(
                real().remove_link_blocking(&fixture.link).unwrap(),
                LinkRemoval::Removed
            );
            assert!(absent(&fixture.link));
            assert_eq!(
                std::fs::read(fixture.target.join(rel("Season 01/episode.mkv"))).unwrap(),
                b"fixture"
            );
        }

        #[test]
        fn a_swap_replaces_a_junction_with_a_folder_of_links() {
            swaps_its_link(&junction());
        }

        #[test]
        fn settling_a_junction_swap_cut_short_after_setting_it_aside_puts_it_back() {
            let fixture = junction();
            std::fs::rename(&fixture.link, &fixture.names.aside).unwrap();
            let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
            assert_eq!(settle, LinkSwapSettle::Undone);
            assert!(untouched(&fixture));
        }

        #[test]
        fn settling_a_junction_swap_cut_short_between_the_renames_finishes_it() {
            let fixture = junction();
            if !fill_staging(&fixture) {
                return;
            }
            std::fs::rename(&fixture.link, &fixture.names.aside).unwrap();
            let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
            assert_eq!(settle, LinkSwapSettle::Finished);
            assert!(converted(&fixture));
        }

        #[test]
        fn settling_a_junction_swap_cut_short_while_filling_undoes_it() {
            let fixture = junction();
            if !fill_staging(&fixture) {
                return;
            }
            let settle = real().settle_link_swap_blocking(&fixture.link, &fixture.names);
            assert_eq!(settle, LinkSwapSettle::Undone);
            assert!(untouched(&fixture));
        }
    }
}
