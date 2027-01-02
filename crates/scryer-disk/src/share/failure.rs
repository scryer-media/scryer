//! Why a call on a share failed, as a type carried inside the `io::Error`
//! the disk seam returns.

use std::io;

use smb_share::{DialRefused, ShareError};

/// Why a call on a share failed.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ShareFailure {
    /// The share's own answer.
    #[error("{0}")]
    Share(ShareError),
    /// No answer within the time one call is given.
    #[error("the share did not answer in time")]
    TimedOut,
    /// The last connection attempt failed and the next is not due yet.
    #[error("the share cannot be reached; the next attempt is not due yet")]
    Waiting,
    #[error("{0}")]
    Unsupported(ShareUnsupported),
    #[error("{0}")]
    Path(UnusablePath),
    /// The thread that carries calls to shares could not be started, or
    /// stopped before it answered.
    #[error("calls to shares cannot be carried out")]
    NoDriver,
}

/// What a share is not asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ShareUnsupported {
    #[error("links on a share are not followed")]
    FollowingLinks,
    #[error("links are not made on a share")]
    MakingLinks,
    #[error("a file on a share is written whole, never in place")]
    WritingInPlace,
    #[error("a file on a share cannot be read while it is written")]
    ReadingWhatIsBeingWritten,
    #[error("the file was opened to read")]
    WritingAFileOpenedToRead,
    #[error("the file was opened to write")]
    ReadingAFileOpenedToWrite,
    #[error("the file was already given its name")]
    WritingAFinishedFile,
}

/// Why a path cannot name anything on a share.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum UnusablePath {
    #[error("the path is not under the share's root")]
    OutsideRoot,
    #[error("the path has a component that is not a plain name")]
    NotPlain,
    #[error("the path has a name that is not Unicode")]
    NotUnicode,
}

impl ShareFailure {
    /// The failure an error from a share carries.
    pub fn of(error: &io::Error) -> Option<&Self> {
        error.get_ref().and_then(|inner| inner.downcast_ref())
    }

    /// Whether the connection is gone, so the next call needs a new one.
    pub(super) fn lost_connection(&self) -> bool {
        matches!(
            self,
            Self::Share(
                ShareError::ConnectionLost
                    | ShareError::ServerUnresponsive
                    | ShareError::Tampered
                    | ShareError::EncryptionRequired
            ) | Self::TimedOut
        )
    }

    /// Whether a call that failed so may still have changed the share: it
    /// was sent, or may have been, and no answer that can be trusted came
    /// back. A failure while connecting that reads like a lost answer counts
    /// as one: the two are not told apart here.
    pub(crate) fn leaves_change_unsettled(&self) -> bool {
        match self {
            Self::TimedOut | Self::NoDriver => true,
            Self::Waiting | Self::Unsupported(_) | Self::Path(_) => false,
            Self::Share(error) => match error {
                ShareError::ConnectionLost
                | ShareError::ServerUnresponsive
                | ShareError::Tampered
                | ShareError::EncryptionRequired
                | ShareError::ShortWrite { .. }
                | ShareError::UploadInterrupted
                | ShareError::RangeUnknown { .. }
                | ShareError::Malformed => true,
                ShareError::Dial(_)
                | ShareError::SignInRefused
                | ShareError::GuestRefused
                | ShareError::SessionRefused
                | ShareError::EncryptionUnavailable
                | ShareError::AccessDenied
                | ShareError::NotFound
                | ShareError::AlreadyExists
                | ShareError::NotADirectory
                | ShareError::IsADirectory
                | ShareError::IsALink
                | ShareError::DirectoryNotEmpty
                | ShareError::InUse
                | ShareError::ReadOnly
                | ShareError::NoRoom
                | ShareError::QuotaExceeded
                | ShareError::NameInvalid(_)
                | ShareError::LinksUnsupported
                | ShareError::CopyUnsupported
                | ShareError::SourceChanged
                | ShareError::CopyIncomplete { .. }
                | ShareError::DifferentShare
                | ShareError::TooLarge { .. }
                | ShareError::FieldTooLong { .. }
                | ShareError::FlushUnsupported
                | ShareError::SparseUnsupported
                | ShareError::ReserveUnsupported
                | ShareError::VerifyFailed(_)
                | ShareError::ResumeRefused(_)
                | ShareError::CheckpointUnreadable
                | ShareError::ShareNotFound
                | ShareError::Protocol { .. } => false,
            },
        }
    }

