use std::io;
use std::path::{Path, PathBuf};

use crate::disk::{
    Disk, DiskError, EntryKind, FreeNameMove, Link, LinkOutcome, NameRead, PathFault,
    PathFaultCause, PathReading, Removal, Remove,
};
use crate::{AppError, AppResult};

crate::reason_codes! {
    /// Every reason a configured media root that cannot be used, or a path on a
    /// network share that gave no usable answer, is refused with.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum FsSafetyReason {
        /// A configured media root is unavailable.
        ConfiguredMediaRootUnavailable => "FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE",
        /// A configured media root is a symlink.
        ConfiguredMediaRootSymlink => "FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK",
        /// A configured media root is not a directory.
        ConfiguredMediaRootNotDirectory => "FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY",
        /// A configured media root is unreadable.
        ConfiguredMediaRootUnreadable => "FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE",
        /// A configured media root is empty.
        ConfiguredMediaRootEmpty => "FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY",
        /// The path is on a network share that is not connected, so nothing is
        /// known about the file and nothing was changed.
        NetworkShareNotConnected => "FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED",
        /// The server refused this account, or refused it the path.
        NetworkShareAccessDenied => "FS_SAFETY_NETWORK_SHARE_ACCESS_DENIED",
        /// The server did not answer, refused the connection or lost it, or no
        /// longer has the share.
        NetworkShareUnreachable => "FS_SAFETY_NETWORK_SHARE_UNREACHABLE",
        /// The share answered, but not what is at the path.
        NetworkShareUnreadable => "FS_SAFETY_NETWORK_SHARE_UNREADABLE",
        /// A share does not say whether a file has other hard links, which this
        /// removal has to know.
        NetworkShareLinkCountUnknown => "FS_SAFETY_NETWORK_SHARE_LINK_COUNT_UNKNOWN",
    }
}

/// The reason a share's fault is refused with.
pub(crate) fn share_fault_reason(cause: PathFaultCause) -> FsSafetyReason {
    match cause {
        PathFaultCause::ShareNotConnected => FsSafetyReason::NetworkShareNotConnected,
        PathFaultCause::AccessDenied | PathFaultCause::SignInRefused => {
            FsSafetyReason::NetworkShareAccessDenied
        }
        PathFaultCause::HostUnreachable
        | PathFaultCause::ConnectionRefused
        | PathFaultCause::TimedOut
        | PathFaultCause::ConnectionLost
        | PathFaultCause::ShareNotFound => FsSafetyReason::NetworkShareUnreachable,
        PathFaultCause::Missing | PathFaultCause::Other => FsSafetyReason::NetworkShareUnreadable,
    }
}

/// A path on a network share that gave no usable answer. It is never a path
/// where nothing is.
#[derive(Debug)]
pub(crate) struct ShareUnread {
    path: PathBuf,
    fault: PathFault,
}

impl ShareUnread {
    pub(crate) fn new(path: &Path, fault: PathFault) -> Self {
        Self {
            path: path.to_path_buf(),
            fault,
        }
    }

    pub(crate) fn cause(&self) -> PathFaultCause {
        self.fault.cause()
    }
}

impl std::fmt::Display for ShareUnread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} could not be read on its network share, so it was left alone: {}",
            self.path.display(),
            self.fault
        )
    }
}

impl From<ShareUnread> for AppError {
    fn from(unread: ShareUnread) -> Self {
        Self::validation_refused(share_fault_reason(unread.cause()), unread.to_string())
    }
}

/// The typed refusal of a disk failure on a connected share; a failure on a
/// local path comes back for the caller's own words. Reads the mounts alone.
pub(crate) fn share_failure(path: &Path, error: DiskError) -> Result<ShareUnread, DiskError> {
    if !Disk::process().is_on_network_share(path) {
        return Err(error);
    }
    Ok(ShareUnread::new(
        path,
        PathFault::of(io::Error::from(error)),
    ))
}

