//! Stable names for the conditions a transcode worker request is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released.

/// The worker has no name.
pub const NAME_REQUIRED: &str = "TRANSCODE_WORKER_NAME_REQUIRED";
/// The worker's name is longer than a name may be.
pub const NAME_TOO_LONG: &str = "TRANSCODE_WORKER_NAME_TOO_LONG";
/// Another worker already has this name.
pub const NAME_TAKEN: &str = "TRANSCODE_WORKER_NAME_TAKEN";
/// No worker has the given id.
pub const NOT_FOUND: &str = "TRANSCODE_WORKER_NOT_FOUND";
/// As many workers are registered as an instance may hold.
pub const LIMIT_REACHED: &str = "TRANSCODE_WORKER_LIMIT_REACHED";
/// The worker is already revoked.
pub const ALREADY_REVOKED: &str = "TRANSCODE_WORKER_ALREADY_REVOKED";

/// Every reason owned by transcode workers.
pub const ALL: &[&str] = &[
    NAME_REQUIRED,
    NAME_TOO_LONG,
    NAME_TAKEN,
    NOT_FOUND,
    LIMIT_REACHED,
    ALREADY_REVOKED,
];

/// The most workers an instance may hold.
pub const MAX_WORKERS_FACT: &str = "maxWorkers";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[MAX_WORKERS_FACT];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ALL {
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
