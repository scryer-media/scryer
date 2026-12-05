//! The ffmpeg release a worker must run before it is given jobs.
//!
//! A worker reports the release of the ffmpeg it chose as a major and minor
//! number, or none for a build that carries no release number. Only the
//! release is judged, never who built it: a vendor build such as Jellyfin's
//! is used when its release meets the floor.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::check_in::health;

/// The oldest ffmpeg release a worker may run and still be given jobs. The
/// worker link exports the same floor; this is the one place to swap for it.
pub const MIN_FFMPEG_RELEASE: FfmpegRelease = FfmpegRelease { major: 8, minor: 1 };

/// An ffmpeg release, as major and minor numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FfmpegRelease {
    pub major: u32,
    pub minor: u32,
}

impl FfmpegRelease {
    pub const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }

    /// The release from stored numbers; `None` unless both are present and
    /// in range.
    pub fn from_stored(major: Option<i64>, minor: Option<i64>) -> Option<Self> {
        Some(Self {
            major: u32::try_from(major?).ok()?,
            minor: u32::try_from(minor?).ok()?,
        })
    }
}

impl fmt::Display for FfmpegRelease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// A problem Scryer finds in a worker's check-in, with the facts behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerProblem {
    /// A stable `WORKER_*` code; see [`health`].
    pub code: &'static str,
    /// The ffmpeg release the worker reported; `None` when it reported none.
    pub ffmpeg_release: Option<FfmpegRelease>,
    /// The oldest ffmpeg release Scryer uses.
    pub minimum_ffmpeg_release: FfmpegRelease,
}

/// Whether a worker's ffmpeg is new enough to be given jobs.
pub fn ffmpeg_meets_floor(release: Option<FfmpegRelease>) -> bool {
    release.is_some_and(|release| release >= MIN_FFMPEG_RELEASE)
}

/// The problem to show when a worker that found ffmpeg runs one older than
/// the floor, or one with no release number. A worker that found no ffmpeg
/// already reports that itself, so it gets no second entry here.
pub fn ffmpeg_floor_problem(found: bool, release: Option<FfmpegRelease>) -> Option<WorkerProblem> {
    (found && !ffmpeg_meets_floor(release)).then_some(WorkerProblem {
        code: health::FFMPEG_BELOW_FLOOR,
        ffmpeg_release: release,
        minimum_ffmpeg_release: MIN_FFMPEG_RELEASE,
    })
}
