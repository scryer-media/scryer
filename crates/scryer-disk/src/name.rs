//! One name read, or taken, with the cause kept when it cannot be.
//!
//! [`super::PathReading`] says that a path could not be read; a caller that
//! must tell its operator why, or act on it, asks here. The answers are the
//! same for a local disk and for a share.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::backend::{RawStat, Refused};
use super::network::ShareProblem;
use super::{
    Bounded, Disk, DiskVerb, EntryKind, FileIdentity, Mark, VolumeToken, is_cross_device_error,
    is_occupied_error,
};

/// Why nothing was learned about a path, or done with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum PathFaultCause {
    /// The disk or the share answered that nothing has this name.
    #[error("nothing is there")]
    Missing,
    /// The disk, or the server for this account, refused access.
    #[error("access was denied")]
    AccessDenied,
    /// The path is on a network share that is not mounted, so nothing is
    /// known about the file.
    #[error("the network share is not connected")]
    ShareNotConnected,
    /// The server, by name or address, cannot be reached.
    #[error("the server cannot be reached")]
    HostUnreachable,
    #[error("the server refused the connection")]
    ConnectionRefused,
    #[error("there was no answer in time")]
    TimedOut,
    #[error("the connection was lost")]
    ConnectionLost,
    /// The server refused the account or its session, or offered a guest
    /// session instead.
    #[error("the server refused the sign-in")]
    SignInRefused,
    #[error("the server has no share of that name")]
    ShareNotFound,
    /// Anything else; [`PathFault::words`] has the platform's own words.
    #[error("the path could not be used")]
    Other,
}

impl PathFaultCause {
    /// From the share's own trouble.
    fn of_problem(problem: ShareProblem) -> Self {
        match problem {
            ShareProblem::HostNotFound | ShareProblem::Unreachable => Self::HostUnreachable,
            ShareProblem::ConnectionRefused => Self::ConnectionRefused,
            ShareProblem::TimedOut => Self::TimedOut,
            ShareProblem::ConnectionLost => Self::ConnectionLost,
            ShareProblem::SignInRefused
            | ShareProblem::GuestOnly
            | ShareProblem::SessionRefused => Self::SignInRefused,
            ShareProblem::ShareNotFound => Self::ShareNotFound,
            ShareProblem::AccessDenied => Self::AccessDenied,
            ShareProblem::NotBuiltIn => Self::ShareNotConnected,
            ShareProblem::EncryptionUnavailable
            | ShareProblem::EncryptionRequired
            | ShareProblem::BadAnswer
            | ShareProblem::Other => Self::Other,
        }
    }

    /// From a local disk's error, or a share's answer about the file itself.
    fn of_kind(kind: io::ErrorKind) -> Self {
        use io::ErrorKind as Kind;
        match kind {
            Kind::NotFound => Self::Missing,
            Kind::PermissionDenied | Kind::ReadOnlyFilesystem => Self::AccessDenied,
            Kind::HostUnreachable | Kind::NetworkUnreachable | Kind::NetworkDown => {
                Self::HostUnreachable
            }
            Kind::ConnectionRefused => Self::ConnectionRefused,
            Kind::TimedOut => Self::TimedOut,
            // What a mount whose server went away answers.
            Kind::ConnectionReset
            | Kind::ConnectionAborted
            | Kind::NotConnected
            | Kind::BrokenPipe
            | Kind::StaleNetworkFileHandle => Self::ConnectionLost,
            _ => Self::Other,
        }
    }
}

/// A path that could not be read or used: the typed cause to decide on, and
/// the platform's own words for people.
#[derive(Debug, thiserror::Error)]
#[error("{cause}: {source}")]
pub struct PathFault {
    cause: PathFaultCause,
    source: io::Error,
}

impl PathFault {
    /// The cause of an error the disk service returned.
    pub fn of(source: io::Error) -> Self {
        // A call on a share that is not connected carries its cause.
        let carried = source
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<PathFaultCause>())
            .copied();
        let cause = carried.unwrap_or_else(|| match ShareProblem::of(&source) {
            Some(problem) => PathFaultCause::of_problem(problem),
            None => PathFaultCause::of_kind(source.kind()),
        });
        Self { cause, source }
    }

    pub fn cause(&self) -> PathFaultCause {
        self.cause
    }

    /// Whether the path runs through something that is not a folder, so
    /// nothing can have its name.
    pub fn is_below_a_file(&self) -> bool {
        self.source.kind() == io::ErrorKind::NotADirectory
    }

    /// The platform's own words for the failure. Never to be matched on.
    pub fn words(&self) -> impl std::fmt::Display + '_ {
        &self.source
    }
}

