//! Why a media file could not be read just now: its share is away, its disk
//! fails, or it changes while it is read. Such a read says nothing about the
//! file, so it is never held against it: whoever asked tries again.

use crate::disk::{PathReading, reason as disk_reasons};
use crate::{AppError, MediaReason, RefusalFact};

/// What kept a media file from being read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaSourceUnreadableCause {
    /// Nothing is at the path. A share that is not mounted looks the same.
    Missing,
    /// The disk did not answer for the path.
    Unreachable,
    /// The read took longer than it may.
    TimedOut,
    /// Scryer may not read the path.
    PermissionDenied,
    /// The read failed part way.
    Io,
    /// The file changed while it was read.
    Changed,
    /// No reader was free in time, so the file was not tried.
    ReadersBusy,
}

impl MediaSourceUnreadableCause {
    pub const ALL: [Self; 7] = [
        Self::Missing,
        Self::Unreachable,
        Self::TimedOut,
        Self::PermissionDenied,
        Self::Io,
        Self::Changed,
        Self::ReadersBusy,
    ];

    /// The cause's stable code.
    pub fn code(self) -> &'static str {
        match self {
            Self::Missing => disk_reasons::DISK_PATH_MISSING,
            Self::Unreachable => disk_reasons::DISK_PATH_UNREACHABLE,
            Self::TimedOut => disk_reasons::DISK_TIMED_OUT,
            Self::PermissionDenied => disk_reasons::DISK_PERMISSION_DENIED,
            Self::Io => MediaReason::ProbeIoFailed.code(),
            Self::Changed => MediaReason::SourceChangedDuringInspection.code(),
            Self::ReadersBusy => "MEDIA_READERS_BUSY",
        }
    }

    /// The cause `code` names; `None` for a code that is none of these.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|cause| cause.code() == code)
    }

    /// Why `reading` offers no file to read.
    fn of_reading(reading: PathReading) -> Self {
        match reading {
            PathReading::Missing { .. } => Self::Missing,
            // The disk service gives its cause as a code only.
            PathReading::Unreachable { cause, .. } => {
                Self::from_code(cause).unwrap_or(Self::Unreachable)
            }
            PathReading::Known { .. } | PathReading::NotObserved => Self::Unreachable,
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    fn of_io(kind: std::io::ErrorKind) -> Self {
        match kind {
            std::io::ErrorKind::NotFound => Self::Missing,
            std::io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            std::io::ErrorKind::TimedOut => Self::TimedOut,
            _ => Self::Io,
        }
    }
}

impl crate::reason_codes::ReasonCode for MediaSourceUnreadableCause {
    fn code(self) -> &'static str {
        Self::code(self)
    }

    fn parse(code: &str) -> Option<Self> {
        Self::from_code(code)
    }
}

/// A media file that could not be read just now, and why.
#[derive(Clone, Debug)]
pub struct MediaSourceUnreadable {
    pub cause: MediaSourceUnreadableCause,
    /// The failure in words, for a log line or an error sentence.
    pub message: String,
}

impl MediaSourceUnreadable {
    /// The file at `path` offered nothing to read.
    pub(crate) fn of_reading(path: &std::path::Path, reading: PathReading) -> Self {
        Self {
            cause: MediaSourceUnreadableCause::of_reading(reading),
            message: format!(
                "failed to read media source metadata for {}: {}",
                path.display(),
                reading.describe_absence()
            ),
        }
    }

    /// The file changed while it was inspected.
    pub(crate) fn changed() -> Self {
        Self {
            cause: MediaSourceUnreadableCause::Changed,
            message: "media source changed during inspection".to_string(),
        }
    }

    /// The error that says so, for a caller that only passes it on.
    pub(crate) fn into_error(self) -> AppError {
        match self.cause {
            MediaSourceUnreadableCause::Changed => {
                AppError::validation_refused(self.cause, self.message)
            }
            MediaSourceUnreadableCause::Missing
            | MediaSourceUnreadableCause::Unreachable
            | MediaSourceUnreadableCause::TimedOut
            | MediaSourceUnreadableCause::PermissionDenied
            | MediaSourceUnreadableCause::Io
            | MediaSourceUnreadableCause::ReadersBusy => AppError::Repository(self.message),
        }
    }

    /// The cause as a fact beside a reason code.
    pub(crate) fn fact(&self) -> RefusalFact {
        RefusalFact::new(
            crate::transcoding::jobs::refusal::SOURCE_CAUSE_FACT,
            self.cause.code(),
        )
    }
}

