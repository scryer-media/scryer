//! Stable names for the conditions a test of an Expert profile's arguments
//! is refused on, or ends with, beside what ffmpeg said.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or
//! as the test result's `reason`, so a client can say the same thing in its
//! own language instead of showing or matching the sentence. A name states
//! the condition, never the wording, and is API once released.

/// Neither side has arguments, so there is nothing to encode.
pub const NOTHING_TO_TEST: &str = "TRANSCODE_TEST_NOTHING_TO_TEST";
/// Tests do not run on this kind of machine yet. The kind is the `kind`
/// fact.
pub const MACHINE_KIND_NOT_SUPPORTED: &str = "TRANSCODE_TEST_MACHINE_KIND_NOT_SUPPORTED";
/// No worker has the id given, or it was revoked.
pub const MACHINE_NOT_FOUND: &str = "TRANSCODE_TEST_MACHINE_NOT_FOUND";
/// The worker holds no connection to Scryer now.
pub const MACHINE_NOT_CONNECTED: &str = "TRANSCODE_TEST_MACHINE_NOT_CONNECTED";
/// The worker's version does not run tests.
pub const MACHINE_TOO_OLD: &str = "TRANSCODE_TEST_MACHINE_TOO_OLD";
/// The machine runs a transcode job; a test neither waits for nor
/// interrupts one.
pub const MACHINE_BUSY: &str = "TRANSCODE_TEST_MACHINE_BUSY";
/// The machine runs another test.
pub const MACHINE_TESTING: &str = "TRANSCODE_TEST_MACHINE_TESTING";
/// The worker's connection ended before it said how the test ended.
pub const CONNECTION_LOST: &str = "TRANSCODE_TEST_CONNECTION_LOST";
/// The worker did not say how the test ended in time, or said it in a way
/// this Scryer does not know.
pub const NO_ANSWER: &str = "TRANSCODE_TEST_NO_ANSWER";
/// A result: the worker could not run the test, as its ffmpeg or its
/// scratch folder is not usable.
pub const MACHINE_UNABLE: &str = "TRANSCODE_TEST_MACHINE_UNABLE";
/// A result: ffmpeg was stopped at the test's wall-clock limit.
pub const TIMED_OUT: &str = "TRANSCODE_TEST_TIMED_OUT";

/// The fact naming the machine kind a test was refused on.
pub const KIND_FACT: &str = "kind";

/// Every reason this area publishes.
pub const ALL: &[&str] = &[
    NOTHING_TO_TEST,
    MACHINE_KIND_NOT_SUPPORTED,
    MACHINE_NOT_FOUND,
    MACHINE_NOT_CONNECTED,
    MACHINE_TOO_OLD,
    MACHINE_BUSY,
    MACHINE_TESTING,
    CONNECTION_LOST,
    NO_ANSWER,
    MACHINE_UNABLE,
    TIMED_OUT,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ALL {
            assert!(reason.starts_with("TRANSCODE_TEST_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'),
                "{reason}"
            );
            assert!(unique.insert(*reason), "{reason} is listed twice");
        }
    }
}
