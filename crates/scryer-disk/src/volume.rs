//! Which configured root a path belongs to, and how the owner treats it.
//!
//! Resolution is pure path arithmetic over the installed roots: no
//! filesystem call. A path under no configured root is [`VolumeClass::AppData`]:
//! passed straight through, never cached, never bounded by a timeout, so the
//! owner works before any root is configured and without an async runtime.
//!
//! What the owner learns about a root's filesystem by watching it answer
//! (an exclusive rename it does not offer, say) is kept per root here, so the
//! next operation goes straight to what works. Callers never see it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The kinds of configured root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VolumeClass {
    LibraryRoot,
    DownloadFolder,
    RecycleBin,
    /// Anything not under a configured root: the database directory, logs,
    /// caches, temporary files.
    AppData,
}

/// How the owner treats paths of one class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VolumeTraits {
    /// Readings may be kept for [`super::cache::DISK_STAT_REUSE`] and seeded
    /// by listings.
    pub cacheable: bool,
    /// Bound on one read from the async forms. A timed-out read is recorded
    /// as unreachable.
    pub probe_timeout: Option<Duration>,
}

/// Bound on one read of a configured root, the same bound a capacity sample
/// of a root gets: long enough for a slow share, short enough that a dead
/// mount does not hold a request.
const ROOT_PROBE_TIMEOUT: Duration = super::capacity::STORAGE_CAPACITY_SAMPLE_TIMEOUT;

impl VolumeClass {
    pub(crate) fn traits(self) -> VolumeTraits {
        match self {
            Self::LibraryRoot | Self::DownloadFolder | Self::RecycleBin => VolumeTraits {
                cacheable: true,
                probe_timeout: Some(ROOT_PROBE_TIMEOUT),
            },
            Self::AppData => VolumeTraits {
                cacheable: false,
                probe_timeout: None,
            },
        }
    }
}

/// Behaviour learned from a root's answers.
#[derive(Debug, Default)]
pub(crate) struct Learned {
    /// The filesystem answered an exclusive rename with "unsupported".
    pub no_exclusive_rename: AtomicBool,
    /// Whether the root's listings report a link as a regular file, once
    /// the root answered the question.
    pub links_hidden: std::sync::OnceLock<bool>,
    /// For tests: listings under the root show links as regular files, and
    /// reads of a listed entry's own kind and reads through links are
    /// counted.
    #[cfg(any(test, feature = "test-support"))]
    pub links_listed_as_files: AtomicBool,
    #[cfg(any(test, feature = "test-support"))]
    pub own_kind_reads: std::sync::atomic::AtomicUsize,
    #[cfg(any(test, feature = "test-support"))]
    pub followed_reads: std::sync::atomic::AtomicUsize,
    /// Reads that outlived their bound and have not answered yet.
    stuck: Mutex<Stuck>,
    /// A trial read is out while the root is suspect.
    trial: AtomicBool,
}

#[derive(Debug, Default)]
struct Stuck {
    /// Timed-out reads per path, still out.
    paths: HashMap<PathBuf, usize>,
    /// A read under the root timed out and no read under it has answered
    /// since. While set, async reads are refused but for one trial at a time,
    /// so a dead mount holds at most a few blocking threads, not one per call.
    suspect: bool,
}

impl Learned {
    fn stuck(&self) -> std::sync::MutexGuard<'_, Stuck> {
        self.stuck
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// A read of `key` timed out and has not answered.
    pub(crate) fn is_stuck(&self, key: &Path) -> bool {
        self.stuck().paths.contains_key(key)
    }

    /// Whether an async read may go out now: `Some(false)` for an ordinary
    /// read, `Some(true)` for the root's one trial while it is suspect, and
    /// `None` when it must be refused.
    pub(crate) fn admit(&self) -> Option<bool> {
        let stuck = self.stuck();
        if !stuck.suspect {
            return Some(false);
        }
        self.trial
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
            .then_some(true)
    }

    #[cfg(test)]
    pub(crate) fn is_clear(&self) -> bool {
        let stuck = self.stuck();
        stuck.paths.is_empty() && !stuck.suspect && !self.trial.load(Ordering::SeqCst)
    }
}

/// One admitted async read under a root, which reports how it ended.
#[derive(Debug)]
pub(crate) struct Ticket {
    learned: Arc<Learned>,
    key: PathBuf,
    trial: bool,
    /// Both flags change only under the root's `stuck` lock, so a timeout and
    /// an answer racing each other leave the record consistent.
    answered: AtomicBool,
    counted: AtomicBool,
}

