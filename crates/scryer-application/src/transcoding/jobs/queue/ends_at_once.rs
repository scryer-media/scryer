//! Failed passes that fail their job at once: another run of the same
//! source would end the same way.

use super::super::refusal::{JobReason, PassEndCode};

/// The job's reason and the sentence for people, for a failed pass's end
/// that fails its job at once.
pub(super) fn ending(end: PassEndCode) -> Option<(JobReason, &'static str)> {
    let PassEndCode::Fault(reason) = end else {
        return None;
    };
    let message = if reason == JobReason::FfmpegCrashed {
        "ffmpeg crashed during the transcode pass"
    } else if reason == JobReason::DolbyVisionNeedsMasteringDisplay {
        "x265 writes this Dolby Vision only with a mastering display, and the source has none"
    } else {
        return None;
    };
    Some((reason, message))
}
