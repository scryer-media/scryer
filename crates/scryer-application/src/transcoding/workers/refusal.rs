//! Stable names for the conditions a transcode worker request is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released.

crate::reason_codes! {
    /// Why a request about a transcode worker was refused, or its job is parked.
    pub enum WorkerReason {
        /// The worker has no name.
        NameRequired => "TRANSCODE_WORKER_NAME_REQUIRED",
        /// The worker's name is longer than a name may be.
        NameTooLong => "TRANSCODE_WORKER_NAME_TOO_LONG",
        /// Another worker already has this name.
        NameTaken => "TRANSCODE_WORKER_NAME_TAKEN",
        /// The name is one Scryer keeps for a worker it starts itself: it holds a
        /// colon, or is `local`.
        NameReserved => "TRANSCODE_WORKER_NAME_RESERVED",
        /// The worker is one Scryer starts itself: it is renamed, revoked and
        /// removed through what starts it (its SSH host, or the local worker's
        /// switch), not as an enrolled worker.
        StartedByScryer => "TRANSCODE_WORKER_STARTED_BY_SCRYER",
        /// No worker has the given id.
        NotFound => "TRANSCODE_WORKER_NOT_FOUND",
        /// As many workers are registered as an instance may hold.
        LimitReached => "TRANSCODE_WORKER_LIMIT_REACHED",
        /// The worker is already revoked.
        AlreadyRevoked => "TRANSCODE_WORKER_ALREADY_REVOKED",
        /// The worker holds more parked jobs than a worker may and still be given
        /// jobs.
        TooManyParkedJobs => "TRANSCODE_WORKER_TOO_MANY_PARKED_JOBS",
        /// The worker holds no parked job with the given id.
        ParkedJobNotFound => "TRANSCODE_WORKER_PARKED_JOB_NOT_FOUND",
        /// The worker failed several passes in a row across different jobs; it is
        /// given no jobs until it checks in again.
        ParkedAfterFailedPasses => "TRANSCODE_WORKER_PARKED_AFTER_FAILED_PASSES",
    }
}

/// The most workers an instance may hold.
pub const MAX_WORKERS_FACT: &str = "maxWorkers";
/// How many parked jobs the worker holds.
pub const PARKED_JOBS_FACT: &str = "parkedJobs";
/// The most parked jobs a worker may hold and still be given jobs.
pub const MAX_PARKED_JOBS_FACT: &str = "maxParkedJobs";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[MAX_WORKERS_FACT, PARKED_JOBS_FACT, MAX_PARKED_JOBS_FACT];

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in WorkerReason::CODES {
            assert!(reason.starts_with("TRANSCODE_WORKER_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
    }

    #[test]
    fn every_fact_key_is_a_distinct_camel_case_extension_name() {
        let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(distinct.len(), ALL_FACTS.len());
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(!matches!(*key, "code" | "reason"), "{key}");
        }
    }
}
