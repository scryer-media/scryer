//! Failed passes that fail their job at once: another run of the same
//! source would end the same way.

use super::super::refusal::{self, TranscodeJobReason};

/// The job's reason and the sentence for people, for a failed pass's code
/// that fails its job at once.
pub(super) fn ending(code: &str) -> Option<(TranscodeJobReason, &'static str)> {
    match code {
        refusal::FFMPEG_CRASHED => Some((
            TranscodeJobReason::FfmpegCrashed,
            "ffmpeg crashed during the transcode pass",
        )),
        refusal::DOLBY_VISION_NEEDS_MASTERING_DISPLAY => Some((
            TranscodeJobReason::DolbyVisionNeedsMasteringDisplay,
            "x265 writes this Dolby Vision only with a mastering display, and the source has none",
        )),
        _ => None,
    }
}
