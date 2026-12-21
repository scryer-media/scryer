//! Stable names for the conditions a test of an Expert profile's arguments,
//! or a comparison of a profile's encode with its source, is refused on or
//! ends with, beside what ffmpeg said.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or
//! as the test result's `reason`, so a client can say the same thing in its
//! own language instead of showing or matching the sentence. A name states
//! the condition, never the wording, and is API once released.

/// A condition of this area: one variant per condition, each with its
/// stable wire code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeTestReason {
    /// Neither side has arguments, so there is nothing to encode.
    NothingToTest,
    /// No worker has the id given, or it was revoked.
    MachineNotFound,
    /// The worker holds no connection to Scryer now.
    MachineNotConnected,
    /// The worker's version does not run tests.
    MachineTooOld,
    /// The machine runs a transcode job; a test neither waits for nor
    /// interrupts one.
    MachineBusy,
    /// The machine runs another test.
    MachineTesting,
    /// The worker's connection ended before it said how the test ended.
    ConnectionLost,
    /// The worker did not say how the test ended in time, or said it in a way
    /// this Scryer does not know.
    NoAnswer,
    /// A result: the worker could not run the test, as its ffmpeg or its
    /// scratch folder is not usable.
    MachineUnable,
    /// A result: ffmpeg was stopped at the test's wall-clock limit.
    TimedOut,
    /// A result: the test was stopped because its user cancelled it.
    Cancelled,
    /// The profile does not encode the video, so a comparison has nothing to
    /// show: a Remux profile, or one that copies the video.
    NoVideoEncode,
    /// The source video's codec is not one a comparison shows as it is. The
    /// codec is the `codec` fact.
    SourceNotPlayable,
    /// The source video is Dolby Vision of a profile a comparison does not show
    /// as it is (5 or 7). The profile is the `profile` fact.
    SourceDolbyVision,
    /// The start given is not inside the source. Its length is the
    /// `durationSeconds` fact.
    StartOutOfRange,
    /// The machine has no encoder that runs the profile's video.
    MachineCannotEncode,
    /// A result: the source changed while the comparison read it.
    SourceChanged,
}

impl TranscodeTestReason {
    /// Every reason, in the order the codes are listed.
    pub const ALL: [Self; 17] = [
        Self::NothingToTest,
        Self::MachineNotFound,
        Self::MachineNotConnected,
        Self::MachineTooOld,
        Self::MachineBusy,
        Self::MachineTesting,
        Self::ConnectionLost,
        Self::NoAnswer,
        Self::MachineUnable,
        Self::TimedOut,
        Self::Cancelled,
        Self::NoVideoEncode,
        Self::SourceNotPlayable,
        Self::SourceDolbyVision,
        Self::StartOutOfRange,
        Self::MachineCannotEncode,
        Self::SourceChanged,
    ];

    /// The reason as clients read it.
    pub const fn code(self) -> &'static str {
        match self {
            Self::NothingToTest => "TRANSCODE_TEST_NOTHING_TO_TEST",
            Self::MachineNotFound => "TRANSCODE_TEST_MACHINE_NOT_FOUND",
            Self::MachineNotConnected => "TRANSCODE_TEST_MACHINE_NOT_CONNECTED",
            Self::MachineTooOld => "TRANSCODE_TEST_MACHINE_TOO_OLD",
            Self::MachineBusy => "TRANSCODE_TEST_MACHINE_BUSY",
            Self::MachineTesting => "TRANSCODE_TEST_MACHINE_TESTING",
            Self::ConnectionLost => "TRANSCODE_TEST_CONNECTION_LOST",
            Self::NoAnswer => "TRANSCODE_TEST_NO_ANSWER",
            Self::MachineUnable => "TRANSCODE_TEST_MACHINE_UNABLE",
            Self::TimedOut => "TRANSCODE_TEST_TIMED_OUT",
            Self::Cancelled => "TRANSCODE_TEST_CANCELLED",
            Self::NoVideoEncode => "TRANSCODE_TEST_NO_VIDEO_ENCODE",
            Self::SourceNotPlayable => "TRANSCODE_TEST_SOURCE_NOT_PLAYABLE",
            Self::SourceDolbyVision => "TRANSCODE_TEST_SOURCE_DOLBY_VISION",
            Self::StartOutOfRange => "TRANSCODE_TEST_START_OUT_OF_RANGE",
            Self::MachineCannotEncode => "TRANSCODE_TEST_MACHINE_CANNOT_ENCODE",
            Self::SourceChanged => "TRANSCODE_TEST_SOURCE_CHANGED",
        }
    }

    /// The reason a code names; `None` for a code no reason of this area
    /// has.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }
}