/// What a followed read at `path` that failed means: a share's typed refusal
/// where a network share, connected or not, gave no usable answer. A local
/// path's fault comes back for the caller's own words, and so does an answer
/// that nothing has the name. Reads the mounts alone.
pub(crate) fn share_fault(path: &Path, fault: PathFault) -> Result<ShareUnread, PathFault> {
    let answered = fault.cause() == PathFaultCause::Missing || fault.is_below_a_file();
    let unread = fault.cause() == PathFaultCause::ShareNotConnected
        || (!answered && Disk::process().is_on_network_share(path));
    if unread {
        Ok(ShareUnread::new(path, fault))
    } else {
        Err(fault)
    }
}

/// `error`, unless `path` is on a network share and `fault` is why nothing
/// was learned of it: then the share's typed refusal.
pub(crate) fn share_error_or(
    path: &Path,
    fault: PathFault,
    error: impl FnOnce(PathFault) -> AppError,
) -> AppError {
    match share_fault(path, fault) {
        Ok(unread) => unread.into(),
        Err(fault) => error(fault),
    }
}

/// [`Disk::follow`], except that a path on a network share that gives no
/// usable answer is a typed refusal, as [`settled_reading`] refuses it. One
/// read, as [`Disk::follow`] makes.
pub(crate) async fn settled_target(path: &Path) -> Result<PathReading, ShareUnread> {
    let disk = Disk::process();
    if !path.starts_with(scryer_disk::NETWORK_ROOT) {
        return Ok(disk.follow(path).await);
    }
    match settled(&disk, path, disk.read_target(path).await)? {
        Some(reading) => Ok(reading),
        None => Ok(disk.follow(path).await),
    }
}

/// [`settled_target`] for a blocking thread.
pub(crate) fn settled_target_blocking(path: &Path) -> Result<PathReading, ShareUnread> {
    let disk = Disk::process();
    if !path.starts_with(scryer_disk::NETWORK_ROOT) {
        return Ok(disk.follow_blocking(path));
    }
    match settled(&disk, path, disk.read_target_blocking(path))? {
        Some(reading) => Ok(reading),
        None => Ok(disk.follow_blocking(path)),
    }
}

/// One followed read of a folder a scan was given. A folder on a network
/// share that gives no usable answer is refused with the share's own reason,
/// never read as a folder that is not there.
pub async fn scan_folder_reading(path: &Path) -> AppResult<PathReading> {
    Ok(settled_target(path).await?)
}

/// Refuse a removal that has to know how many hard links the file at `path`
/// has when a network share, connected or not, holds it. A local path costs
/// no call; nor does one on a connected share.
pub(crate) async fn refuse_uncounted_links(path: &Path) -> AppResult<()> {
    if let Some(unread) = share_not_connected(path).await {
        return Err(unread.into());
    }
    if !Disk::process().is_on_network_share(path) {
        return Ok(());
    }
    Err(AppError::validation_refused(
        FsSafetyReason::NetworkShareLinkCountUnknown,
        format!(
            "{} is on a network share, which does not say whether the file has other hard links; it was kept",
            path.display()
        ),
    ))
}

/// Why nothing is known about `path`, when it names a network share that is
/// not connected. `None` costs no call for a local path or one on a
/// connected share.
pub(crate) async fn share_not_connected(path: &Path) -> Option<ShareUnread> {
    let disk = Disk::process();
    if !path.starts_with(scryer_disk::NETWORK_ROOT) || disk.is_on_network_share(path) {
        return None;
    }
    let fault = disk.read_name(path).await.err()?;
    (fault.cause() == PathFaultCause::ShareNotConnected).then(|| ShareUnread::new(path, fault))
}

