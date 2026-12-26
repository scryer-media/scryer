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
use crate::network::{NetworkShare, ShareProblem};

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
pub(crate) fn check(share: &NetworkShare) -> Result<FilesystemSpace, ShareProblem> {
    let timings = ShareTimings::default();
    let dialled = Dialled {
        share: share.clone(),
    };
    let answer = run(timings.connect + timings.call, async move {
        let share = dialled.connect().await?;
        let space = share.free_space().await;
        share.close().await;
        space
    });
    match answer {
        Ok(Ok(space)) => Ok(FilesystemSpace {
            total_bytes: space.total_bytes,
            available_bytes: space.free_bytes,
        }),
        Ok(Err(error)) => Err(problem(&ShareFailure::Share(error)).unwrap_or(ShareProblem::Other)),
        Err(failure) => Err(problem(&failure).unwrap_or(ShareProblem::Other)),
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
            ShareError::EncryptionUnavailable => ShareProblem::EncryptionUnavailable,
            ShareError::ShareNotFound => ShareProblem::ShareNotFound,
            // The server takes no session from this account, or none without
            // one, so no file on the share was asked about.
            ShareError::SessionRefused | ShareError::EncryptionRequired => {
                ShareProblem::AccessDenied
            }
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
            | ShareError::DifferentShare
            | ShareError::TooLarge { .. }
            | ShareError::ShortWrite { .. }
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
        for refused in [ShareError::SessionRefused, ShareError::EncryptionRequired] {
            let refused: io::Error = ShareFailure::Share(refused).into();
            assert_eq!(refused.kind(), io::ErrorKind::PermissionDenied);
            assert_eq!(problem_of(&refused), Some(ShareProblem::AccessDenied));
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