    /// The kind the rest of the disk service reads. A share that cannot be
    /// reached, signed in to or found is never `NotFound`: that would say a
    /// file is missing when nothing was learned about it.
    fn kind(&self) -> io::ErrorKind {
        use io::ErrorKind as Kind;
        match self {
            Self::TimedOut => Kind::TimedOut,
            Self::Waiting => Kind::HostUnreachable,
            Self::Unsupported(_) => Kind::Unsupported,
            Self::Path(_) => Kind::InvalidFilename,
            Self::NoDriver => Kind::Other,
            Self::Share(error) => match error {
                ShareError::Dial(refused) => match refused {
                    DialRefused::RouteDown => Kind::NetworkUnreachable,
                    DialRefused::Refused => Kind::ConnectionRefused,
                    DialRefused::Unreachable | DialRefused::NameNotFound => Kind::HostUnreachable,
                },
                ShareError::ConnectionLost => Kind::ConnectionReset,
                ShareError::ServerUnresponsive => Kind::TimedOut,
                ShareError::AccessDenied
                | ShareError::ReadOnly
                | ShareError::SignInRefused
                | ShareError::GuestRefused
                | ShareError::SessionRefused => Kind::PermissionDenied,
                ShareError::NotFound => Kind::NotFound,
                ShareError::AlreadyExists => Kind::AlreadyExists,
                ShareError::NotADirectory => Kind::NotADirectory,
                ShareError::IsADirectory => Kind::IsADirectory,
                ShareError::DirectoryNotEmpty => Kind::DirectoryNotEmpty,
                ShareError::InUse => Kind::ResourceBusy,
                ShareError::NoRoom => Kind::StorageFull,
                ShareError::QuotaExceeded => Kind::QuotaExceeded,
                ShareError::NameInvalid(_) => Kind::InvalidFilename,
                // A link where a file was to be opened: none is followed.
                ShareError::IsALink
                | ShareError::LinksUnsupported
                | ShareError::CopyUnsupported
                | ShareError::FlushUnsupported
                | ShareError::SparseUnsupported
                | ShareError::ReserveUnsupported => Kind::Unsupported,
                ShareError::DifferentShare => Kind::CrossesDevices,
                ShareError::TooLarge { .. } => Kind::FileTooLarge,
                ShareError::FieldTooLong { .. } => Kind::InvalidInput,
                ShareError::ShortWrite { .. } => Kind::WriteZero,
                ShareError::VerifyFailed(_)
                | ShareError::SourceChanged
                | ShareError::Tampered
                | ShareError::Malformed => Kind::InvalidData,
                ShareError::EncryptionUnavailable
                | ShareError::EncryptionRequired
                | ShareError::CopyIncomplete { .. }
                | ShareError::UploadInterrupted
                | ShareError::RangeUnknown { .. }
                | ShareError::ResumeRefused(_)
                | ShareError::CheckpointUnreadable
                | ShareError::ShareNotFound
                | ShareError::Protocol { .. } => Kind::Other,
            },
        }
    }
}

impl From<ShareFailure> for io::Error {
    fn from(failure: ShareFailure) -> Self {
        io::Error::new(failure.kind(), failure)
    }
}

pub(super) fn failed(failure: ShareFailure) -> io::Error {
    failure.into()
}

pub(super) fn unsupported(what: ShareUnsupported) -> io::Error {
    ShareFailure::Unsupported(what).into()
}