/// [`Disk::uncached`], except that a path on a network share that gives no
/// usable answer is a typed refusal. `Missing` is then always the disk's or
/// the server's own answer, never a share that is not connected. A local
/// path takes the one read it always took; a path on a share takes one.
pub(crate) async fn settled_reading(path: &Path) -> Result<PathReading, ShareUnread> {
    let disk = Disk::process();
    if !path.starts_with(scryer_disk::NETWORK_ROOT) {
        return Ok(disk.uncached(path).await);
    }
    match settled(&disk, path, disk.read_name(path).await)? {
        Some(reading) => Ok(reading),
        None => Ok(disk.uncached(path).await),
    }
}

/// [`settled_reading`] for a blocking thread.
pub(crate) fn settled_reading_blocking(path: &Path) -> Result<PathReading, ShareUnread> {
    let disk = Disk::process();
    if !path.starts_with(scryer_disk::NETWORK_ROOT) {
        return Ok(disk.uncached_blocking(path));
    }
    match settled(&disk, path, disk.read_name_blocking(path))? {
        Some(reading) => Ok(reading),
        None => Ok(disk.uncached_blocking(path)),
    }
}

/// Refuse a link at any component of `path` below `above`, `path` included,
/// on a network share. A local caller resolves both paths and compares them;
/// a share gives no resolved path, so there a link is refused wherever it
/// leads. A component that is not there ends the walk. Round trips: one per
/// component; none for a local path.
pub(crate) fn refuse_share_links_below_blocking(above: &Path, path: &Path) -> AppResult<()> {
    if !Disk::process().is_on_network_share(path) {
        return Ok(());
    }
    let Ok(below) = path.strip_prefix(above) else {
        return Ok(());
    };
    let mut current = above.to_path_buf();
    for component in below.components() {
        current.push(component);
        let reading = settled_reading_blocking(&current)?;
        if reading.is(EntryKind::Symlink) {
            return Err(AppError::validation_refused(
                crate::LibraryReason::SymlinkRefused,
                format!(
                    "refusing to delete below {} because it is a link on a network share",
                    current.display()
                ),
            ));
        }
        if reading.exists() == Some(false) {
            return Ok(());
        }
    }
    Ok(())
}

/// `None` for a local folder that stands where shares appear and did not
/// read: it is asked as any local path is.
fn settled(
    disk: &Disk,
    path: &Path,
    read: Result<NameRead, PathFault>,
) -> Result<Option<PathReading>, ShareUnread> {
    let observed_at = chrono::Utc::now();
    match read {
        Ok(read) => Ok(Some(PathReading::Known {
            kind: read.kind,
            len: Some(read.size),
            modified: read.modified,
            identity: read.identity,
            links: None,
            observed_at,
        })),
        Err(fault) => match fault.cause() {
            PathFaultCause::Missing => Ok(Some(PathReading::Missing { observed_at })),
            PathFaultCause::ShareNotConnected => Err(ShareUnread::new(path, fault)),
            PathFaultCause::AccessDenied
            | PathFaultCause::HostUnreachable
            | PathFaultCause::ConnectionRefused
            | PathFaultCause::TimedOut
            | PathFaultCause::ConnectionLost
            | PathFaultCause::SignInRefused
            | PathFaultCause::ShareNotFound
            | PathFaultCause::Other => {
                if disk.is_on_network_share(path) {
                    Err(ShareUnread::new(path, fault))
                } else {
                    Ok(None)
                }
            }
        },
    }
}

pub(crate) fn most_specific_containing_root(path: &Path, roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .filter(|root| crate::recycle_bin::path_is_under_configured_root(path, root))
        .max_by_key(|root| root.components().count())
        .cloned()
}

pub(crate) fn resolve_available_root_for_path(path: &Path, roots: &[PathBuf]) -> AppResult<()> {
    let root = containing_root_for_path(path, roots)?;
    ensure_root_available(&root)?;
    Ok(())
}