/// What a failed native probe says: something about the file, or only that
/// it could not be read just now.
#[cfg(feature = "runtime-media-analysis")]
#[derive(Clone, Debug)]
pub(crate) enum ProbeFault {
    Unreadable(MediaSourceUnreadable),
    /// The file ends before its container says it does.
    EndsEarly,
    Malformed,
    /// A format the probe does not read, or a failure this version does not
    /// know.
    Unsupported,
}

#[cfg(feature = "runtime-media-analysis")]
impl ProbeFault {
    pub(crate) fn of(error: &mediaprobe::ProbeError) -> Self {
        match error {
            mediaprobe::ProbeError::Io {
                kind: std::io::ErrorKind::UnexpectedEof,
                ..
            } => Self::EndsEarly,
            mediaprobe::ProbeError::Io { kind, .. } => Self::Unreadable(MediaSourceUnreadable {
                cause: MediaSourceUnreadableCause::of_io(*kind),
                message: error.to_string(),
            }),
            mediaprobe::ProbeError::SourceChanged => {
                Self::Unreadable(MediaSourceUnreadable::changed())
            }
            mediaprobe::ProbeError::Malformed(_) => Self::Malformed,
            _ => Self::Unsupported,
        }
    }
}

/// Why a native catalog probe gave no answer about the file.
#[cfg(feature = "runtime-media-analysis")]
#[derive(Debug)]
pub(crate) enum CatalogProbeError {
    Unreadable(MediaSourceUnreadable),
    /// The probe itself failed, whatever the file.
    Worker(AppError),
}

#[cfg(feature = "runtime-media-analysis")]
impl From<MediaSourceUnreadable> for CatalogProbeError {
    fn from(unreadable: MediaSourceUnreadable) -> Self {
        Self::Unreadable(unreadable)
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    #[test]
    fn a_cause_comes_back_from_its_code() {
        let mut codes = std::collections::BTreeSet::new();
        for cause in MediaSourceUnreadableCause::ALL {
            assert_eq!(
                MediaSourceUnreadableCause::from_code(cause.code()),
                Some(cause)
            );
            assert!(codes.insert(cause.code()));
        }
        assert_eq!(MediaSourceUnreadableCause::from_code("NEWER_CODE"), None);
    }

    #[test]
    fn a_readings_cause_is_kept() {
        let observed_at = chrono::Utc::now();
        let of = |reading| MediaSourceUnreadableCause::of_reading(reading);
        assert_eq!(
            of(PathReading::Missing { observed_at }),
            MediaSourceUnreadableCause::Missing
        );
        for (cause, expected) in [
            (
                disk_reasons::DISK_TIMED_OUT,
                MediaSourceUnreadableCause::TimedOut,
            ),
            (
                disk_reasons::DISK_PERMISSION_DENIED,
                MediaSourceUnreadableCause::PermissionDenied,
            ),
            (
                disk_reasons::DISK_PATH_UNREACHABLE,
                MediaSourceUnreadableCause::Unreachable,
            ),
        ] {
            assert_eq!(
                of(PathReading::Unreachable { observed_at, cause }),
                expected
            );
            assert_eq!(expected.code(), cause);
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[test]
    fn only_a_probe_that_could_not_read_the_file_is_unreadable() {
        let io = |kind| mediaprobe::ProbeError::Io {
            kind,
            message: "synthetic".to_string(),
        };
        let cause = |error: mediaprobe::ProbeError| match ProbeFault::of(&error) {
            ProbeFault::Unreadable(unreadable) => Some(unreadable.cause),
            ProbeFault::EndsEarly | ProbeFault::Malformed | ProbeFault::Unsupported => None,
        };
        assert_eq!(
            cause(io(std::io::ErrorKind::Other)),
            Some(MediaSourceUnreadableCause::Io)
        );
        assert_eq!(
            cause(io(std::io::ErrorKind::NotFound)),
            Some(MediaSourceUnreadableCause::Missing)
        );
        assert_eq!(
            cause(mediaprobe::ProbeError::SourceChanged),
            Some(MediaSourceUnreadableCause::Changed)
        );
        assert_eq!(cause(io(std::io::ErrorKind::UnexpectedEof)), None);
        assert_eq!(
            cause(mediaprobe::ProbeError::Malformed("synthetic".to_string())),
            None
        );
    }
}
