//! A share the backend dials itself: the socket, the sign-in, and the
//! one-off calls made before a share is mounted.

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::Arc;

use smb_share::{
    ConnectOptions, Credentials, DialRefused, Share, ShareDial, ShareError, ShareTarget, Stream,
};

use super::driver::{Connect, run};
use super::failure::ShareFailure;
use super::{ShareBackend, ShareTimings};
use crate::capacity::FilesystemSpace;
use crate::network::{
    NetworkShare, NetworkShareCheck, ShareProblem, ShareProtection, ShareProtectionCause,
};

/// The most addresses of one name that are tried.
const MOST_ADDRESSES: usize = 4;

/// Opens the TCP connection a share runs on.
struct TcpDial;

#[async_trait::async_trait]
impl ShareDial for TcpDial {
    async fn dial(&self, target: &ShareTarget) -> Result<Box<dyn Stream>, DialRefused> {
        let addresses = tokio::net::lookup_host((target.host.as_str(), target.port))
            .await
            .map_err(|_| DialRefused::NameNotFound)?
            .take(MOST_ADDRESSES)
            .collect::<Vec<_>>();
        let mut refused = DialRefused::NameNotFound;
        for address in addresses {
            match tokio::net::TcpStream::connect(address).await {
                Ok(stream) => {
                    // Requests are small and answered one by one.
                    let _ = stream.set_nodelay(true);
                    return Ok(Box::new(stream));
                }
                Err(error) => refused = dial_refusal(&error),
            }
        }
        Err(refused)
    }
}

fn dial_refusal(error: &io::Error) -> DialRefused {
    use io::ErrorKind as Kind;
    match error.kind() {
        Kind::ConnectionRefused => DialRefused::Refused,
        Kind::NetworkUnreachable | Kind::NetworkDown => DialRefused::RouteDown,
        _ => DialRefused::Unreachable,
    }
}

/// Connections to one described share.
struct Dialled {
    share: NetworkShare,
}

impl Dialled {
    fn credentials(&self) -> Credentials {
        Credentials::new(
            self.share.user(),
            self.share.password(),
            self.share.domain(),
        )
    }

    fn options(&self) -> ConnectOptions {
        ConnectOptions {
            require_encryption: self.share.requires_encryption(),
            ..ConnectOptions::default()
        }
    }
}

impl Connect for Dialled {
    fn connect(&self) -> Pin<Box<dyn Future<Output = Result<Share, ShareError>> + Send + '_>> {
        Box::pin(Share::connect(
            Arc::new(TcpDial),
            ShareTarget {
                host: self.share.host().to_string(),
                port: self.share.port(),
                share: self.share.share().to_string(),
            },
            self.credentials(),
            self.options(),
        ))
    }
}

impl ShareBackend {
    /// A backend for `root` that dials the described share itself.
    pub(crate) fn dialling(root: std::path::PathBuf, share: NetworkShare) -> Self {
        Self::new(root, Arc::new(Dialled { share }), ShareTimings::default())
    }
}

/// [`crate::Disk::check_network_share`].
pub(crate) fn check(share: &NetworkShare) -> Result<NetworkShareCheck, ShareProblem> {
    let timings = ShareTimings::default();
    let dialled = Dialled {
        share: share.clone(),
    };
    let answer = run(timings.connect + timings.call, async move {
        let share = dialled.connect().await?;
        let space = share.free_space().await;
        // Read after a call, which can change what protects the connection.
        let connection = share.capabilities();
        share.close().await;
        space.map(|space| (space, connection.protection, connection.protection_cause))
    });
    match answer {
        Ok(Ok((space, protection, cause))) => Ok(NetworkShareCheck {
            space: FilesystemSpace {
                total_bytes: space.total_bytes,
                available_bytes: space.free_bytes,
            },
            protection: protected(protection),
            protection_cause: protection_cause(cause),
        }),
        Ok(Err(error)) => Err(problem(&ShareFailure::Share(error)).unwrap_or(ShareProblem::Other)),
        Err(failure) => Err(problem(&failure).unwrap_or(ShareProblem::Other)),
    }
}

fn protected(protection: smb_share::Protection) -> ShareProtection {
    match protection {
        smb_share::Protection::Encrypted => ShareProtection::Encrypted,
        smb_share::Protection::Signed => ShareProtection::Signed,
        smb_share::Protection::Unprotected => ShareProtection::Unprotected,
    }
}

fn protection_cause(cause: smb_share::ProtectionCause) -> ShareProtectionCause {
    use smb_share::ProtectionCause as Cause;
    match cause {
        Cause::CallerRequired => ShareProtectionCause::RequiredHere,
        Cause::ServerRequired => ShareProtectionCause::RequiredByServer,
        Cause::SlowSigning => ShareProtectionCause::FasterThanSigning,
        Cause::EncryptionRefused => ShareProtectionCause::EncryptionNotAnswered,
        Cause::NothingMoreAsked => ShareProtectionCause::NothingMoreAsked,
        Cause::NoKey => ShareProtectionCause::NoAccount,
    }
}

