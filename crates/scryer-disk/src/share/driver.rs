//! The connection to a share, and the thread its calls run on.
//!
//! The disk seam is blocking and the share crate is not, so every call is
//! handed to a small runtime of its own and waited for. That runtime is made
//! by the first call to any share and kept for the life of the process: two
//! threads, idle when no share is in use.

use std::future::Future;
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::pin::Pin;
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

use smb_share::{Share, ShareError};

use super::ShareTimings;
use super::failure::ShareFailure;

/// Opens a connection to the share. Called again after each one is lost.
pub trait Connect: Send + Sync + 'static {
    fn connect(&self) -> Pin<Box<dyn Future<Output = Result<Share, ShareError>> + Send + '_>>;
}

fn runtime() -> Result<&'static tokio::runtime::Handle, ShareFailure> {
    static RUNTIME: OnceLock<Option<tokio::runtime::Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .thread_name("scryer-share")
                .enable_time()
                .enable_io()
                .build()
                .inspect_err(|error| tracing::error!(%error, "no thread for calls to shares"))
                .ok()
        })
        .as_ref()
        .map(tokio::runtime::Runtime::handle)
        .ok_or(ShareFailure::NoDriver)
}

/// Runs `call` on the shares' runtime and waits for it, at most `limit`.
/// The call is dropped when its time is up.
pub(super) fn run<T: Send + 'static>(
    limit: Duration,
    call: impl Future<Output = T> + Send + 'static,
) -> Result<T, ShareFailure> {
    let (answer, answered) = mpsc::sync_channel(1);
    runtime()?.spawn(async move {
        // The waiter is gone only when its thread is; nothing to tell.
        let _ = answer.send(tokio::time::timeout(limit, call).await);
    });
    answered
        .recv()
        .map_err(|_| ShareFailure::NoDriver)?
        .map_err(|_| ShareFailure::TimedOut)
}

/// One share's connection: made by the first call, replaced after it is
/// lost, and not retried sooner than the wait its failures have earned.
pub(crate) struct Link {
    connect: Arc<dyn Connect>,
    timings: ShareTimings,
    state: tokio::sync::Mutex<State>,
    now: fn() -> Instant,
}

#[derive(Default)]
struct State {
    /// The connection in use, and which one it is.
    share: Option<(u64, Share)>,
    made: u64,
    /// Failed connections since the last one that worked.
    failures: u32,
    /// The earliest the next connection is tried.
    not_before: Option<Instant>,
    /// Why the last connection failed.
    last: Option<ShareFailure>,
}

impl Link {
    pub(crate) fn new(connect: Arc<dyn Connect>, timings: ShareTimings) -> Self {
        Self {
            connect,
            timings,
            state: tokio::sync::Mutex::default(),
            now: Instant::now,
        }
    }

    /// A handle to the connection, connecting when there is none. One
    /// caller connects; the rest wait for its answer.
    async fn share(&self) -> Result<(u64, Share), ShareFailure> {
        let mut state = self.state.lock().await;
        if let Some((which, share)) = &state.share {
            return Ok((*which, share.clone_handle()));
        }
        if state.not_before.is_some_and(|due| (self.now)() < due) {
            return Err(state.last.clone().unwrap_or(ShareFailure::Waiting));
        }
        let connected = tokio::time::timeout(self.timings.connect, self.connect.connect()).await;
        let failure = match connected {
            Ok(Ok(share)) => {
                state.made += 1;
                state.failures = 0;
                state.not_before = None;
                state.last = None;
                let which = state.made;
                let handle = share.clone_handle();
                state.share = Some((which, share));
                return Ok((which, handle));
            }
            Ok(Err(error)) => ShareFailure::Share(error),
            Err(_) => ShareFailure::TimedOut,
        };
        state.failures = state.failures.saturating_add(1);
        state.not_before = Some((self.now)() + backoff(&self.timings, state.failures));
        state.last = Some(failure.clone());
        Err(failure)
    }