/// What one read of a name found there, a link not followed.
#[derive(Clone, Debug)]
pub struct NameRead {
    /// The read as the disk service compares it with others.
    pub mark: Mark,
    pub kind: EntryKind,
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// Which file it is: the device and inode, or the server's volume and
    /// file numbers. Absent where the disk or the server gives none that can
    /// be used, and at a share's root.
    pub identity: Option<FileIdentity>,
    /// The user that owns it. Absent on a share, whose files have no local
    /// owner, and on a platform without user numbers.
    pub owner: Option<u32>,
}

impl NameRead {
    fn of(stat: &RawStat) -> Self {
        Self {
            mark: Mark::of_stat(stat),
            kind: stat.kind,
            size: stat.len,
            modified: stat.modified,
            identity: stat.identity,
            owner: stat.extra.owner,
        }
    }
}

/// What a rename onto a free name did.
#[must_use]
#[derive(Debug)]
pub enum FreeNameRename {
    /// The source has the new name and its old one is gone.
    Moved,
    /// Something holds the destination name. Nothing changed.
    Occupied,
    /// The volume has no rename that refuses an occupied name, or on Windows
    /// a local volume refused this one for a reason of its own. Nothing
    /// changed; the caller reserves the name its own way.
    NotOffered,
    /// Nothing is at the source name. Nothing changed.
    SourceMissing,
    /// The source is there and the folder to hold the new name is not.
    /// Nothing changed.
    DestinationFolderMissing,
    /// The two paths are on different volumes or shares, so the move needs a
    /// copy. Nothing changed.
    DifferentVolume,
    /// A folder on the way to the destination is a link below its library
    /// root, and nothing is written through one. Nothing changed.
    DestinationBehindLink,
    /// No answer came back, so the rename may have happened or not. The
    /// source is whole under exactly one of the two names; only a read of
    /// both, once the disk answers again, says which. Nothing was undone or
    /// removed.
    Unsettled(PathFault),
    /// The rename was refused, or never sent. Nothing changed.
    Failed(PathFault),
}

/// Whether a rename that failed so may have happened all the same: it may
/// have been carried out, and no answer that can be trusted came back.
fn rename_is_unsettled(error: &io::Error) -> bool {
    use io::ErrorKind as Kind;
    #[cfg(feature = "smb")]
    if let Some(failure) = super::share::ShareFailure::of(error) {
        return failure.leaves_change_unsettled();
    }
    // A share the system mounts can carry the rename out and lose the reply,
    // which some of its clients report as a plain input/output error.
    #[cfg(unix)]
    if error.raw_os_error() == Some(libc::EIO) {
        return true;
    }
    matches!(
        error.kind(),
        Kind::TimedOut
            | Kind::ConnectionReset
            | Kind::ConnectionAborted
            | Kind::NotConnected
            | Kind::BrokenPipe
            | Kind::HostUnreachable
            | Kind::NetworkUnreachable
            | Kind::NetworkDown
    )
}

impl Disk {
    /// What is at `path` now, a link not followed, or why that is not known.
    /// Never cached, so it may decide a move, a removal or a claim. Blocks on
    /// the disk: call it only from a blocking thread.
    ///
    /// Probes: one, on a share one round trip. A read whose connection is
    /// lost is asked once more, on a new one. A path where shares appear, on
    /// no mounted share, takes one more local probe when it is not found.
    pub fn read_name_blocking(&self, path: &Path) -> Result<NameRead, PathFault> {
        let read = self.call("lstat", || self.backend(path).lstat(path));
        self.name_read_or_fault(path, read)
    }

    /// What `path` resolves to through any links, or why that is not known:
    /// [`Self::follow_blocking`] with the cause kept. Never cached. Blocks on
    /// the disk: call it only from a blocking thread.
    ///
    /// Probes: as [`Self::read_name_blocking`].
    pub fn read_target_blocking(&self, path: &Path) -> Result<NameRead, PathFault> {
        #[cfg(any(test, feature = "test-support"))]
        super::test_support::count_followed(self, path);
        let read = self.call("stat", || self.backend(path).stat(path));
        self.name_read_or_fault(path, read)
    }

