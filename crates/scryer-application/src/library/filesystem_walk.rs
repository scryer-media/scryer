use std::collections::{HashMap, HashSet};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use crate::disk::{Disk, DiskError, EntryKind, ListedFile, PathFault, PathFaultCause};
use crate::fs_safety::share_fault_reason;
use crate::{AppError, AppResult};
use scryer_domain::is_standalone_video_file as is_video_file;

/// How many times a directory that reads back with zero entries is re-read
/// before the empty listing is accepted as the truth.
const EMPTY_DIRECTORY_READ_ATTEMPTS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WalkEntryKind {
    Directory { via_symlink: bool },
    File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WalkFilterPolicy {
    None,
    LibraryScanJunkOnly,
    EpisodicTitleScan,
    MovieTitleScan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WalkFilePolicy {
    All,
    SupportedVideoOnly,
    SupportedVideoAndNfo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkReadBehavior {
    Fail,
    SkipUnreadableSubdirectories,
}

#[derive(Clone, Debug, Default)]
pub struct WalkedDirectory {
    pub path: PathBuf,
    pub subdirs: Vec<PathBuf>,
    pub files: Vec<PathBuf>,
    pub filenames_lower: HashSet<String>,
    /// The size and modification time the listing itself carried, by file: a
    /// network share's does. Empty for a local folder.
    pub listed: HashMap<PathBuf, ListedFile>,
    symlinked_subdirs: HashSet<PathBuf>,
}

/// Why a walk ended early.
#[derive(Debug, thiserror::Error)]
pub(crate) enum WalkFailure {
    /// A folder, or an entry in it, could not be read.
    #[error("repository: {message}")]
    Unread {
        message: String,
        cause: PathFaultCause,
        /// Whether a network share, connected or not, holds it.
        on_share: bool,
    },
    /// The visitor stopped the walk with an error of its own.
    #[error(transparent)]
    Stopped(#[from] AppError),
}

impl WalkFailure {
    fn unread(what: &str, path: &Path, error: DiskError) -> Self {
        let message = format!("{what} {}: {}", path.display(), error.words());
        let cause = PathFault::of(error.into()).cause();
        Self::Unread {
            message,
            cause,
            on_share: cause == PathFaultCause::ShareNotConnected
                || Disk::process().is_on_network_share(path),
        }
    }

    /// Why nothing was learned of a folder, when that is what failed.
    pub(crate) fn cause(&self) -> Option<PathFaultCause> {
        match self {
            Self::Unread { cause, .. } => Some(*cause),
            Self::Stopped(_) => None,
        }
    }
}

impl From<WalkFailure> for AppError {
    fn from(failure: WalkFailure) -> Self {
        match failure {
            WalkFailure::Unread {
                message,
                cause,
                on_share: true,
            } => Self::validation_refused(share_fault_reason(cause), message),
            WalkFailure::Unread { message, .. } => Self::Repository(message),
            WalkFailure::Stopped(error) => error,
        }
    }
}

/// The linked folders a walk listed, outermost only: a link inside a linked
/// folder is reproduced with the folder that holds it.
#[derive(Clone, Debug, Default)]
pub struct LinkedSubdirs(Vec<PathBuf>);

impl LinkedSubdirs {
    /// Keep the linked folders `walked` listed. Reads nothing.
    pub fn note(&mut self, walked: &WalkedDirectory) {
        self.0.extend(walked.symlinked_subdirs.iter().cloned());
    }

    /// The linked folders noted, sorted, without those inside another.
    pub fn into_outermost(mut self) -> Vec<PathBuf> {
        self.0.sort();
        self.0.dedup();
        let mut outermost: Vec<PathBuf> = Vec::with_capacity(self.0.len());
        for path in self.0 {
            // Sorted by component, a folder's descendants follow it at once.
            if !outermost.last().is_some_and(|kept| path.starts_with(kept)) {
                outermost.push(path);
            }
        }
        outermost
    }
}

#[derive(Clone, Debug)]
pub struct FilesystemWalker {
    read_behavior: WalkReadBehavior,
    filter_policy: WalkFilterPolicy,
    file_policy: WalkFilePolicy,
    max_depth: Option<usize>,
    follow_symlinked_directories: bool,
    confine_to_root: bool,
    files_by_name: bool,
}

impl Default for FilesystemWalker {
    fn default() -> Self {
        Self::new()
    }
}

impl FilesystemWalker {
    pub fn new() -> Self {
        Self {
            read_behavior: WalkReadBehavior::Fail,
            filter_policy: WalkFilterPolicy::None,
            file_policy: WalkFilePolicy::All,
            max_depth: None,
            follow_symlinked_directories: true,
            confine_to_root: false,
            files_by_name: false,
        }
    }

    pub fn skip_unreadable_subdirectories(mut self) -> Self {
        self.read_behavior = WalkReadBehavior::SkipUnreadableSubdirectories;
        self
    }

    pub fn skip_library_scan_junk(mut self) -> Self {
        self.filter_policy = WalkFilterPolicy::LibraryScanJunkOnly;
        self
    }

    pub fn skip_episodic_scan_junk_and_trailers(mut self) -> Self {
        self.filter_policy = WalkFilterPolicy::EpisodicTitleScan;
        self
    }

    pub fn skip_movie_scan_junk_and_extras(mut self) -> Self {
        self.filter_policy = WalkFilterPolicy::MovieTitleScan;
        self
    }

    pub fn supported_video_files_only(mut self) -> Self {
        self.file_policy = WalkFilePolicy::SupportedVideoOnly;
        self
    }

    pub fn supported_video_and_nfo_files(mut self) -> Self {
        self.file_policy = WalkFilePolicy::SupportedVideoAndNfo;
        self
    }

    pub fn max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = Some(max_depth);
        self
    }

    pub fn skip_symlinked_directories(mut self) -> Self {
        self.follow_symlinked_directories = false;
        self
    }

    /// Follow symlinked directories only when their canonical targets remain
    /// within the canonical walk root.
    pub fn confine_to_root(mut self) -> Self {
        self.confine_to_root = true;
        self
    }

    /// Take a listed regular file whose name says it is a file as a file,
    /// without reading it, where the folder's listings hide links. A link so
    /// named, a dead one included, is then listed as a file; only a name that
    /// could be a linked folder is read. For library scans, which judge
    /// a file they cannot read with the files they did not find.
    pub fn decide_files_by_name(mut self) -> Self {
        self.files_by_name = true;
        self
    }

    pub fn list_child_directories(&self, root: &Path) -> AppResult<Vec<PathBuf>> {
        let mut deduped = Vec::new();
        self.visit_child_directories(root, |path| {
            deduped.push(path);
            Ok(())
        })?;
        deduped.sort();

        Ok(deduped)
    }

    pub fn visit_child_directories<F>(&self, root: &Path, mut visitor: F) -> AppResult<()>
    where
        F: FnMut(PathBuf) -> AppResult<()>,
    {
        let listing = self.read_directory(root)?;
        let symlinked_subdirs = listing.symlinked_subdirs.clone();
        let subdirs = listing.subdirs;
        let root_visit_key = canonical(root)?;
        let mut seen = HashSet::new();

        for path in subdirs {
            let visit_key =
                visit_key_for_child(&root_visit_key, &path, symlinked_subdirs.contains(&path))?;
            if seen.insert(visit_key) {
                visitor(path)?;
            }
        }

        Ok(())
    }

    pub fn walk_with<F>(&self, root: &Path, visitor: F) -> AppResult<()>
    where
        F: FnMut(WalkedDirectory) -> AppResult<bool>,
    {
        Ok(self.walk_with_keeping_cause(root, visitor)?)
    }

    fn walk_with_keeping_cause<F>(&self, root: &Path, mut visitor: F) -> Result<(), WalkFailure>
    where
        F: FnMut(WalkedDirectory) -> AppResult<bool>,
    {
        let root_visit_key = canonical(root)?;
        let mut stack = vec![(root.to_path_buf(), root_visit_key.clone(), 0usize)];
        let mut visited = HashSet::new();
        let mut has_visited_root = false;

        while let Some((dir, visit_key, depth)) = stack.pop() {
            if !visited.insert(visit_key.clone()) {
                continue;
            }

            let mut listing = match self.read_directory(&dir) {
                Ok(listing) => listing,
                Err(error)
                    if has_visited_root
                        && self.read_behavior == WalkReadBehavior::SkipUnreadableSubdirectories =>
                {
                    tracing::warn!(
                        path = %dir.display(),
                        error = %error,
                        "skipping unreadable path during filesystem walk"
                    );
                    continue;
                }
                Err(error) => return Err(error),
            };

            has_visited_root = true;
            self.apply_walk_filter(root, &mut listing);
            if self.max_depth.is_none_or(|max_depth| depth < max_depth) {
                stack.extend(
                    listing
                        .subdirs
                        .iter()
                        .rev()
                        .filter(|path| {
                            self.follow_symlinked_directories
                                || !listing.symlinked_subdirs.contains(*path)
                        })
                        .cloned()
                        .filter_map(|path| {
                            let child_visit_key = visit_key_for_child(
                                &visit_key,
                                &path,
                                listing.symlinked_subdirs.contains(&path),
                            )
                            .unwrap_or_else(|_| path.clone());
                            (!self.confine_to_root || child_visit_key.starts_with(&root_visit_key))
                                .then_some((path, child_visit_key, depth.saturating_add(1)))
                        }),
                );
            }
            if !visitor(listing)? {
                return Ok(());
            }
        }

        Ok(())
    }

    pub fn walk(&self, root: &Path) -> AppResult<Vec<WalkedDirectory>> {
        Ok(self.walk_keeping_cause(root)?)
    }

    /// [`Self::walk`], with the cause kept of a folder that could not be read.
    pub(crate) fn walk_keeping_cause(
        &self,
        root: &Path,
    ) -> Result<Vec<WalkedDirectory>, WalkFailure> {
        let mut walked = Vec::new();
        self.walk_with_keeping_cause(root, |listing| {
            walked.push(listing);
            Ok(true)
        })?;
        Ok(walked)
    }

    /// Read a directory, treating a zero-entry listing as unverified.
    ///
    /// A successful `read_dir` that yields no entries at all is not proof that
    /// the directory is empty. Docker Desktop's shared-folder mount answers a
    /// readdir under concurrent load with an empty listing and no error, which
    /// made whole show folders look like they held neither seasons nor files.
    /// An empty listing is therefore re-read a bounded number of times before
    /// it is accepted; a genuinely empty directory only costs the extra
    /// readdirs.
    fn read_directory(&self, dir: &Path) -> Result<WalkedDirectory, WalkFailure> {
        let mut attempt = 1usize;
        loop {
            let (listing, entry_count) = self.read_directory_once(dir)?;
            if entry_count > 0 {
                if attempt > 1 {
                    tracing::warn!(
                        path = %dir.display(),
                        attempt,
                        entries = entry_count,
                        "directory listing was empty on an earlier read; a re-read returned entries"
                    );
                }
                return Ok(listing);
            }
            if attempt >= EMPTY_DIRECTORY_READ_ATTEMPTS {
                return Ok(listing);
            }
            attempt = attempt.saturating_add(1);
        }
    }

    /// One `read_dir` pass, returning the listing and the number of raw
    /// directory entries it saw before any policy filtering.
    fn read_directory_once(&self, dir: &Path) -> Result<(WalkedDirectory, usize), WalkFailure> {
        let disk = Disk::process();
        let mut entries = Vec::new();
        let mut listed = HashMap::new();
        let mut failure = None;
        disk.visit_blocking(dir, |entry| {
            let kind = match entry {
                Ok(entry) => match entry.kind_by_name_first(|path| {
                    self.files_by_name && crate::library::discovery::link_name_is_a_file(path)
                }) {
                    Ok(kind) => {
                        let facts = entry.listed_file();
                        let path = entry.into_path();
                        if let Some(facts) = facts
                            && self.should_include_file(&path)
                        {
                            listed.insert(path.clone(), facts);
                        }
                        Ok((path, kind))
                    }
                    Err(error) => Err((
                        "failed to inspect filesystem entry",
                        entry.into_path(),
                        error,
                    )),
                },
                Err(error) => Err(("failed to read entry in", dir.to_path_buf(), error)),
            };
            match kind {
                Ok(entry) => {
                    entries.push(entry);
                    ControlFlow::Continue(())
                }
                Err(failed) => {
                    failure = Some(failed);
                    ControlFlow::Break(())
                }
            }
        })
        .map_err(|error| WalkFailure::unread("failed to read directory", dir, error))?;
        if let Some((what, path, error)) = failure {
            return Err(WalkFailure::unread(what, &path, error));
        }

        let mut subdirs = Vec::new();
        let mut files = Vec::new();
        let mut filenames_lower = HashSet::new();
        let mut symlinked_subdirs = HashSet::new();
        let entry_count = entries.len();

        for (path, kind) in entries {
            let Some(kind) = classify_entry_kind(&disk, &path, kind) else {
                continue;
            };

            match kind {
                WalkEntryKind::Directory { via_symlink } => {
                    if via_symlink {
                        symlinked_subdirs.insert(path.clone());
                    }
                    subdirs.push(path);
                }
                WalkEntryKind::File => {
                    if !self.should_include_file(&path) {
                        continue;
                    }
                    if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
                        filenames_lower.insert(name.to_ascii_lowercase());
                    }
                    files.push(path);
                }
            }
        }

        subdirs.sort();
        files.sort();

        Ok((
            WalkedDirectory {
                path: dir.to_path_buf(),
                subdirs,
                files,
                filenames_lower,
                listed,
                symlinked_subdirs,
            },
            entry_count,
        ))
    }

    fn apply_walk_filter(&self, root: &Path, listing: &mut WalkedDirectory) {
        // A scan notes folders holding a per-pass archive workspace for
        // housekeeping, from the names already listed, before hidden ones
        // are dropped.
        if self.filter_policy != WalkFilterPolicy::None {
            for subdir in &listing.subdirs {
                crate::import::archive_extraction::note_pass_workspace_parent(
                    &listing.path,
                    subdir,
                );
            }
        }
        match self.filter_policy {
            WalkFilterPolicy::None => {}
            WalkFilterPolicy::LibraryScanJunkOnly => {
                listing.subdirs.retain(|path| {
                    !crate::library_discovery::should_skip_library_subpath(root, path, true)
                });
                listing.files.retain(|path| {
                    !crate::library_discovery::should_skip_library_subpath(root, path, false)
                });
            }
            WalkFilterPolicy::EpisodicTitleScan => {
                listing.subdirs.retain(|path| {
                    !crate::library_discovery::should_skip_episodic_library_subpath(
                        root, path, true,
                    )
                });
                listing.files.retain(|path| {
                    !crate::library_discovery::should_skip_episodic_library_subpath(
                        root, path, false,
                    )
                });
            }
            WalkFilterPolicy::MovieTitleScan => {
                listing.subdirs.retain(|path| {
                    !crate::library_discovery::should_skip_movie_library_subpath(root, path, true)
                });
                listing.files.retain(|path| {
                    !crate::library_discovery::should_skip_movie_library_subpath(root, path, false)
                });
            }
        }

        listing
            .symlinked_subdirs
            .retain(|path| listing.subdirs.contains(path));
    }

    fn should_include_file(&self, path: &Path) -> bool {
        match self.file_policy {
            WalkFilePolicy::All => true,
            WalkFilePolicy::SupportedVideoOnly => is_supported_video_file(path),
            WalkFilePolicy::SupportedVideoAndNfo => {
                is_supported_video_file(path) || path_has_extension(path, "nfo")
            }
        }
    }
}

fn is_supported_video_file(path: &Path) -> bool {
    is_video_file(path)
}

fn path_has_extension(path: &Path, expected: &str) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(expected))
}

