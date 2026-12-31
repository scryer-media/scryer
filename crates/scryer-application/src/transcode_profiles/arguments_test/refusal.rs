//! Stable names for the conditions a test of an Expert profile's arguments,
//! or a comparison of a profile's encode with its source, is refused on or
//! ends with, beside what ffmpeg said.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or
//! as the test result's `reason`, so a client can say the same thing in its
//! own language instead of showing or matching the sentence. A name states
//! the condition, never the wording, and is API once released.

crate::reason_codes! {
    /// Why a test of a profile's arguments did not start or gave no answer.
    pub enum ArgumentsTestReason {
        /// Neither side has arguments, so there is nothing to encode.
        NothingToTest => "TRANSCODE_TEST_NOTHING_TO_TEST",
        /// No worker has the id given, or it was revoked.
        MachineNotFound => "TRANSCODE_TEST_MACHINE_NOT_FOUND",
        /// The worker holds no connection to Scryer now.
        MachineNotConnected => "TRANSCODE_TEST_MACHINE_NOT_CONNECTED",
        /// The worker's version does not run tests.
        MachineTooOld => "TRANSCODE_TEST_MACHINE_TOO_OLD",
        /// The machine runs a transcode job; a test neither waits for nor
        /// interrupts one.
        MachineBusy => "TRANSCODE_TEST_MACHINE_BUSY",
        /// The machine runs another test.
        MachineTesting => "TRANSCODE_TEST_MACHINE_TESTING",
        /// The worker's connection ended before it said how the test ended.
        ConnectionLost => "TRANSCODE_TEST_CONNECTION_LOST",
        /// The worker did not say how the test ended in time, or said it in a way
        /// this Scryer does not know.
        NoAnswer => "TRANSCODE_TEST_NO_ANSWER",
        /// A result: the worker could not run the test, as its ffmpeg or its
        /// scratch folder is not usable.
        MachineUnable => "TRANSCODE_TEST_MACHINE_UNABLE",
        /// A result: ffmpeg was stopped at the test's wall-clock limit.
        TimedOut => "TRANSCODE_TEST_TIMED_OUT",
        /// A result: the test was stopped because its user cancelled it.
        Cancelled => "TRANSCODE_TEST_CANCELLED",
        /// The profile does not encode the video, so a comparison has nothing to
        /// show: a Remux profile, or one that copies the video.
        NoVideoEncode => "TRANSCODE_TEST_NO_VIDEO_ENCODE",
        /// The source video's codec is not one a comparison shows as it is. The
        /// codec is the `codec` fact.
        SourceNotPlayable => "TRANSCODE_TEST_SOURCE_NOT_PLAYABLE",
        /// The source video is Dolby Vision of a profile a comparison does not show
        /// as it is (5 or 7). The profile is the `profile` fact.
        SourceDolbyVision => "TRANSCODE_TEST_SOURCE_DOLBY_VISION",
        /// The start given is not inside the source. Its length is the
        /// `durationSeconds` fact.
        StartOutOfRange => "TRANSCODE_TEST_START_OUT_OF_RANGE",
        /// The machine has no encoder that runs the profile's video.
        MachineCannotEncode => "TRANSCODE_TEST_MACHINE_CANNOT_ENCODE",
        /// A result: the source changed while the comparison read it.
        SourceChanged => "TRANSCODE_TEST_SOURCE_CHANGED",
    }
}

/// The fact naming the source video's codec.
pub const CODEC_FACT: &str = "codec";
/// The fact naming the source's Dolby Vision profile.
pub const PROFILE_FACT: &str = "profile";
/// The fact giving the source's length in whole seconds.
pub const DURATION_FACT: &str = "durationSeconds";

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ArgumentsTestReason::CODES {
            assert!(reason.starts_with("TRANSCODE_TEST_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
    }
}