    /// [`Self::read_target_blocking`], with the volume it was read on when
    /// the reading names one: the same one probe.
    pub fn read_target_with_volume_blocking(
        &self,
        path: &Path,
    ) -> Result<(NameRead, Option<VolumeToken>), PathFault> {
        #[cfg(any(test, feature = "test-support"))]
        super::test_support::count_followed(self, path);
        let read = self.call("stat", || self.backend(path).stat(path));
        let volume = (read.as_ref().ok()).and_then(|stat| VolumeToken::of(&stat.extra));
        self.name_read_or_fault(path, read)
            .map(|found| (found, volume))
    }

    fn name_read_or_fault(
        &self,
        path: &Path,
        read: io::Result<RawStat>,
    ) -> Result<NameRead, PathFault> {
        match read {
            Ok(stat) => Ok(NameRead::of(&stat)),
            Err(error) => Err(self.fault_at(path, error)),
        }
    }

    /// Why a call of this service on `path` failed: [`PathFault::of`], with
    /// "nothing is there" told as a share that is not connected where `path`
    /// is on one.
    ///
    /// Probes: none, except one of the local disk for a path where shares
    /// appear, on no mounted share, that was not found.
    pub fn fault_at(&self, path: &Path, error: impl Into<io::Error>) -> PathFault {
        let source = error.into();
        if source.kind() == io::ErrorKind::NotFound && self.share_is_not_mounted(path) {
            return PathFault {
                cause: PathFaultCause::ShareNotConnected,
                source,
            };
        }
        PathFault::of(source)
    }

    /// [`Self::read_name_blocking`] off the async runtime, bounded as
    /// [`Self::uncached`] is: a disk that does not answer in time, or is
    /// already known not to, is [`PathFaultCause::TimedOut`].
    pub async fn read_name(&self, path: impl Into<PathBuf>) -> Result<NameRead, PathFault> {
        self.read_bounded(path.into(), Self::read_name_blocking)
            .await
    }

    /// [`Self::read_target_blocking`] off the async runtime, bounded as
    /// [`Self::read_name`] is.
    pub async fn read_target(&self, path: impl Into<PathBuf>) -> Result<NameRead, PathFault> {
        self.read_bounded(path.into(), Self::read_target_blocking)
            .await
    }

    /// [`Self::read_target_with_volume_blocking`] off the async runtime,
    /// bounded as [`Self::read_name`] is.
    pub async fn read_target_with_volume(
        &self,
        path: impl Into<PathBuf>,
    ) -> Result<(NameRead, Option<VolumeToken>), PathFault> {
        self.read_bounded(path.into(), Self::read_target_with_volume_blocking)
            .await
    }