/// A code a worker ended a test or a comparison with, classified once where
/// it arrives from the worker. Codes Scryer acts on are variants; any other
/// code (a guard code, a pass end code) is kept as the worker sent it, to
/// be shown and never matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkerCode {
    /// The worker refused a trial because it runs a transcode job.
    TrialWorkerBusy,
    /// The worker could not run a trial: its ffmpeg or its scratch folder
    /// is not usable.
    TrialWorkerUnable,
    /// The worker stopped a trial its user cancelled.
    TrialCancelled,
    /// Any other code, as the worker sent it.
    Other(String),
}

impl WorkerCode {
    /// The worker's code as Scryer knows it.
    pub fn of(code: String) -> Self {
        use scryer_transcode_link::messages::{
            TRIAL_CANCELLED, TRIAL_WORKER_BUSY, TRIAL_WORKER_UNABLE,
        };
        match code.as_str() {
            TRIAL_WORKER_BUSY => Self::TrialWorkerBusy,
            TRIAL_WORKER_UNABLE => Self::TrialWorkerUnable,
            TRIAL_CANCELLED => Self::TrialCancelled,
            _ => Self::Other(code),
        }
    }

    /// The code exactly as the worker sent it.
    pub fn code(&self) -> &str {
        use scryer_transcode_link::messages::{
            TRIAL_CANCELLED, TRIAL_WORKER_BUSY, TRIAL_WORKER_UNABLE,
        };
        match self {
            Self::TrialWorkerBusy => TRIAL_WORKER_BUSY,
            Self::TrialWorkerUnable => TRIAL_WORKER_UNABLE,
            Self::TrialCancelled => TRIAL_CANCELLED,
            Self::Other(code) => code,
        }
    }
}

/// Why a test or a comparison ended without passing: one of this area's
/// reasons, or the code the worker ended it with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestEndReason {
    /// One of this area's reasons.
    Scryer(TranscodeTestReason),
    /// The code the worker ended it with.
    Worker(WorkerCode),
}

impl TestEndReason {
    /// The code a client reads.
    pub fn code(&self) -> &str {
        match self {
            Self::Scryer(reason) => reason.code(),
            Self::Worker(code) => code.code(),
        }
    }
}

impl From<TranscodeTestReason> for TestEndReason {
    fn from(reason: TranscodeTestReason) -> Self {
        Self::Scryer(reason)
    }
}

/// The code of [`TranscodeTestReason::NothingToTest`].
pub const NOTHING_TO_TEST: &str = TranscodeTestReason::NothingToTest.code();
/// The code of [`TranscodeTestReason::MachineNotFound`].
pub const MACHINE_NOT_FOUND: &str = TranscodeTestReason::MachineNotFound.code();
/// The code of [`TranscodeTestReason::MachineNotConnected`].
pub const MACHINE_NOT_CONNECTED: &str = TranscodeTestReason::MachineNotConnected.code();
/// The code of [`TranscodeTestReason::MachineTooOld`].
pub const MACHINE_TOO_OLD: &str = TranscodeTestReason::MachineTooOld.code();
/// The code of [`TranscodeTestReason::MachineBusy`].
pub const MACHINE_BUSY: &str = TranscodeTestReason::MachineBusy.code();
/// The code of [`TranscodeTestReason::MachineTesting`].
pub const MACHINE_TESTING: &str = TranscodeTestReason::MachineTesting.code();
/// The code of [`TranscodeTestReason::ConnectionLost`].
pub const CONNECTION_LOST: &str = TranscodeTestReason::ConnectionLost.code();
/// The code of [`TranscodeTestReason::NoAnswer`].
pub const NO_ANSWER: &str = TranscodeTestReason::NoAnswer.code();
/// The code of [`TranscodeTestReason::MachineUnable`].
pub const MACHINE_UNABLE: &str = TranscodeTestReason::MachineUnable.code();
/// The code of [`TranscodeTestReason::TimedOut`].
pub const TIMED_OUT: &str = TranscodeTestReason::TimedOut.code();
/// The code of [`TranscodeTestReason::Cancelled`].
pub const CANCELLED: &str = TranscodeTestReason::Cancelled.code();

/// The code of [`TranscodeTestReason::NoVideoEncode`].
pub const NO_VIDEO_ENCODE: &str = TranscodeTestReason::NoVideoEncode.code();
/// The code of [`TranscodeTestReason::SourceNotPlayable`].
pub const SOURCE_NOT_PLAYABLE: &str = TranscodeTestReason::SourceNotPlayable.code();
/// The code of [`TranscodeTestReason::SourceDolbyVision`].
pub const SOURCE_DOLBY_VISION: &str = TranscodeTestReason::SourceDolbyVision.code();
/// The code of [`TranscodeTestReason::StartOutOfRange`].
pub const START_OUT_OF_RANGE: &str = TranscodeTestReason::StartOutOfRange.code();
/// The code of [`TranscodeTestReason::MachineCannotEncode`].
pub const MACHINE_CANNOT_ENCODE: &str = TranscodeTestReason::MachineCannotEncode.code();
/// The code of [`TranscodeTestReason::SourceChanged`].
pub const SOURCE_CHANGED: &str = TranscodeTestReason::SourceChanged.code();

