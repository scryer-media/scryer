//! Failed passes that fail their job at once: another run of the same
//! source would end the same way.

use super::super::refusal::TranscodeJobReason;
use super::TranscodePassEndCode;

/// The job reasons a failed pass stands in for that fail the job at once,
/// with the sentence for people.
const ENDS_AT_ONCE: [(TranscodeJobReason, &str); 2] = [
    (
        TranscodeJobReason::FfmpegCrashed,
        "ffmpeg crashed during the transcode pass",
    ),
    (
        TranscodeJobReason::DolbyVisionNeedsMasteringDisplay,
        "x265 writes this Dolby Vision only with a mastering display, and the source has none",
    ),
];

/// The job's reason and the sentence for people, for a failed pass's code
/// that fails its job at once.
pub(super) fn ending(code: TranscodePassEndCode) -> Option<(TranscodeJobReason, &'static str)> {
    match code {
        TranscodePassEndCode::Job(reason) => {
            ENDS_AT_ONCE.into_iter().find(|(ends, _)| *ends == reason)
        }
        TranscodePassEndCode::Worker(_) => None,
    }
}