/// [`crate::Disk::list_network_shares`].
pub(crate) fn list_shares(server: &NetworkShare) -> Result<Vec<String>, ShareProblem> {
    let timings = ShareTimings::default();
    let dialled = Dialled {
        share: server.clone(),
    };
    let answer = run(timings.connect + timings.call, async move {
        Share::list_shares(
            Arc::new(TcpDial),
            dialled.share.host(),
            dialled.share.port(),
            dialled.credentials(),
        )
        .await
    });
    match answer {
        Ok(Ok(names)) => Ok(names),
        Ok(Err(error)) => Err(problem(&ShareFailure::Share(error)).unwrap_or(ShareProblem::Other)),
        Err(failure) => Err(problem(&failure).unwrap_or(ShareProblem::Other)),
    }
}

/// [`ShareProblem::of`].
pub(crate) fn problem_of(error: &io::Error) -> Option<ShareProblem> {
    ShareFailure::of(error).and_then(problem)
}

/// The share's own trouble in a failure; `None` when the failure is about
/// the file or folder that was asked for.
fn problem(failure: &ShareFailure) -> Option<ShareProblem> {
    Some(match failure {
        ShareFailure::TimedOut => ShareProblem::TimedOut,
        ShareFailure::Waiting => ShareProblem::Unreachable,
        ShareFailure::NoDriver => ShareProblem::Other,
        ShareFailure::Unsupported(_) | ShareFailure::Path(_) => return None,
        ShareFailure::Share(error) => match error {
            ShareError::Dial(DialRefused::NameNotFound) => ShareProblem::HostNotFound,
            ShareError::Dial(DialRefused::Refused) => ShareProblem::ConnectionRefused,
            ShareError::Dial(DialRefused::Unreachable | DialRefused::RouteDown) => {
                ShareProblem::Unreachable
            }
            ShareError::ConnectionLost => ShareProblem::ConnectionLost,
            ShareError::ServerUnresponsive => ShareProblem::TimedOut,
            ShareError::SignInRefused => ShareProblem::SignInRefused,
            ShareError::GuestRefused => ShareProblem::GuestOnly,
            ShareError::SessionRefused => ShareProblem::SessionRefused,
            ShareError::EncryptionUnavailable => ShareProblem::EncryptionUnavailable,
            ShareError::EncryptionRequired => ShareProblem::EncryptionRequired,
            ShareError::ShareNotFound => ShareProblem::ShareNotFound,
            ShareError::Tampered | ShareError::Malformed => ShareProblem::BadAnswer,
            ShareError::AccessDenied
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
            | ShareError::ShortWrite { .. }
            | ShareError::UploadInterrupted
            | ShareError::RangeUnknown { .. }
            | ShareError::FlushUnsupported
            | ShareError::SparseUnsupported
            | ShareError::ReserveUnsupported
            | ShareError::VerifyFailed(_)
            | ShareError::ResumeRefused(_)
            | ShareError::CheckpointUnreadable
            | ShareError::Protocol { .. } => return None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_of_the_share_is_a_problem_and_one_of_a_file_is_not() {
        let unreachable: io::Error =
            ShareFailure::Share(ShareError::Dial(DialRefused::NameNotFound)).into();
        assert_eq!(problem_of(&unreachable), Some(ShareProblem::HostNotFound));
        let signed_out: io::Error = ShareFailure::Share(ShareError::SignInRefused).into();
        assert_eq!(problem_of(&signed_out), Some(ShareProblem::SignInRefused));
        let no_session: io::Error = ShareFailure::Share(ShareError::SessionRefused).into();
        assert_eq!(problem_of(&no_session), Some(ShareProblem::SessionRefused));
        let no_key: io::Error = ShareFailure::Share(ShareError::EncryptionRequired).into();
        assert_eq!(problem_of(&no_key), Some(ShareProblem::EncryptionRequired));
        for of_a_file in [
            ShareError::IsALink,
            ShareError::SourceChanged,
            ShareError::CopyIncomplete { copied: 1, len: 2 },
            ShareError::CopyUnsupported,
        ] {
            let error: io::Error = ShareFailure::Share(of_a_file.clone()).into();
            assert_eq!(problem_of(&error), None, "{of_a_file:?}");
        }
        let waiting: io::Error = ShareFailure::Waiting.into();
        assert_eq!(problem_of(&waiting), Some(ShareProblem::Unreachable));
        let missing: io::Error = ShareFailure::Share(ShareError::NotFound).into();
        assert_eq!(problem_of(&missing), None);
        let local = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(problem_of(&local), None);
    }

    #[test]
    fn a_refused_socket_reads_as_its_kind() {
        let refused = io::Error::from(io::ErrorKind::ConnectionRefused);
        assert_eq!(dial_refusal(&refused), DialRefused::Refused);
        let down = io::Error::from(io::ErrorKind::NetworkUnreachable);
        assert_eq!(dial_refusal(&down), DialRefused::RouteDown);
        let late = io::Error::from(io::ErrorKind::TimedOut);
        assert_eq!(dial_refusal(&late), DialRefused::Unreachable);
    }
}