/// The fact naming the source video's codec.
pub const CODEC_FACT: &str = "codec";
/// The fact naming the source's Dolby Vision profile.
pub const PROFILE_FACT: &str = "profile";
/// The fact giving the source's length in whole seconds.
pub const DURATION_FACT: &str = "durationSeconds";

/// Every reason this area publishes.
pub const ALL: &[&str] = &[
    NOTHING_TO_TEST,
    MACHINE_NOT_FOUND,
    MACHINE_NOT_CONNECTED,
    MACHINE_TOO_OLD,
    MACHINE_BUSY,
    MACHINE_TESTING,
    CONNECTION_LOST,
    NO_ANSWER,
    MACHINE_UNABLE,
    TIMED_OUT,
    CANCELLED,
    NO_VIDEO_ENCODE,
    SOURCE_NOT_PLAYABLE,
    SOURCE_DOLBY_VISION,
    START_OUT_OF_RANGE,
    MACHINE_CANNOT_ENCODE,
    SOURCE_CHANGED,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reason_has_one_listed_code_that_reads_back() {
        let codes = TranscodeTestReason::ALL.map(TranscodeTestReason::code);
        assert_eq!(
            codes.iter().collect::<BTreeSet<_>>(),
            ALL.iter().collect::<BTreeSet<_>>()
        );
        assert_eq!(codes.len(), ALL.len());
        for reason in TranscodeTestReason::ALL {
            assert_eq!(TranscodeTestReason::from_code(reason.code()), Some(reason));
        }
        assert_eq!(
            TranscodeTestReason::from_code("TRANSCODE_TEST_SYNTHETIC"),
            None
        );
    }

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        let released = [
            "TRANSCODE_TEST_NOTHING_TO_TEST",
            "TRANSCODE_TEST_MACHINE_NOT_FOUND",
            "TRANSCODE_TEST_MACHINE_NOT_CONNECTED",
            "TRANSCODE_TEST_MACHINE_TOO_OLD",
            "TRANSCODE_TEST_MACHINE_BUSY",
            "TRANSCODE_TEST_MACHINE_TESTING",
            "TRANSCODE_TEST_CONNECTION_LOST",
            "TRANSCODE_TEST_NO_ANSWER",
            "TRANSCODE_TEST_MACHINE_UNABLE",
            "TRANSCODE_TEST_TIMED_OUT",
            "TRANSCODE_TEST_CANCELLED",
            "TRANSCODE_TEST_NO_VIDEO_ENCODE",
            "TRANSCODE_TEST_SOURCE_NOT_PLAYABLE",
            "TRANSCODE_TEST_SOURCE_DOLBY_VISION",
            "TRANSCODE_TEST_START_OUT_OF_RANGE",
            "TRANSCODE_TEST_MACHINE_CANNOT_ENCODE",
            "TRANSCODE_TEST_SOURCE_CHANGED",
        ];
        assert_eq!(
            TranscodeTestReason::ALL.map(TranscodeTestReason::code),
            released
        );
    }

    #[test]
    fn a_worker_code_is_classified_once_and_keeps_its_spelling() {
        use scryer_transcode_link::messages::{
            TRIAL_CANCELLED, TRIAL_WORKER_BUSY, TRIAL_WORKER_UNABLE,
        };
        for (sent, classified) in [
            (TRIAL_WORKER_BUSY, WorkerCode::TrialWorkerBusy),
            (TRIAL_WORKER_UNABLE, WorkerCode::TrialWorkerUnable),
            (TRIAL_CANCELLED, WorkerCode::TrialCancelled),
        ] {
            let code = WorkerCode::of(sent.to_string());
            assert_eq!(code, classified);
            assert_eq!(code.code(), sent);
        }
        let guard = WorkerCode::of("SYNTHETIC_GUARD_CODE".to_string());
        assert_eq!(guard, WorkerCode::Other("SYNTHETIC_GUARD_CODE".to_string()));
        assert_eq!(TestEndReason::Worker(guard).code(), "SYNTHETIC_GUARD_CODE");
        assert_eq!(
            TestEndReason::from(TranscodeTestReason::Cancelled).code(),
            "TRANSCODE_TEST_CANCELLED"
        );
    }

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
