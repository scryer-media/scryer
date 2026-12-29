//! How long a guest may run, and what happens when its time is up.

use std::future::Future;
use std::time::{Duration, Instant};

use wasmtime::{Store, Trap, UpdateDeadline};

use super::engine;

/// How a family spends an instance's time budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DeadlinePolicy {
    /// One budget for the instantiation and the one call that follows it. A
    /// guest still running when it is spent traps. The guest gives its worker
    /// back only where it waits for the host. The family host ends a guest that
    /// waits past the deadline, with [`end_waiting_guest`].
    TrapWhenSpent,
    /// One budget as above, for guests that compute for a long time. A running
    /// guest gives its worker back at every tick, so that the job around it
    /// can be cancelled or time out. A guest that waits past the deadline
    /// is ended in the same way.
    YieldUntilSpent,
    /// A budget for each operation of an instance that serves many: the family
    /// calls [`DeadlinePolicy::begin`] when an operation starts, and bounds the
    /// waits of that operation itself.
    RenewedPerOperation,
}

impl DeadlinePolicy {
    /// Give `store` a `budget` that starts at `now`.
    pub(super) fn begin<T: Send + 'static>(
        self,
        store: &mut Store<T>,
        now: Instant,
        budget: Duration,
    ) {
        match self {
            Self::TrapWhenSpent | Self::RenewedPerOperation => {
                store.set_epoch_deadline(engine::deadline_ticks(budget));
            }
            Self::YieldUntilSpent => {
                configure_epoch_deadline(store, (now + budget).into());
            }
        }
    }
}

/// CPU-bound guests must return control often enough for the enclosing job's
/// timeout or cancellation to drop the invocation future. Keep the trap
/// deadline fixed across these yields rather than renewing the runtime budget.
pub(super) fn configure_epoch_deadline<T: Send + 'static>(
    store: &mut Store<T>,
    deadline: tokio::time::Instant,
) {
    store.set_epoch_deadline(1);
    store.epoch_deadline_callback(move |_| {
        if tokio::time::Instant::now() >= deadline {
            Ok(UpdateDeadline::Interrupt)
        } else {
            Ok(UpdateDeadline::YieldCustom(
                1,
                Box::pin(tokio::task::yield_now()),
            ))
        }
    });
}

/// Drive `call`, and end it at `deadline` as the epoch would.
///
/// The epoch ends a guest that is running. A guest also waits,
/// for a read, a write or a timer, in any export and while it starts, and no
/// guest code runs then to reach an epoch check. Both ends are the same trap to the caller.
pub(super) async fn end_waiting_guest<R>(
    deadline: Instant,
    call: impl Future<Output = wasmtime::Result<R>>,
) -> wasmtime::Result<R> {
    tokio::time::timeout_at(deadline.into(), call)
        .await
        .map_err(|_| wasmtime::Error::from(Trap::Interrupt))?
}