    /// Forgets connection `which`, so the next call makes a new one.
    async fn lost(&self, which: u64) {
        let mut state = self.state.lock().await;
        if state
            .share
            .as_ref()
            .is_some_and(|(current, _)| *current == which)
        {
            state.share = None;
        }
    }

    async fn once<T, F>(&self, call: impl FnOnce(Share) -> F) -> Result<T, ShareFailure>
    where
        F: Future<Output = Result<T, ShareError>>,
    {
        let (which, share) = self.share().await?;
        let failure = match tokio::time::timeout(self.timings.call, call(share)).await {
            Ok(Ok(answer)) => return Ok(answer),
            Ok(Err(error)) => ShareFailure::Share(error),
            Err(_) => ShareFailure::TimedOut,
        };
        if failure.lost_connection() {
            self.lost(which).await;
        }
        Err(failure)
    }

    /// The longest a call that may connect, and may be asked twice, can take.
    fn patience(&self) -> Duration {
        (self.timings.connect + self.timings.call).saturating_mul(2)
    }

    /// A call that changes nothing, so it is asked once more, on a new
    /// connection, when the connection it was asked on is lost.
    pub(crate) fn read<T, F>(
        self: &Arc<Self>,
        call: impl Fn(Share) -> F + Send + Sync + 'static,
    ) -> io::Result<T>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, ShareError>> + Send,
    {
        let link = Arc::clone(self);
        let answer = run(self.patience(), async move {
            match link.once(&call).await {
                Err(failure) if failure.lost_connection() => link.once(&call).await,
                answer => answer,
            }
        });
        Ok(answer??)
    }

    /// A call that changes the share: asked once, whatever happens to it.
    pub(crate) fn change<T, F>(
        self: &Arc<Self>,
        call: impl FnOnce(Share) -> F + Send + 'static,
    ) -> io::Result<T>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, ShareError>> + Send,
    {
        let link = Arc::clone(self);
        let answer = run(self.patience(), async move { link.once(call).await });
        Ok(answer??)
    }

    /// A call on something already open on the share (a listing, a file),
    /// which lives and dies with the connection it was opened on.
    pub(crate) fn wait<T: Send + 'static>(
        &self,
        call: impl Future<Output = Result<T, ShareError>> + Send + 'static,
    ) -> io::Result<T> {
        Ok(self.hold(call)?.map_err(ShareFailure::Share)?)
    }

    /// [`Self::wait`] for a call whose answer is not a share's result.
    pub(crate) fn hold<T: Send + 'static>(
        &self,
        call: impl Future<Output = T> + Send + 'static,
    ) -> Result<T, ShareFailure> {
        run(self.timings.call, call)
    }
}

/// The wait after `failures` failed connections in a row: doubled each time
/// up to the most allowed, then shortened by up to half so that several
/// roots on one server do not all return at the same instant.
fn backoff(timings: &ShareTimings, failures: u32) -> Duration {
    let doublings = failures.saturating_sub(1).min(31);
    let wait = timings
        .backoff_first
        .saturating_mul(1 << doublings)
        .min(timings.backoff_most);
    let spread = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish()
        % 512;
    wait.mul_f64(1.0 - spread as f64 / 1024.0)
}

#[cfg(test)]
impl Link {
    /// A link whose clock the test moves.
    pub(crate) fn with_clock(
        connect: Arc<dyn Connect>,
        timings: ShareTimings,
        now: fn() -> Instant,
    ) -> Self {
        Self {
            now,
            ..Self::new(connect, timings)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_doubles_to_its_most_and_is_never_under_half() {
        let timings = ShareTimings {
            backoff_first: Duration::from_secs(1),
            backoff_most: Duration::from_secs(60),
            ..ShareTimings::default()
        };
        for (failures, whole) in [
            (1, 1),
            (2, 2),
            (3, 4),
            (6, 32),
            (7, 60),
            (40, 60),
            (u32::MAX, 60),
        ] {
            let whole = Duration::from_secs(whole);
            for _ in 0..32 {
                let wait = backoff(&timings, failures);
                assert!(wait <= whole && wait > whole / 2, "{failures}: {wait:?}");
            }
        }
    }
}
