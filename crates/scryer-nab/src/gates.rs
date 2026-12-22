//! Request pacing owned by the engine, kept in the configured indexer's state.
//!
//! The host supplies atomic state and monotonic time; these gates choose the
//! policy and wait themselves, including when several futures of one
//! configured indexer race to start requests. State values are a monotonic
//! instant as eight little-endian bytes.

use scryer_plugin_sdk::{
    IndexerSearchIncompleteReason, IndexerSearchPluginError, PluginErrorCode, PluginErrorDetails,
};

use crate::context::NabContext;
use crate::error::{NabError, plugin_error};

/// A required wait that cannot complete before the operation deadline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeadlineExceeded {
    pub retry_after_ms: u64,
}

/// Sleep only when the current operation has enough time left for it.
pub async fn sleep_until_deadline<C: NabContext>(
    ctx: &C,
    duration_ms: u64,
) -> Result<(), DeadlineExceeded> {
    if duration_ms == 0 {
        return Ok(());
    }
    let remaining_ms = ctx
        .operation_deadline_monotonic_ms()
        .saturating_sub(ctx.monotonic_now_ms());
    if duration_ms > remaining_ms {
        return Err(DeadlineExceeded {
            retry_after_ms: duration_ms,
        });
    }
    ctx.sleep(duration_ms).await;
    Ok(())
}

/// The typed deferred search outcome for a wait the deadline does not allow.
pub fn deadline_deferred_error(wait: DeadlineExceeded) -> NabError {
    let retry_after_seconds =
        i64::try_from(wait.retry_after_ms.div_ceil(1_000)).unwrap_or(i64::MAX);
    plugin_error(
        PluginErrorCode::UpstreamUnavailable,
        "indexer search deferred by upstream pacing",
    )
    .debug("the operation deadline expires before the next upstream request may start")
    .retry_after_seconds(retry_after_seconds)
    .details(PluginErrorDetails::IndexerSearch(
        IndexerSearchPluginError::Deferred {
            reason: IndexerSearchIncompleteReason::RateLimited,
            retry_after_seconds: Some(retry_after_seconds),
        },
    ))
    .into_error()
}

fn stored_instant(value: Option<&[u8]>) -> Option<u64> {
    value
        .and_then(|value| value.try_into().ok())
        .map(u64::from_le_bytes)
}

/// Evenly spaced request starts for one configured indexer.
#[derive(Clone, Debug)]
pub struct StartRateGate {
    state_key: String,
    interval_ms: u64,
}

impl StartRateGate {
    /// `starts` requests per `interval_ms`; zero counts as one.
    pub fn new(state_key: impl Into<String>, starts: u32, interval_ms: u64) -> Self {
        let starts = u64::from(starts.max(1));
        Self {
            state_key: state_key.into(),
            interval_ms: interval_ms.max(1).div_ceil(starts).max(1),
        }
    }

    /// Wait until this request may begin: one interval after the previous
    /// start recorded for this indexer, or at once when none is recorded.
    pub async fn acquire<C: NabContext>(&self, ctx: &C) -> Result<(), DeadlineExceeded> {
        loop {
            let expected = ctx.state_get(&self.state_key);
            let previous = stored_instant(expected.as_deref());
            let now = ctx.monotonic_now_ms();
            // The clock starts near zero with each configured client, so a
            // first start must not be derived by subtracting from `now`.
            let eligible_at = previous.map_or(now, |start| start.saturating_add(self.interval_ms));
            if eligible_at > now {
                sleep_until_deadline(ctx, eligible_at.saturating_sub(now)).await?;
                continue;
            }
            if ctx.state_cas(
                &self.state_key,
                expected.as_deref(),
                Some(&now.to_le_bytes()),
            ) {
                return Ok(());
            }
        }
    }
}

/// A cooldown shared by every concurrent request of one configured indexer.
#[derive(Clone, Debug)]
pub struct CooldownGate {
    state_key: String,
}

impl CooldownGate {
    pub fn new(state_key: impl Into<String>) -> Self {
        Self {
            state_key: state_key.into(),
        }
    }

    /// Delay a request until any recorded cooldown has elapsed.
    pub async fn wait<C: NabContext>(&self, ctx: &C) -> Result<(), DeadlineExceeded> {
        loop {
            let until = stored_instant(ctx.state_get(&self.state_key).as_deref()).unwrap_or(0);
            let now = ctx.monotonic_now_ms();
            if until <= now {
                return Ok(());
            }
            sleep_until_deadline(ctx, until.saturating_sub(now)).await?;
        }
    }

