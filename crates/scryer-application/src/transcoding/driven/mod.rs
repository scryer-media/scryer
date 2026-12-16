//! What is shared by the code that runs processes for transcoding in
//! Scryer's own process: a task that ends with its handle ([`AbortOnDrop`]),
//! the job ids run folders are named with, and the reading of an ffmpeg's
//! listings ([`listings`]).

pub mod listings;

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::task::JoinHandle;

/// The longest job id a run folder is named with.
const MAX_JOB_ID_CHARS: usize = 64;

/// A task that is aborted when its handle is dropped, so nothing a probe or a
/// run started outlives it.
pub(crate) struct AbortOnDrop<T>(JoinHandle<T>);

impl<T> AbortOnDrop<T> {
    pub(crate) fn spawn<F>(task: F) -> Self
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        Self(tokio::spawn(task))
    }
}

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl<T> Future for AbortOnDrop<T> {
    type Output = Result<T, tokio::task::JoinError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0).poll(cx)
    }
}

/// Whether `job_id` is one a run folder is named with: plain letters,
/// digits and dashes, and not too long.
pub(crate) fn plain_job_id(job_id: &str) -> bool {
    !job_id.is_empty()
        && job_id.len() <= MAX_JOB_ID_CHARS
        && job_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}
