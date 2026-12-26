//! A copy from one name on a share to another, made by the server.

use std::io;
use std::sync::Arc;

use smb_share::{CopyAbort, ServerCopy, ShareError, SharePath};

use super::calls::ShareCall;
use super::driver::Link;
use super::failure::{ShareFailure, ShareUnsupported};
use crate::backend::{ServerCopyAborted, ServerCopyFailed, ServerCopying};

/// Starts a copy of `from` to the new name `to`, or `None` when the server
/// copies no files.
pub(super) fn start(
    link: &Arc<Link>,
    from: SharePath,
    to: SharePath,
) -> io::Result<Option<Box<dyn ServerCopying>>> {
    Ok(link.start_copy(from, to)?.map(|(which, copy)| {
        Box::new(Copying {
            link: Arc::clone(link),
            which,
            len: copy.len(),
            copied: 0,
            copy: Arc::new(tokio::sync::Mutex::new(Some(copy))),
        }) as Box<dyn ServerCopying>
    }))
}

/// Dropped before it is finished or aborted, it has the share client remove
/// the new file in the background.
struct Copying {
    link: Arc<Link>,
    /// The connection the copy lives and dies with.
    which: u64,
    len: u64,
    copied: u64,
    /// Shared with the call under way, so that a step whose time ran out
    /// leaves the copy here to be aborted. `None` once finished or aborted.
    copy: Arc<tokio::sync::Mutex<Option<ServerCopy>>>,
}

fn over() -> ShareFailure {
    ShareFailure::Unsupported(ShareUnsupported::WritingAFinishedFile)
}

impl Copying {
    fn failed(&self, failure: ShareFailure) -> ServerCopyFailed {
        match &failure {
            ShareFailure::Share(ShareError::CopyUnsupported) if self.copied == 0 => {
                ServerCopyFailed::NotOffered(failure.into())
            }
            ShareFailure::Share(ShareError::SourceChanged) => {
                ServerCopyFailed::SourceChanged(failure.into())
            }
            _ => ServerCopyFailed::Other(failure.into()),
        }
    }
}

impl ServerCopying for Copying {
    fn len(&self) -> u64 {
        self.len
    }

    fn step(&mut self) -> Result<u64, ServerCopyFailed> {
        let copy = Arc::clone(&self.copy);
        let stepped = self
            .link
            .hold_on(self.which, ShareCall::CopyStep, async move {
                match copy.lock().await.as_mut() {
                    Some(copy) => copy.step().await.map(Some),
                    None => Ok(None),
                }
            });
        match stepped {
            Ok(Some(progress)) => {
                self.copied = progress.copied;
                Ok(progress.copied)
            }
            Ok(None) => Err(self.failed(over())),
            Err(failure) => Err(self.failed(failure)),
        }
    }

    fn finish(self: Box<Self>) -> Result<(), ServerCopyFailed> {
        let copy = Arc::clone(&self.copy);
        let finished = self
            .link
            .hold_on(self.which, ShareCall::FinishCopy, async move {
                let copy = copy.lock().await.take();
                match copy {
                    Some(copy) => copy.finish().await.map(Some),
                    None => Ok(None),
                }
            });
        match finished {
            Ok(Some(len)) if len == self.len => Ok(()),
            Ok(Some(copied)) => Err(self.failed(ShareFailure::Share(ShareError::CopyIncomplete {
                copied,
                len: self.len,
            }))),
            Ok(None) => Err(self.failed(over())),
            Err(failure) => Err(self.failed(failure)),
        }
    }

    fn abort(self: Box<Self>) -> ServerCopyAborted {
        let copy = Arc::clone(&self.copy);
        let aborted = self
            .link
            .hold_on(self.which, ShareCall::AbortCopy, async move {
                let copy = copy.lock().await.take();
                Ok(match copy {
                    Some(copy) => Some(copy.abort().await),
                    None => None,
                })
            });
        let told = |error| ShareFailure::Share(error).into();
        match aborted {
            Ok(Some(CopyAbort::Removed)) => ServerCopyAborted::Removed,
            Ok(Some(CopyAbort::Kept(error))) => ServerCopyAborted::Kept(told(error)),
            Ok(Some(CopyAbort::Unconfirmed(error))) => ServerCopyAborted::Unconfirmed(told(error)),
            Ok(None) => ServerCopyAborted::Unconfirmed(over().into()),
            // No answer in time, or none at all: nothing was learned.
            Err(failure) => ServerCopyAborted::Unconfirmed(failure.into()),
        }
    }
}