/// A link is classified by what it points at, with one probe.
fn classify_entry_kind(disk: &Disk, path: &Path, kind: EntryKind) -> Option<WalkEntryKind> {
    match kind {
        EntryKind::Directory => Some(WalkEntryKind::Directory { via_symlink: false }),
        EntryKind::File => Some(WalkEntryKind::File),
        EntryKind::Other => None,
        EntryKind::Symlink => match disk.follow_blocking(path).kind()? {
            EntryKind::Directory => Some(WalkEntryKind::Directory { via_symlink: true }),
            EntryKind::File => Some(WalkEntryKind::File),
            _ => None,
        },
    }
}

fn canonical(path: &Path) -> Result<PathBuf, WalkFailure> {
    Disk::process()
        .canonicalize_blocking(path)
        .map_err(|error| WalkFailure::unread("failed to resolve directory", path, error))
}

fn visit_key_for_child(
    parent_visit_key: &Path,
    path: &Path,
    via_symlink: bool,
) -> Result<PathBuf, WalkFailure> {
    if via_symlink {
        canonical(path)
    } else {
        Ok(match path.file_name() {
            Some(name) => parent_visit_key.join(name),
            None => path.to_path_buf(),
        })
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use std::fs;

    #[cfg(unix)]
    #[test]
    fn walker_follows_symlinked_directories() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("tempdir");
        let target = dir.path().join("target");
        let link = dir.path().join("linked-target");
        fs::create_dir_all(&target).expect("target dir");
        fs::write(target.join("episode.mkv"), b"video").expect("video");
        symlink(&target, &link).expect("symlink");

        let walked = FilesystemWalker::new().walk(dir.path()).expect("walk");
        let files = walked
            .iter()
            .flat_map(|entry| entry.files.iter())
            .cloned()
            .collect::<Vec<_>>();

        assert!(files.iter().any(|path| path.ends_with("episode.mkv")));
    }

    #[cfg(unix)]
    #[test]
    fn walker_can_skip_symlinked_directories() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("tempdir");
        let target = dir.path().join("target");
        let link = dir.path().join("linked-target");
        fs::create_dir_all(&target).expect("target dir");
        fs::write(target.join("episode.mkv"), b"video").expect("video");
        symlink(&target, &link).expect("symlink");

        let walked = FilesystemWalker::new()
            .skip_symlinked_directories()
            .walk(dir.path())
            .expect("walk");

        assert!(walked.iter().any(|entry| entry.path == dir.path()));
        assert!(!walked.iter().any(|entry| entry.path == link));
    }

    #[cfg(unix)]
    #[test]
    fn walker_can_follow_only_symlinked_directories_contained_by_root() {
        use std::os::unix::fs::symlink;

        let root = tempfile::tempdir().expect("root tempdir");
        let outside = tempfile::tempdir().expect("outside tempdir");
        fs::write(outside.path().join("episode.mkv"), b"video").expect("video");
        let link = root.path().join("outside-link");
        symlink(outside.path(), &link).expect("symlink");

        let walked = FilesystemWalker::new()
            .confine_to_root()
            .walk(root.path())
            .expect("walk");

        assert!(walked.iter().any(|entry| entry.path == root.path()));
        assert!(!walked.iter().any(|entry| entry.path == link));
        assert!(walked.iter().all(|entry| entry.files.is_empty()));
    }

    #[cfg(unix)]
    #[test]
    fn child_directories_include_symlinked_directories() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("tempdir");
        let target = dir.path().join("real-series");
        let link = dir.path().join("linked-series");
        fs::create_dir_all(&target).expect("target dir");
        symlink(&target, &link).expect("symlink");

        let child_dirs = FilesystemWalker::new()
            .list_child_directories(dir.path())
            .expect("child dirs");

        assert_eq!(child_dirs, vec![link]);
    }

    #[cfg(unix)]
    #[test]
    fn walker_avoids_symlink_loops() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("tempdir");
        let series = dir.path().join("series");
        fs::create_dir_all(&series).expect("series dir");
        fs::write(series.join("episode.mkv"), b"video").expect("video");
        symlink(dir.path(), series.join("loop")).expect("symlink");

        let walked = FilesystemWalker::new().walk(dir.path()).expect("walk");
        let file_count = walked.iter().map(|entry| entry.files.len()).sum::<usize>();

        assert_eq!(file_count, 1);
    }

    #[cfg(unix)]
    #[test]
    fn walk_with_can_stop_after_root_listing() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("tempdir");
        let root_file = dir.path().join("movie.mkv");
        let child_dir = dir.path().join("Season 1");
        let child_file = child_dir.join("episode.mkv");
        fs::write(&root_file, b"movie").expect("root file");
        fs::create_dir_all(&child_dir).expect("child dir");
        fs::write(&child_file, b"episode").expect("child file");
        symlink(&child_dir, dir.path().join("Linked Season 1")).expect("symlink");

        let mut visited = Vec::new();
        FilesystemWalker::new()
            .walk_with(dir.path(), |listing| {
                visited.push(listing.path);
                Ok(false)
            })
            .expect("walk with early stop");

        assert_eq!(visited, vec![dir.path().to_path_buf()]);
    }

    #[test]
    fn walker_recognizes_video_but_never_catalogs_a_companion() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("episode.xvid"), b"synthetic video").unwrap();
        fs::write(dir.path().join("VIDEO_TS.ifo"), b"synthetic companion").unwrap();
        let walked = FilesystemWalker::new()
            .supported_video_files_only()
            .walk(dir.path())
            .unwrap();
        assert_eq!(walked.len(), 1);
        assert_eq!(walked[0].files, vec![dir.path().join("episode.xvid")]);
        assert!(scryer_domain::is_video_file(
            &dir.path().join("VIDEO_TS.ifo")
        ));
    }

    #[test]
    fn walker_can_filter_to_supported_video_files_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("episode.mkv"), b"video").expect("video");
        fs::write(dir.path().join("episode-thumb.jpg"), b"thumb").expect("thumb");
        fs::write(dir.path().join("episode.nfo"), b"<episodedetails />").expect("nfo");

        let walked = FilesystemWalker::new()
            .supported_video_files_only()
            .walk(dir.path())
            .expect("walk");

        assert_eq!(walked.len(), 1);
        assert_eq!(walked[0].files, vec![dir.path().join("episode.mkv")]);
    }

    #[test]
    fn walker_can_filter_to_supported_video_and_nfo_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("movie.mkv"), b"video").expect("video");
        fs::write(dir.path().join("movie.nfo"), b"<movie />").expect("nfo");
        fs::write(dir.path().join("poster.jpg"), b"poster").expect("poster");

        let walked = FilesystemWalker::new()
            .supported_video_and_nfo_files()
            .walk(dir.path())
            .expect("walk");

        assert_eq!(walked.len(), 1);
        assert_eq!(
            walked[0].files,
            vec![dir.path().join("movie.mkv"), dir.path().join("movie.nfo")]
        );
    }

    #[test]
    fn walker_accepts_a_genuinely_empty_directory_after_bounded_re_reads() {
        let dir = tempfile::tempdir().expect("tempdir");

        let walked = FilesystemWalker::new().walk(dir.path()).expect("walk");

        assert_eq!(walked.len(), 1);
        assert!(walked[0].files.is_empty());
        assert!(walked[0].subdirs.is_empty());
    }

    #[test]
    fn walker_keeps_directories_whose_only_entries_are_filtered_out() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("poster.jpg"), b"poster").expect("poster");

        let walked = FilesystemWalker::new()
            .supported_video_files_only()
            .walk(dir.path())
            .expect("walk");

        assert_eq!(walked.len(), 1);
        assert!(walked[0].files.is_empty());
    }

    #[test]
    fn read_directory_once_counts_raw_entries_before_filtering() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("poster.jpg"), b"poster").expect("poster");

        let (listing, entry_count) = FilesystemWalker::new()
            .supported_video_files_only()
            .read_directory_once(dir.path())
            .expect("read directory");

        assert_eq!(entry_count, 1);
        assert!(listing.files.is_empty());

        let (empty_listing, empty_count) = FilesystemWalker::new()
            .read_directory_once(tempfile::tempdir().expect("tempdir").path())
            .expect("read directory");

        assert_eq!(empty_count, 0);
        assert!(empty_listing.files.is_empty());
    }

    /// A title folder with a season, an episode, and one hidden directory.
    fn title_folder_with_hidden(root: &Path, hidden: &str) -> PathBuf {
        let title = root.join("Synthetic Walk Show");
        fs::create_dir_all(title.join("Season 01")).expect("season");
        fs::write(
            title
                .join("Season 01")
                .join("Synthetic.Walk.Show.S01E01.mkv"),
            b"video",
        )
        .expect("episode");
        fs::create_dir_all(title.join(hidden).join("out")).expect("hidden");
        fs::write(title.join(hidden).join("out").join("Inner.mkv"), b"video").expect("inner");
        title
    }

    /// The walk relative to its root: each directory with its subdirectories
    /// and files.
    fn relative_walk(
        walker: &FilesystemWalker,
        root: &Path,
    ) -> Vec<(PathBuf, Vec<PathBuf>, Vec<PathBuf>)> {
        let relative = |path: &PathBuf| path.strip_prefix(root).unwrap().to_path_buf();
        walker
            .walk(root)
            .expect("walk")
            .iter()
            .map(|dir| {
                (
                    relative(&dir.path),
                    dir.subdirs.iter().map(relative).collect(),
                    dir.files.iter().map(relative).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn a_scan_walk_notes_a_folder_holding_a_pass_workspace_and_returns_the_same_listing() {
        let scan = FilesystemWalker::new()
            .skip_episodic_scan_junk_and_trailers()
            .supported_video_files_only();
        let noted = crate::import::archive_extraction::noted_pass_workspace_folders_for_test;
        let other = tempfile::tempdir().expect("tempdir");
        title_folder_with_hidden(other.path(), ".synthetic-hidden");
        let with_workspace = tempfile::tempdir().expect("tempdir");
        let title = title_folder_with_hidden(with_workspace.path(), ".scryer-ax-0123456789abcdef");

        let other_walk = relative_walk(&scan, other.path());
        assert!(
            noted(other.path()).is_empty(),
            "other hidden names note nothing"
        );
        let unfiltered = relative_walk(&FilesystemWalker::new(), with_workspace.path());
        assert!(
            noted(with_workspace.path()).is_empty(),
            "a walk that is not a scan notes nothing"
        );

        let workspace_walk = relative_walk(&scan, with_workspace.path());

        assert_eq!(
            workspace_walk, other_walk,
            "the walk returns the same listing"
        );
        assert!(
            unfiltered.len() > workspace_walk.len(),
            "the workspace is still skipped"
        );
        #[cfg(feature = "runtime-archives")]
        assert_eq!(noted(with_workspace.path()), vec![title]);
        #[cfg(not(feature = "runtime-archives"))]
        {
            let _ = title;
            assert!(
                noted(with_workspace.path()).is_empty(),
                "without archive support nothing is noted"
            );
        }
    }

    /// A library root whose listings show links as regular files, as macOS's
    /// SMB client lists them: its files, sidecars, a live and a dead link to
    /// a video, a real season folder and a linked one.
    #[cfg(unix)]
    fn link_hiding_show(
        root: &Path,
        outside: &Path,
    ) -> (
        crate::disk::test_support::InstalledVolumes,
        crate::disk::test_support::RootReads,
    ) {
        use std::os::unix::fs::symlink;

        for name in [
            "Fixture.Show.S01E01.mkv",
            "poster.jpg",
            "Fixture.Show.S01E01.en.srt",
            "tvshow.nfo",
        ] {
            fs::write(root.join(name), b"x").expect("file");
        }
        fs::create_dir(root.join("Season 01")).expect("season");
        fs::write(root.join("Season 01/Fixture.Show.S01E04.mkv"), b"x").expect("video");
        fs::write(outside.join("Fixture.Show.S01E02.mkv"), b"x").expect("target");
        symlink(
            outside.join("Fixture.Show.S01E02.mkv"),
            root.join("Fixture.Show.S01E02.mkv"),
        )
        .expect("link");
        symlink(
            outside.join("gone.mkv"),
            root.join("Fixture.Show.S01E03.mkv"),
        )
        .expect("dead link");
        fs::create_dir(outside.join("season-two")).expect("linked season");
        fs::write(outside.join("season-two/Fixture.Show.S02E01.mkv"), b"x").expect("video");
        symlink(outside.join("season-two"), root.join("Season 02")).expect("folder link");

        let disk = crate::disk::Disk::process();
        let roots = crate::disk::test_support::install_volumes(
            &disk,
            [(root.to_path_buf(), crate::disk::VolumeClass::LibraryRoot)],
        );
        let hiding =
            crate::disk::test_support::list_links_as_files(&disk, root).expect("a fresh root");
        (roots, hiding)
    }

    #[cfg(unix)]
    fn walked_files(walked: &[WalkedDirectory], root: &Path) -> Vec<PathBuf> {
        let mut files: Vec<_> = walked
            .iter()
            .flat_map(|dir| dir.files.iter())
            .map(|path| path.strip_prefix(root).unwrap().to_path_buf())
            .collect();
        files.sort();
        files
    }

    #[cfg(unix)]
    #[test]
    fn a_walk_by_name_where_listings_hide_links_reads_only_a_name_that_could_be_a_folder() {
        let root_dir = tempfile::tempdir().expect("tempdir");
        let outside_dir = tempfile::tempdir().expect("tempdir");
        let root = root_dir.path().canonicalize().unwrap();
        let outside = outside_dir.path().canonicalize().unwrap();
        let (_roots, hiding) = link_hiding_show(&root, &outside);

        let walked = FilesystemWalker::new()
            .decide_files_by_name()
            .walk(&root)
            .expect("walk");

        // The linked season is the one name read; videos, art, subtitles
        // and the NFO are taken as files by their names.
        assert_eq!(hiding.own_kind_reads(), 1);
        assert_eq!(
            walked_files(&walked, &root),
            [
                "Fixture.Show.S01E01.en.srt",
                "Fixture.Show.S01E01.mkv",
                "Fixture.Show.S01E02.mkv",
                "Fixture.Show.S01E03.mkv",
                "Season 01/Fixture.Show.S01E04.mkv",
                "Season 02/Fixture.Show.S02E01.mkv",
                "poster.jpg",
                "tvshow.nfo",
            ]
            .map(PathBuf::from)
        );
        let mut linked = LinkedSubdirs::default();
        walked.iter().for_each(|dir| linked.note(dir));
        assert_eq!(linked.into_outermost(), vec![root.join("Season 02")]);
    }

    #[cfg(unix)]
    #[test]
    fn a_walk_not_by_name_where_listings_hide_links_reads_each_listed_file() {
        let root_dir = tempfile::tempdir().expect("tempdir");
        let outside_dir = tempfile::tempdir().expect("tempdir");
        let root = root_dir.path().canonicalize().unwrap();
        let outside = outside_dir.path().canonicalize().unwrap();
        let (_roots, hiding) = link_hiding_show(&root, &outside);

        let walked = FilesystemWalker::new().walk(&root).expect("walk");

        // Every entry listed as a regular file is read: six at the top, the
        // linked season, and one file in each season.
        assert_eq!(hiding.own_kind_reads(), 9);
        assert_eq!(
            walked_files(&walked, &root),
            [
                "Fixture.Show.S01E01.en.srt",
                "Fixture.Show.S01E01.mkv",
                "Fixture.Show.S01E02.mkv",
                "Season 01/Fixture.Show.S01E04.mkv",
                "Season 02/Fixture.Show.S02E01.mkv",
                "poster.jpg",
                "tvshow.nfo",
            ]
            .map(PathBuf::from)
        );
    }
}