/// The configured root `path` belongs to, refusing a path outside every root.
/// Pure path arithmetic: it touches no filesystem.
pub(crate) fn containing_root_for_path(path: &Path, roots: &[PathBuf]) -> AppResult<PathBuf> {
    most_specific_containing_root(path, roots).ok_or_else(|| {
        AppError::validation_refused(
            crate::delete_refusal::DeleteRefusal::PathOutsideRoots,
            format!(
                "refusing filesystem operation for {} because it is outside configured media roots",
                path.display()
            ),
        )
    })
}

pub(crate) fn ensure_root_available(root: &Path) -> AppResult<()> {
    let disk = Disk::process();
    let reading = disk.uncached_blocking(root);
    let (code, problem) = match reading.kind() {
        Some(EntryKind::Directory) => match disk.has_entries_blocking(root) {
            Ok(true) => return Ok(()),
            Ok(false) => (
                FsSafetyReason::ConfiguredMediaRootEmpty,
                "is empty".to_string(),
            ),
            Err(error) => (
                FsSafetyReason::ConfiguredMediaRootUnreadable,
                format!("is unreadable: {}", error.words()),
            ),
        },
        Some(EntryKind::Symlink) => (
            FsSafetyReason::ConfiguredMediaRootSymlink,
            "is a symlink".into(),
        ),
        Some(_) => (
            FsSafetyReason::ConfiguredMediaRootNotDirectory,
            "is not a directory".into(),
        ),
        None => (
            FsSafetyReason::ConfiguredMediaRootUnavailable,
            format!("is unavailable: {}", reading.describe_absence()),
        ),
    };
    Err(AppError::validation_refused(
        code,
        format!("configured media root {} {problem}", root.display()),
    ))
}

// The removals below clear a Windows read-only attribute that refuses them.

pub(crate) async fn remove_file_safely(path: &Path) -> AppResult<()> {
    remove_safely(path, Remove::FileEvenReadOnly, false).await
}

pub(crate) async fn remove_file_safely_if_exists(path: &Path) -> AppResult<()> {
    remove_safely(path, Remove::FileEvenReadOnly, true).await
}

pub(crate) async fn remove_dir_safely(path: &Path) -> AppResult<()> {
    remove_safely(path, Remove::EmptyDirEvenReadOnly, false).await
}

pub(crate) async fn remove_dir_all_safely(path: &Path) -> AppResult<()> {
    remove_safely(path, Remove::TreeEvenReadOnly, false).await
}

pub(crate) async fn remove_dir_all_safely_if_exists(path: &Path) -> AppResult<()> {
    remove_safely(path, Remove::TreeEvenReadOnly, true).await
}

async fn remove_safely(path: &Path, what: Remove, if_exists: bool) -> AppResult<()> {
    let noun = match what {
        Remove::EmptyDirEvenReadOnly => "directory",
        Remove::TreeEvenReadOnly => "directory tree",
        _ => "file",
    };
    let error = match Disk::process().remove(path, what).await {
        Ok(Removal::Removed) => return Ok(()),
        Ok(Removal::AlreadyAbsent) if if_exists => return Ok(()),
        Ok(Removal::AlreadyAbsent) => io::Error::from(io::ErrorKind::NotFound),
        Err(error) => io::Error::from(error),
    };
    Err(AppError::Repository(format!(
        "failed to remove {noun} {}: {error}",
        path.display()
    )))
}

