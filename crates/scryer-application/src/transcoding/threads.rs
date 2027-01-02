//! The CPU threads an executor gives a pass's software work.
//!
//! Each worker and SSH host, and the local ffmpeg, holds one setting: automatic, which leaves the
//! choice to each library on the machine the pass runs on, or a count from 1
//! to [`MAX_CPU_THREADS`]. A count is sent with every pass the executor runs.
//! The pass's encoder applies it as well as it can: SVT-AV1 takes a level of
//! parallelism rather than a thread count, so there it is approximate.
//!
//! A worker that does not read the field runs the pass without it, and the
//! job keeps a note of the run the count was not sent with.

use crate::transcoding::executors::ExecutorRef;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// The most CPU threads an executor may be given.
pub const MAX_CPU_THREADS: u16 = scryer_transcode_command::MAX_THREADS;

/// Stable names for the conditions a thread setting is refused on.
pub mod refusal {
    crate::reason_codes! {
        /// Why an executor's thread count was refused.
        pub enum ThreadsReason {
            /// The count is below 1 or above the most an executor may be given.
            OutOfBounds => "TRANSCODE_THREADS_OUT_OF_BOUNDS",
            /// A count was sent with the automatic setting, or none with a count.
            CountMismatch => "TRANSCODE_THREADS_COUNT_MISMATCH",
        }
    }

    /// The most CPU threads an executor may be given.
    pub const MAX_THREADS_FACT: &str = "maxThreads";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[MAX_THREADS_FACT];
}

/// An executor's thread setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExecutorThreads {
    /// Each library on the executor chooses for itself.
    #[default]
    Automatic,
    /// At most this many threads, 1 to [`MAX_CPU_THREADS`].
    Count(u16),
}

impl ExecutorThreads {
    /// The setting as stored: `None` for automatic.
    pub fn stored(self) -> Option<u16> {
        match self {
            Self::Automatic => None,
            Self::Count(count) => Some(count),
        }
    }

    /// The setting from its stored form. A stored count out of bounds,
    /// which the database's check keeps out, reads as automatic.
    pub fn from_stored(stored: Option<i64>) -> Self {
        stored
            .and_then(|count| u16::try_from(count).ok())
            .filter(|count| (1..=MAX_CPU_THREADS).contains(count))
            .map_or(Self::Automatic, Self::Count)
    }

    /// The count a pass is sent, if any.
    pub fn count(self) -> Option<u16> {
        self.stored()
    }
}

/// A thread setting as an operator sent it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutorThreadsInput {
    pub automatic: bool,
    pub count: Option<i64>,
}

/// Check an operator's setting.
pub fn checked_threads(input: ExecutorThreadsInput) -> AppResult<ExecutorThreads> {
    match (input.automatic, input.count) {
        (true, None) => Ok(ExecutorThreads::Automatic),
        (false, Some(count)) => u16::try_from(count)
            .ok()
            .filter(|count| (1..=MAX_CPU_THREADS).contains(count))
            .map(ExecutorThreads::Count)
            .ok_or_else(|| {
                AppError::validation_refused_with_facts(
                    refusal::ThreadsReason::OutOfBounds,
                    format!("A thread count is from 1 to {MAX_CPU_THREADS}."),
                    vec![RefusalFact::new(
                        refusal::MAX_THREADS_FACT,
                        MAX_CPU_THREADS.to_string(),
                    )],
                )
            }),
        (true, Some(_)) => Err(AppError::validation_refused(
            refusal::ThreadsReason::CountMismatch,
            "The automatic thread setting takes no count.",
        )),
        (false, None) => Err(AppError::validation_refused(
            refusal::ThreadsReason::CountMismatch,
            "A thread count needs a number of threads.",
        )),
    }
}

impl AppUseCase {
    /// Set an executor's thread setting. Passes started after this carry it.
    pub async fn set_transcode_executor_threads(
        &self,
        actor: &User,
        executor: &ExecutorRef,
        input: ExecutorThreadsInput,
    ) -> AppResult<ExecutorThreads> {
        self.require_transcode_executor_admin(actor, executor)
            .await?;
        self.ensure_transcoding_allowed()?;
        let threads = checked_threads(input)?;
        match executor {
            ExecutorRef::Worker(id) => {
                self.services
                    .config
                    .transcode_workers
                    .set_cpu_threads(id, threads)
                    .await?
            }
            ExecutorRef::SshHost(id) => {
                self.services
                    .config
                    .transcode_executors
                    .set_ssh_host_cpu_threads(id, threads)
                    .await?;
                self.reconcile_ssh_workers_after_change().await;
            }
            ExecutorRef::LocalFfmpeg => self.store_local_ffmpeg_threads(actor, threads).await?,
        }
        self.transcode_queue().note_workers_changed();
        tracing::info!(
            executor_kind = executor.kind_str(),
            executor_id = executor.id(),
            threads = threads.count(),
            "saved a transcode executor's thread setting"
        );
        Ok(threads)
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in refusal::ThreadsReason::CODES {
            assert!(reason.starts_with("TRANSCODE_THREADS_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
        for key in refusal::ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
        }
    }

    fn reason(result: AppResult<ExecutorThreads>) -> Option<&'static str> {
        result.err().and_then(|error| error.validation_reason())
    }

    #[test]
    fn a_setting_is_automatic_or_a_count_within_bounds() {
        let input = |automatic, count| ExecutorThreadsInput { automatic, count };
        assert_eq!(
            checked_threads(input(true, None)).unwrap(),
            ExecutorThreads::Automatic
        );
        assert_eq!(
            checked_threads(input(false, Some(1))).unwrap(),
            ExecutorThreads::Count(1)
        );
        assert_eq!(
            checked_threads(input(false, Some(1024))).unwrap(),
            ExecutorThreads::Count(1024)
        );
        for count in [0, -1, 1025, i64::MAX] {
            assert_eq!(
                reason(checked_threads(input(false, Some(count)))),
                Some(refusal::ThreadsReason::OutOfBounds.code()),
                "{count}"
            );
        }
        assert_eq!(
            reason(checked_threads(input(true, Some(8)))),
            Some(refusal::ThreadsReason::CountMismatch.code())
        );
        assert_eq!(
            reason(checked_threads(input(false, None))),
            Some(refusal::ThreadsReason::CountMismatch.code())
        );
    }

    #[test]
    fn a_stored_count_out_of_bounds_reads_as_automatic() {
        assert_eq!(
            ExecutorThreads::from_stored(None),
            ExecutorThreads::Automatic
        );
        assert_eq!(
            ExecutorThreads::from_stored(Some(12)),
            ExecutorThreads::Count(12)
        );
        assert_eq!(
            ExecutorThreads::from_stored(Some(0)),
            ExecutorThreads::Automatic
        );
        assert_eq!(
            ExecutorThreads::from_stored(Some(4096)),
            ExecutorThreads::Automatic
        );
    }
}