    async fn read_bounded<T: Send + 'static>(
        &self,
        path: PathBuf,
        read: fn(&Self, &Path) -> Result<T, PathFault>,
    ) -> Result<T, PathFault> {
        let timeout = self.traits(&path).probe_timeout;
        let (owner, probed) = (self.clone(), path.clone());
        match self
            .bounded(&path, timeout, move || read(&owner, &probed))
            .await
        {
            Bounded::Done(read) => read,
            Bounded::Refused | Bounded::TimedOut => {
                Err(PathFault::of(io::ErrorKind::TimedOut.into()))
            }
            Bounded::Failed(message) => Err(PathFault::of(io::Error::other(message))),
        }
    }

    /// Renames `source`, a file or a folder, onto a name nothing holds, in
    /// one step that never replaces: [`Self::move_onto_free_name`] for a
    /// blocking thread, with every outcome typed. It never copies, reserves
    /// or removes anything.
    ///
    /// The step is the volume's own, so a stop at any moment leaves the
    /// source whole under one name or the other. A rename is asked for once.
    /// When its answer is lost the outcome is [`FreeNameRename::Unsettled`],
    /// never a guess, and the caller reads both names before it goes on.
    ///
    /// Probes: the rename, on a share one round trip, after the check that no
    /// link lies on the way to a destination under a library root (one
    /// resolve of its folder, and one of the root the first time). Only when
    /// something was not found, one read of the source to say which.
    pub fn rename_onto_free_name_blocking(&self, source: &Path, dest: &Path) -> FreeNameRename {
        if let Err(refused) = self.judge_write(dest.parent(), DiskVerb::Move, dest) {
            let refused = io::Error::from(refused);
            return match Refused::of(&refused) {
                Some(Refused::BehindLink) => FreeNameRename::DestinationBehindLink,
                _ => FreeNameRename::Failed(PathFault::of(refused)),
            };
        }
        match self.rename_no_replace_blocking(source, dest) {
            Ok(true) => FreeNameRename::Moved,
            Ok(false) => FreeNameRename::NotOffered,
            Err(error) => self.not_renamed(source, dest, error.into()),
        }
    }

    fn not_renamed(&self, source: &Path, dest: &Path, error: io::Error) -> FreeNameRename {
        if rename_is_unsettled(&error) {
            return FreeNameRename::Unsettled(PathFault::of(error));
        }
        if is_occupied_error(&error) || error.kind() == io::ErrorKind::DirectoryNotEmpty {
            return FreeNameRename::Occupied;
        }
        let elsewhere = is_cross_device_error(&error);
        let not_found = error.kind() == io::ErrorKind::NotFound;
        if (elsewhere || not_found)
            && (self.share_is_not_mounted(source) || self.share_is_not_mounted(dest))
        {
            return FreeNameRename::Failed(PathFault {
                cause: PathFaultCause::ShareNotConnected,
                source: error,
            });
        }
        if elsewhere {
            return FreeNameRename::DifferentVolume;
        }
        if not_found {
            return match self.read_name_blocking(source) {
                Ok(_) => FreeNameRename::DestinationFolderMissing,
                Err(fault) if fault.cause() == PathFaultCause::Missing => {
                    FreeNameRename::SourceMissing
                }
                Err(fault) => FreeNameRename::Failed(fault),
            };
        }
        // As the async move answers: before Windows had this rename the
        // caller's own reservation worked for these.
        if cfg!(windows) && !self.is_on_network_share(dest) {
            return FreeNameRename::NotOffered;
        }
        FreeNameRename::Failed(PathFault::of(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disks_error_kind_becomes_one_cause() {
        use io::ErrorKind as Kind;
        for (kind, cause) in [
            (Kind::NotFound, PathFaultCause::Missing),
            (Kind::PermissionDenied, PathFaultCause::AccessDenied),
            (Kind::HostUnreachable, PathFaultCause::HostUnreachable),
            (Kind::NetworkDown, PathFaultCause::HostUnreachable),
            (Kind::ConnectionRefused, PathFaultCause::ConnectionRefused),
            (Kind::TimedOut, PathFaultCause::TimedOut),
            (Kind::NotConnected, PathFaultCause::ConnectionLost),
            (Kind::StaleNetworkFileHandle, PathFaultCause::ConnectionLost),
            (Kind::NotADirectory, PathFaultCause::Other),
            (Kind::Other, PathFaultCause::Other),
        ] {
            assert_eq!(PathFault::of(kind.into()).cause(), cause, "{kind:?}");
        }
    }

    #[test]
    fn a_shares_problem_becomes_one_cause() {
        for (problem, cause) in [
            (ShareProblem::HostNotFound, PathFaultCause::HostUnreachable),
            (ShareProblem::GuestOnly, PathFaultCause::SignInRefused),
            (ShareProblem::ShareNotFound, PathFaultCause::ShareNotFound),
            (ShareProblem::NotBuiltIn, PathFaultCause::ShareNotConnected),
            (ShareProblem::BadAnswer, PathFaultCause::Other),
        ] {
            assert_eq!(PathFaultCause::of_problem(problem), cause, "{problem:?}");
        }
    }

    #[test]
    fn only_a_rename_without_an_answer_is_unsettled() {
        use io::ErrorKind as Kind;
        for kind in [Kind::TimedOut, Kind::ConnectionReset, Kind::NotConnected] {
            assert!(rename_is_unsettled(&kind.into()), "{kind:?}");
        }
        for kind in [
            Kind::AlreadyExists,
            Kind::NotFound,
            Kind::PermissionDenied,
            Kind::CrossesDevices,
            Kind::Unsupported,
        ] {
            assert!(!rename_is_unsettled(&kind.into()), "{kind:?}");
        }
        #[cfg(unix)]
        assert!(rename_is_unsettled(&io::Error::from_raw_os_error(
            libc::EIO
        )));
    }
}