/// Place a journaled recovery copy without the claim-and-replace fallback.
/// On volumes without exclusive rename, retain the staging link as well.
/// If neither operation is supported, preserve everything and refuse.
pub(crate) async fn promote_recovery_staged_file(staged: &Path, dest: &Path) -> io::Result<()> {
    let disk = Disk::process();
    if disk.move_onto_free_name(staged, dest).await? == FreeNameMove::Moved {
        return Ok(());
    }
    match disk.link(staged, dest, Link::Hard).await? {
        LinkOutcome::Linked => Ok(()),
        LinkOutcome::NotPossible => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "the volume offers neither an exclusive rename nor a hard link",
        )),
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;
    use crate::disk::test_support::{CallRefusal, ConnectRefusal, ShareCall, TestShare};
    use std::assert_matches;

    const ABSENT_SHARE: &str = "/smb/fixture-absent.invalid/media/Fixture/file.mkv";

    #[tokio::test]
    async fn a_share_that_gives_no_answer_is_never_read_as_missing() {
        let reason = |error: ShareUnread| AppError::from(error).reason();

        let unread = settled_reading(Path::new(ABSENT_SHARE)).await.unwrap_err();
        assert_eq!(unread.cause(), PathFaultCause::ShareNotConnected);
        assert_eq!(
            reason(unread),
            Some(crate::FsSafetyReason::NetworkShareNotConnected.code())
        );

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
            let share = TestShare::mount();
            share.refuse(ShareCall::Stat, Some(refusal));
            let unread = settled_reading(&share.path("file.mkv")).await.unwrap_err();
            assert_eq!(reason(unread), Some(code), "{refusal:?}");
        }
        for (refusal, code) in [
            (
                ConnectRefusal::HostUnreachable,
                crate::FsSafetyReason::NetworkShareUnreachable.code(),
            ),
            (
                ConnectRefusal::ConnectionRefused,
                crate::FsSafetyReason::NetworkShareUnreachable.code(),
            ),
            (
                ConnectRefusal::TimedOut,
                crate::FsSafetyReason::NetworkShareUnreachable.code(),
            ),
            (
                ConnectRefusal::SignInRefused,
                crate::FsSafetyReason::NetworkShareAccessDenied.code(),
            ),
        ] {
            let share = TestShare::mount();
            share.refuse_connections(Some(refusal));
            let unread = settled_reading(&share.path("file.mkv")).await.unwrap_err();
            assert_eq!(reason(unread), Some(code), "{refusal:?}");
        }
    }

    #[tokio::test]
    async fn a_connected_share_and_a_local_disk_answer_for_a_missing_name() {
        let share = TestShare::mount();
        share.put_file("file.mkv", b"media");
        share.reset_calls();
        let found = settled_reading(&share.path("file.mkv")).await.unwrap();
        assert!(found.is(EntryKind::File));
        assert_eq!(found.size(), Some(5));
        assert_eq!(share.total_calls(), 1);
        let gone = settled_reading(&share.path("gone.mkv")).await.unwrap();
        assert_eq!(gone.exists(), Some(false));
        assert_eq!(share.total_calls(), 2);

        let temp = tempfile::tempdir().unwrap();
        let gone = settled_reading(&temp.path().join("gone.mkv"))
            .await
            .unwrap();
        assert_eq!(gone.exists(), Some(false));
    }

    #[tokio::test]
    async fn a_removal_that_counts_hard_links_is_refused_on_a_share() {
        let share = TestShare::mount();
        share.put_file("file.mkv", b"media");
        share.reset_calls();
        let refused = refuse_uncounted_links(&share.path("file.mkv")).await;
        assert_eq!(
            refused.unwrap_err().reason(),
            Some(crate::FsSafetyReason::NetworkShareLinkCountUnknown.code())
        );
        assert_eq!(share.total_calls(), 0);
        assert_eq!(
            refuse_uncounted_links(Path::new(ABSENT_SHARE))
                .await
                .unwrap_err()
                .reason(),
            Some(crate::FsSafetyReason::NetworkShareNotConnected.code())
        );
        let temp = tempfile::tempdir().unwrap();
        refuse_uncounted_links(&temp.path().join("file.mkv"))
            .await
            .unwrap();
    }

    #[test]
    fn root_availability_requires_content_for_user_disk_delete_policy() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let target = tempdir.path().join("missing.mkv");
        let roots = vec![tempdir.path().to_path_buf()];

        let empty_result = resolve_available_root_for_path(&target, &roots);
        assert_matches!(
            empty_result,
            Err(AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }),
            "empty roots should fail closed for destructive user disk deletes"
        );

        std::fs::write(tempdir.path().join(".mounted"), b"mounted").expect("write mount marker");
        resolve_available_root_for_path(&target, &roots)
            .expect("non-empty roots should prove availability even when target is missing");
    }

    #[test]
    fn root_availability_rejects_empty_roots_for_housekeeping_policy() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let target = tempdir.path().join("missing.mkv");
        let roots = vec![tempdir.path().to_path_buf()];

        let result = resolve_available_root_for_path(&target, &roots);
        assert_matches!(
            result,
            Err(AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }),
            "DB-only housekeeping must also fail closed for empty roots"
        );
    }

    #[test]
    fn root_availability_rejects_out_of_root_targets() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let outside = tempdir
            .path()
            .parent()
            .expect("temp dir has parent")
            .join("outside.mkv");
        let roots = vec![tempdir.path().join("media")];

        let error = resolve_available_root_for_path(&outside, &roots)
            .expect_err("targets outside configured roots must fail closed");
        assert_eq!(
            error.validation_reason(),
            Some(crate::delete_refusal::DeleteRefusal::PathOutsideRoots.code()),
            "{error}"
        );
    }

    #[test]
    fn root_availability_names_why_a_root_is_unusable() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let missing = tempdir.path().join("gone");
        let file = tempdir.path().join("plain-file");
        std::fs::write(&file, b"x").expect("write file");
        assert_eq!(
            ensure_root_available(&missing)
                .expect_err("missing root")
                .validation_reason()
                .and_then(FsSafetyReason::parse),
            Some(FsSafetyReason::ConfiguredMediaRootUnavailable)
        );
        assert_eq!(
            ensure_root_available(&file)
                .expect_err("file root")
                .validation_reason()
                .and_then(FsSafetyReason::parse),
            Some(FsSafetyReason::ConfiguredMediaRootNotDirectory)
        );
        #[cfg(unix)]
        {
            let link = tempdir.path().join("linked-root");
            std::os::unix::fs::symlink(tempdir.path(), &link).expect("symlink");
            assert_eq!(
                ensure_root_available(&link)
                    .expect_err("linked root")
                    .validation_reason()
                    .and_then(FsSafetyReason::parse),
                Some(FsSafetyReason::ConfiguredMediaRootSymlink)
            );
        }
    }

    #[tokio::test]
    async fn removals_take_only_their_target_and_tolerate_absence_only_when_asked() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let tree = tempdir.path().join("Invented Show");
        let neighbour = tempdir.path().join("Invented Neighbour");
        std::fs::create_dir_all(tree.join("Season 01")).expect("tree");
        std::fs::create_dir_all(&neighbour).expect("neighbour");
        std::fs::write(tree.join("Season 01").join("episode.mkv"), b"a").expect("file");
        std::fs::write(neighbour.join("keep.mkv"), b"b").expect("neighbour file");
        let lone = tempdir.path().join("lone.mkv");
        std::fs::write(&lone, b"c").expect("lone");
        let empty = tempdir.path().join("empty");
        std::fs::create_dir(&empty).expect("empty dir");

        remove_dir_all_safely(&tree).await.expect("tree removed");
        remove_file_safely(&lone).await.expect("file removed");
        remove_dir_safely(&empty).await.expect("empty dir removed");
        assert!(!tree.exists() && !lone.exists() && !empty.exists());
        assert_eq!(
            std::fs::read(neighbour.join("keep.mkv")).expect("neighbour kept"),
            b"b"
        );

        remove_dir_all_safely_if_exists(&tree)
            .await
            .expect("absent tree is fine when asked");
        remove_file_safely_if_exists(&lone)
            .await
            .expect("absent file is fine when asked");
        assert!(remove_dir_all_safely(&tree).await.is_err());
        assert!(remove_file_safely(&lone).await.is_err());
        assert!(remove_dir_safely(&neighbour).await.is_err());
        assert!(neighbour.join("keep.mkv").exists());
    }
}