impl Ticket {
    pub(crate) fn new(learned: Arc<Learned>, key: PathBuf, trial: bool) -> Arc<Self> {
        Arc::new(Self {
            learned,
            key,
            trial,
            answered: AtomicBool::new(false),
            counted: AtomicBool::new(false),
        })
    }

    /// The caller stopped waiting. Unless the read answered in the meantime,
    /// it is recorded as still out and the root becomes suspect.
    pub(crate) fn timed_out(&self) {
        let mut stuck = self.learned.stuck();
        if self.answered.load(Ordering::SeqCst) {
            return;
        }
        *stuck.paths.entry(self.key.clone()).or_default() += 1;
        stuck.suspect = true;
        self.counted.store(true, Ordering::SeqCst);
    }

    /// The read returned, however late: the root answers again.
    pub(crate) fn answered(&self) {
        let mut stuck = self.learned.stuck();
        self.answered.store(true, Ordering::SeqCst);
        if self.counted.load(Ordering::SeqCst)
            && let Some(count) = stuck.paths.get_mut(&self.key)
        {
            *count -= 1;
            if *count == 0 {
                stuck.paths.remove(&self.key);
            }
        }
        stuck.suspect = false;
        if self.trial {
            self.learned.trial.store(false, Ordering::SeqCst);
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Volume {
    pub root: PathBuf,
    pub class: VolumeClass,
    pub learned: Arc<Learned>,
    /// The root with every link resolved, once a write below it asked:
    /// taken again for each install, and again when a write's folder does not
    /// match it.
    pub resolved: Arc<Mutex<Option<PathBuf>>>,
}

/// The installed roots.
#[derive(Debug, Default)]
pub(crate) struct Volumes {
    roots: Vec<Volume>,
}

impl Volumes {
    /// Roots carry over what was learned about them when they are installed
    /// again unchanged.
    pub(crate) fn replaced(&self, roots: Vec<(PathBuf, VolumeClass)>) -> Self {
        let roots = roots
            .into_iter()
            .filter(|(root, _)| !root.is_empty())
            .map(|(root, class)| {
                let learned = self
                    .roots
                    .iter()
                    .find(|volume| volume.root == root)
                    .map_or_default(|volume| volume.learned.clone());
                Volume {
                    root,
                    class,
                    learned,
                    resolved: Arc::default(),
                }
            })
            .collect();
        Self { roots }
    }

    /// The most specific configured root containing `path`, or `None` for an
    /// application-data path.
    pub(crate) fn resolve(&self, path: &Path) -> Option<&Volume> {
        self.roots
            .iter()
            .filter(|volume| path_is_under_configured_root(path, &volume.root))
            .max_by_key(|volume| volume.root.components().count())
    }

    /// What has been learned about the root `path` is under, if any.
    pub(crate) fn learned(&self, path: &Path) -> Option<Arc<Learned>> {
        self.resolve(path).map(|volume| volume.learned.clone())
    }

    pub(crate) fn class_of(&self, path: &Path) -> VolumeClass {
        self.resolve(path)
            .map_or(VolumeClass::AppData, |volume| volume.class)
    }

    pub(crate) fn note_no_exclusive_rename(&self, path: &Path) {
        if let Some(volume) = self.resolve(path) {
            volume
                .learned
                .no_exclusive_rename
                .store(true, Ordering::Relaxed);
        }
    }

    pub(crate) fn lacks_exclusive_rename(&self, path: &Path) -> bool {
        self.resolve(path)
            .is_some_and(|volume| volume.learned.no_exclusive_rename.load(Ordering::Relaxed))
    }
}

#[cfg(not(windows))]
fn contains_non_windows_separator_ambiguity(path: &Path) -> bool {
    path.components().any(|component| match component {
        std::path::Component::Normal(segment) => segment.to_string_lossy().contains('\\'),
        std::path::Component::Prefix(prefix) => prefix.as_os_str().to_string_lossy().contains('\\'),
        _ => false,
    })
}

pub fn path_is_under_configured_root(path: &Path, root: &Path) -> bool {
    #[cfg(not(windows))]
    if contains_non_windows_separator_ambiguity(path)
        || contains_non_windows_separator_ambiguity(root)
    {
        return false;
    }

    crate::stored_paths::stored_path_is_lexically_within_folder(
        &crate::stored_paths::path_to_stored_string(root),
        &crate::stored_paths::path_to_stored_string(path),
    )
}

/// The root folder of each drive this Windows machine has, in letter order.
/// Reads no drive, so an empty or disconnected one costs nothing.
#[cfg(windows)]
pub fn drive_roots() -> Vec<PathBuf> {
    // SAFETY: the call takes no arguments and only returns a bit mask.
    let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
    drives_in_mask(mask)
}

/// The drive roots of a mask whose lowest bit is drive A.
#[cfg(any(windows, test))]
fn drives_in_mask(mask: u32) -> Vec<PathBuf> {
    ('A'..='Z')
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, letter)| PathBuf::from(format!("{letter}:\\")))
        .collect()
}

/// The roots to install for these library roots and this custom recycle bin,
/// each by its role.
pub fn configured_volumes(
    library_roots: Vec<String>,
    recycle_bin: Option<String>,
) -> Vec<(PathBuf, VolumeClass)> {
    library_roots
        .into_iter()
        .map(|root| {
            let root = crate::stored_paths::stored_path_to_path_buf(&root);
            (root, VolumeClass::LibraryRoot)
        })
        .chain(recycle_bin.map(|bin| (PathBuf::from(bin), VolumeClass::RecycleBin)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_set_bit_is_one_drive_in_letter_order() {
        assert_eq!(
            drives_in_mask((1 << 0) | (1 << 2) | (1 << 25)),
            ["A:\\", "C:\\", "Z:\\"].map(PathBuf::from)
        );
        assert!(drives_in_mask(0).is_empty());
    }

    #[test]
    fn library_roots_and_a_custom_bin_are_installed_by_role() {
        assert_eq!(
            configured_volumes(
                vec!["/srv/fixture-media".into(), "/srv/fixture-films".into()],
                Some("/srv/fixture-bin".into()),
            ),
            vec![
                ("/srv/fixture-media".into(), VolumeClass::LibraryRoot),
                ("/srv/fixture-films".into(), VolumeClass::LibraryRoot),
                ("/srv/fixture-bin".into(), VolumeClass::RecycleBin),
            ]
        );
        assert!(configured_volumes(Vec::new(), None).is_empty());
    }

    fn volumes() -> Volumes {
        Volumes::default().replaced(vec![
            ("/srv/fixture-media".into(), VolumeClass::LibraryRoot),
            (
                "/srv/fixture-media/.recycle".into(),
                VolumeClass::RecycleBin,
            ),
            ("/srv/fixture-downloads".into(), VolumeClass::DownloadFolder),
        ])
    }

    #[test]
    fn a_path_resolves_to_the_most_specific_root() {
        let volumes = volumes();
        assert_eq!(
            volumes.class_of(Path::new("/srv/fixture-media/Invented Show/S01")),
            VolumeClass::LibraryRoot
        );
        assert_eq!(
            volumes.class_of(Path::new("/srv/fixture-media/.recycle/old.mkv")),
            VolumeClass::RecycleBin
        );
        assert_eq!(
            volumes.class_of(Path::new("/srv/fixture-downloads/job")),
            VolumeClass::DownloadFolder
        );
        assert_eq!(
            volumes.class_of(Path::new("/srv/fixture-media-sibling/x")),
            VolumeClass::AppData
        );
        assert_eq!(
            volumes.class_of(Path::new("/var/lib/invented-app/scryer.db")),
            VolumeClass::AppData
        );
    }

    #[test]
    fn with_no_roots_everything_is_app_data() {
        let volumes = Volumes::default();
        assert_eq!(
            volumes.class_of(Path::new("/srv/fixture-media/x")),
            VolumeClass::AppData
        );
        assert!(!VolumeClass::AppData.traits().cacheable);
        assert_eq!(VolumeClass::AppData.traits().probe_timeout, None);
    }

    #[test]
    fn learned_behaviour_survives_reinstalling_a_root() {
        let first = volumes();
        first.note_no_exclusive_rename(Path::new("/srv/fixture-media/a"));
        let second = first.replaced(vec![
            ("/srv/fixture-media".into(), VolumeClass::LibraryRoot),
            ("/srv/fixture-other".into(), VolumeClass::LibraryRoot),
        ]);
        assert!(second.lacks_exclusive_rename(Path::new("/srv/fixture-media/b")));
        assert!(!second.lacks_exclusive_rename(Path::new("/srv/fixture-other/b")));
        // Application data learns nothing: it has no root to keep it on.
        second.note_no_exclusive_rename(Path::new("/tmp/invented"));
        assert!(!second.lacks_exclusive_rename(Path::new("/tmp/invented")));
    }
}