    /// Extend the cooldown without shortening a longer concurrent one.
    ///
    /// Gives up after a bounded number of lost races; the request that won
    /// has recorded a cooldown of its own by then.
    pub fn defer_for<C: NabContext>(&self, ctx: &C, duration_ms: u64) {
        let requested_until = ctx.monotonic_now_ms().saturating_add(duration_ms);
        for _ in 0..MAX_CAS_ATTEMPTS {
            let expected = ctx.state_get(&self.state_key);
            let existing_until = stored_instant(expected.as_deref()).unwrap_or(0);
            let replacement = existing_until.max(requested_until);
            if ctx.state_cas(
                &self.state_key,
                expected.as_deref(),
                Some(&replacement.to_le_bytes()),
            ) {
                return;
            }
        }
    }
}

/// Lost compare-and-swap races tolerated before a state update gives up.
pub(crate) const MAX_CAS_ATTEMPTS: usize = 64;

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    use scryer_plugin_sdk::PluginNewznabProfile;
    use scryer_plugin_sdk::host::{PluginHttpRequest, PluginHttpResponse};

    use super::*;
    use crate::context::{InvalidProviderProfile, LogLevel, TransportError};

    const INTERVAL_MS: u64 = 2_000;

    /// Working state and a clock that moves only by the time slept.
    struct PacedHost {
        now_ms: Cell<u64>,
        deadline_ms: u64,
        state: RefCell<HashMap<String, Vec<u8>>>,
    }

    impl PacedHost {
        fn at(now_ms: u64) -> Self {
            Self {
                now_ms: Cell::new(now_ms),
                deadline_ms: u64::MAX,
                state: RefCell::default(),
            }
        }
    }

    impl NabContext for PacedHost {
        fn http(
            &self,
            _request: PluginHttpRequest,
        ) -> impl Future<Output = Result<PluginHttpResponse, TransportError>> {
            std::future::ready(Err(TransportError::Transport))
        }

        fn sleep(&self, duration_ms: u64) -> impl Future<Output = ()> {
            async move { self.now_ms.set(self.now_ms.get() + duration_ms) }
        }

        fn monotonic_now_ms(&self) -> u64 {
            self.now_ms.get()
        }

        fn operation_deadline_monotonic_ms(&self) -> u64 {
            self.deadline_ms
        }

        fn wall_now_ms(&self) -> u64 {
            0
        }

        fn config_get(&self, _key: &str) -> Option<String> {
            None
        }

        fn provider_profile(
            &self,
        ) -> Result<Option<&PluginNewznabProfile>, InvalidProviderProfile> {
            Ok(None)
        }

        fn state_get(&self, key: &str) -> Option<Vec<u8>> {
            self.state.borrow().get(key).cloned()
        }

        fn state_cas(
            &self,
            key: &str,
            expected: Option<&[u8]>,
            replacement: Option<&[u8]>,
        ) -> bool {
            let mut state = self.state.borrow_mut();
            if state.get(key).map(Vec::as_slice) != expected {
                return false;
            }
            match replacement {
                Some(value) => state.insert(key.to_string(), value.to_vec()),
                None => state.remove(key),
            };
            true
        }

        fn log(&self, _level: LogLevel, _message: &str) {}
    }

    /// Acquire one start and say when it was granted.
    fn acquire(host: &PacedHost) -> Result<u64, DeadlineExceeded> {
        let gate = StartRateGate::new("start", 1, INTERVAL_MS);
        let mut acquired = std::pin::pin!(gate.acquire(host));
        match acquired
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(outcome) => outcome.map(|()| host.now_ms.get()),
            Poll::Pending => panic!("the host never suspends"),
        }
    }

    #[test]
    fn a_first_request_starts_at_once_whatever_the_clock_reads() {
        for now_ms in [0, 1_000, INTERVAL_MS, 5_000] {
            assert_eq!(acquire(&PacedHost::at(now_ms)), Ok(now_ms));
        }
    }

    #[test]
    fn a_later_request_starts_one_interval_after_the_previous_start() {
        for first_ms in [0, 1_000, 5_000] {
            let host = PacedHost::at(first_ms);
            assert_eq!(acquire(&host), Ok(first_ms));
            host.now_ms.set(first_ms + 300);
            assert_eq!(acquire(&host), Ok(first_ms + INTERVAL_MS));
            // Longer than the interval since the last start: no wait.
            let idle_ms = first_ms + 3 * INTERVAL_MS;
            host.now_ms.set(idle_ms);
            assert_eq!(acquire(&host), Ok(idle_ms));
        }
    }

    #[test]
    fn a_wait_past_the_deadline_is_refused_without_sleeping() {
        let host = PacedHost {
            deadline_ms: 1_500,
            ..PacedHost::at(0)
        };
        assert_eq!(acquire(&host), Ok(0));
        host.now_ms.set(500);
        assert_eq!(
            acquire(&host),
            Err(DeadlineExceeded {
                retry_after_ms: 1_500
            })
        );
        assert_eq!(host.now_ms.get(), 500);
    }
}
