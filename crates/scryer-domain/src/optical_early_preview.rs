//! Stills of a disc's titles that came ahead of its read, and how the work on
//! them ended.
use serde::{Deserialize, Serialize};

use crate::optical::optical_codes;

optical_codes!(
    /// What came of a disc's early previews.
    OpticalEarlyPreviewsState {
        /// Every still of every title is here.
        Complete => "complete",
        /// Some are here, and are good.
        Partial => "partial",
        /// None is.
        Failed => "failed",
        /// The worker said something this version does not know.
        Unknown => "unknown",
    }
);

optical_codes!(
    /// Why an early preview, or all of them, did not come.
    OpticalEarlyPreviewFault {
        /// The work was stopped, most often for a read that wants the drive.
        Stopped => "EARLY_PREVIEW_STOPPED",
        /// The disc's worker makes none.
        NotSupported => "EARLY_PREVIEW_NOT_SUPPORTED",
        /// The worker has no MakeMKV registration.
        NoRegistration => "EARLY_PREVIEW_NO_REGISTRATION",
        /// MakeMKV's library is not installed beside it, or lacks a function.
        LibraryMissing => "EARLY_PREVIEW_LIBRARY_MISSING",
        /// The library is there and the system would not load it: it is for
        /// another processor, damaged, or not signed as the system asks.
        LibraryNotLoaded => "EARLY_PREVIEW_LIBRARY_NOT_LOADED",
        /// The library could not open the disc.
        DiscNotOpened => "EARLY_PREVIEW_DISC_NOT_OPENED",
        /// The disc's file system or its navigation could not be read.
        DiscUnreadable => "EARLY_PREVIEW_DISC_UNREADABLE",
        /// The drive holds another disc by now, or none.
        DiscChanged => "EARLY_PREVIEW_DISC_CHANGED",
        /// Something else is using the drive.
        DriveBusy => "EARLY_PREVIEW_DRIVE_BUSY",
        /// The disc's navigation names no title that plays.
        NoTitles => "EARLY_PREVIEW_NO_TITLES",
        /// The disc has more titles than are sampled; those past them were left.
        TitleLimit => "EARLY_PREVIEW_TITLE_LIMIT",
        /// The title is on a DVD and scrambled: it can only be shown once the
        /// disc was read.
        Scrambled => "EARLY_PREVIEW_SCRAMBLED",
        /// The navigation does not say where in the title's clip the place lies.
        NoAccessPoint => "EARLY_PREVIEW_NO_ACCESS_POINT",
        /// The title's clip is not on the disc, or ends before the place.
        ClipNotFound => "EARLY_PREVIEW_CLIP_NOT_FOUND",
        /// The drive could not read the clip there.
        ClipUnreadable => "EARLY_PREVIEW_CLIP_UNREADABLE",
        /// The library could not decrypt the clip there.
        DecryptFailed => "EARLY_PREVIEW_DECRYPT_FAILED",
        /// What was read there gave no frame.
        NotDecoded => "EARLY_PREVIEW_NOT_DECODED",
        /// The still is longer than one may be.
        TooLarge => "EARLY_PREVIEW_TOO_LARGE",
        /// The worker's scratch has no room.
        NoRoom => "EARLY_PREVIEW_NO_ROOM",
        /// The work ran past its time.
        TimedOut => "EARLY_PREVIEW_TIMED_OUT",
        /// The helper process that reads the disc did not start or ended early.
        HelperFailed => "EARLY_PREVIEW_HELPER_FAILED",
        /// The still did not reach Scryer, or was not kept.
        UploadFailed => "EARLY_PREVIEW_UPLOAD_FAILED",
        /// The worker gave a reason this version does not know, or none.
        Unknown => "EARLY_PREVIEW_UNKNOWN",
    }
);

/// Which still of which title: a Blu-ray's playlist number or a DVD's title
/// number, the part of it where a playlist is offered in parts, counted from
/// 1, and the still's place among the title's, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpticalEarlyStillId {
    pub title: u32,
    pub part: Option<u32>,
    pub sample: u32,
}

/// One still that is here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpticalEarlyStill {
    pub id: OpticalEarlyStillId,
    /// How many the title was given; some may be missing.
    pub samples: u32,
    /// Where in the title, or the part, it lies.
    pub at_ms: u64,
    /// How long the title, or the part, is.
    pub length_ms: u64,
    /// The chapter that starts there, counted from 1.
    pub chapter: Option<u32>,
    pub size_bytes: u64,
}

/// One still that was tried and did not come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpticalEarlyMiss {
    pub id: OpticalEarlyStillId,
    pub fault: OpticalEarlyPreviewFault,
}

/// How the work on a disc's early previews ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalEarlyPreviewsEnd {
    pub state: OpticalEarlyPreviewsState,
    /// Why not all of them came; `None` when they did.
    pub cause: Option<OpticalEarlyPreviewFault>,
    pub missing: Vec<OpticalEarlyMiss>,
}

/// What is here of a disc's early previews.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalEarlyPreviews {
    /// By title, part and place.
    pub stills: Vec<OpticalEarlyStill>,
    /// How the last work on them ended; `None` while none did.
    pub end: Option<OpticalEarlyPreviewsEnd>,
}
