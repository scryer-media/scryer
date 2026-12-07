//! Stable names for the conditions the local ffmpeg executor refuses a
//! request on, or ends a run with before ffmpeg did its work.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or as
//! the code of a run's end, so a client can say the same thing in its own
//! language instead of showing or matching the sentence. A name states the
//! condition, never the wording, and is API once released.

/// The local ffmpeg reads each source where Scryer reads it, so it takes no
/// storage mappings.
pub const NO_STORAGE_MAPPINGS: &str = "TRANSCODE_LOCAL_FFMPEG_NO_STORAGE_MAPPINGS";
/// Scryer's machine is a small host: it transcodes on remote workers and
/// SSH hosts only, so the local ffmpeg cannot be turned on and is never
/// offered.
pub const HOST_TOO_SMALL: &str = "TRANSCODE_LOCAL_FFMPEG_HOST_TOO_SMALL";
/// No managed ffmpeg is installed: the local executor is not offered, and a
/// run given to it before the ffmpeg went goes back to the queue.
pub const NOT_INSTALLED: &str = "TRANSCODE_LOCAL_FFMPEG_NOT_INSTALLED";
/// The managed ffmpeg did not run, exited with a status other than 0, or
/// printed no version line when probed.
pub const PROBE_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_PROBE_FAILED";
/// The managed ffmpeg is older than the oldest release passes run with, or
/// its release cannot be read from its version line.
pub const FFMPEG_TOO_OLD: &str = "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD";
/// The managed ffmpeg changed after it was last probed: a run given to the
/// earlier one goes back to the queue, and the new one is probed first.
pub const FFMPEG_CHANGED: &str = "TRANSCODE_LOCAL_FFMPEG_FFMPEG_CHANGED";
/// Scryer has no transcode scratch folder, so nothing can be written.
pub const NO_SCRATCH: &str = "TRANSCODE_LOCAL_FFMPEG_NO_SCRATCH";
/// The run's folder in Scryer's scratch could not be made or cleared.
pub const RUN_DIR_UNUSABLE: &str = "TRANSCODE_LOCAL_FFMPEG_RUN_DIR_UNUSABLE";
/// The source's path cannot be given to ffmpeg as text.
pub const SOURCE_PATH_UNUSABLE: &str = "TRANSCODE_LOCAL_FFMPEG_SOURCE_PATH_UNUSABLE";
/// ffmpeg could not be started, or could not be tied to Scryer so that it
/// ends with it (it was ended at once).
pub const START_FAILED: &str = "TRANSCODE_LOCAL_FFMPEG_START_FAILED";

/// Every reason owned by the local ffmpeg executor.
pub const ALL: &[&str] = &[
    NO_STORAGE_MAPPINGS,
    HOST_TOO_SMALL,
    NOT_INSTALLED,
    PROBE_FAILED,
    FFMPEG_TOO_OLD,
    FFMPEG_CHANGED,
    NO_SCRATCH,
    RUN_DIR_UNUSABLE,
    SOURCE_PATH_UNUSABLE,
    START_FAILED,
];

/// The reasons a run ends with when it could not start: the job goes back
/// to the queue without the run counting against it.
pub const NOT_HELD: &[&str] = &[
    NOT_INSTALLED,
    PROBE_FAILED,
    FFMPEG_TOO_OLD,
    FFMPEG_CHANGED,
    NO_SCRATCH,
    RUN_DIR_UNUSABLE,
    START_FAILED,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ALL {
            assert!(reason.starts_with("TRANSCODE_LOCAL_FFMPEG_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
        for reason in NOT_HELD {
            assert!(ALL.contains(reason), "{reason}");
        }
    }
}
