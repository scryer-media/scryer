//! Why a disc, or a title of one, is held instead of imported.
//!
//! The codes are also listed in [`super::import`] and [`super::media`], where
//! the rest of those areas' reasons are.

use scryer_domain::OpticalTitleReason;

use crate::optical::refusal::{CopyLost, OpticalReason};
use crate::reason_codes::ReasonCode;

crate::reason_codes! {
    /// What the import of a disc kept as a folder waits for, or why it is
    /// held.
    pub enum DiscImportReason {
        /// The disc does not say which of its titles is the film: no
        /// title, too many, several of similar length, or a DVD title
        /// whose play order, and so whose length, is not known. Carries
        /// [`super::import::DISC_CANDIDATE_COUNT_FACT`] and
        /// [`super::import::DISC_TOP_DURATIONS_FACT`], and
        /// [`super::import::DISC_TITLE_FACT`] for such a DVD title.
        TitleUnclear => "IMPORT_DISC_TITLE_UNCLEAR",
        /// The chosen title's stream list is not the same for every clip
        /// it plays, names a stream that cannot be carried over, or (on a
        /// DVD) has subpictures without a palette or a video object file
        /// missing from the folder. Carries
        /// [`super::import::DISC_PLAY_ITEM_FACT`],
        /// [`super::import::DISC_STREAM_CATEGORY_FACT`] and
        /// [`super::import::DISC_STREAM_POSITION_FACT`].
        StreamsUnclear => "IMPORT_DISC_STREAMS_UNCLEAR",
        /// A title long enough to be the film is still scrambled. Carries
        /// [`super::import::DISC_TITLE_FACT`].
        Scrambled => "IMPORT_DISC_SCRAMBLED",
        /// The disc's index or one of its playlists is missing or cannot
        /// be read. Carries [`super::import::DISC_TITLE_FACT`] when a
        /// playlist is the cause.
        NavigationIncomplete => "IMPORT_DISC_NAVIGATION_INCOMPLETE",
        /// The title that would be the film has more than one camera
        /// angle. Carries [`super::import::DISC_ANGLE_COUNT_FACT`].
        MultiAngle => "IMPORT_DISC_MULTI_ANGLE",
        /// The disc starts its titles from Java programs and no disc
        /// lookup named the film's title.
        BdjUnresolved => "IMPORT_DISC_BDJ_UNRESOLVED",
        /// The only titles long enough to be the film hold on a still or
        /// wait for input. Carries [`super::import::DISC_TITLE_FACT`].
        StillOrInteractive => "IMPORT_DISC_STILL_OR_INTERACTIVE",
        /// The disc is not a Blu-ray or a DVD, so it cannot be turned
        /// into one movie file. Carries
        /// [`super::import::DISC_FORMAT_FACT`].
        FormatUnsupported => "IMPORT_DISC_FORMAT_UNSUPPORTED",
        /// The disc's film is clear and its quality profile names a
        /// transcode profile, so a transcode job turns it into one
        /// Matroska file; the import is processing until that job places
        /// it.
        RemuxQueued => "IMPORT_DISC_REMUX_QUEUED",
        /// The transcode job that copied the disc's film ended without
        /// placing it: it failed, was refused or was cancelled. The
        /// import is held as it was before the copy, for the operator to
        /// copy it again or pick a title in Manual Import; the result's
        /// `disc_copy_end` carries the job and its own reason.
        RemuxEnded => "IMPORT_DISC_REMUX_ENDED",
        /// The disc's film is clear, but the title's quality profile
        /// names no transcode profile, so nothing can turn the disc into
        /// one file and the import is held.
        NoRemuxPolicy => "IMPORT_DISC_NO_REMUX_POLICY",
        /// A play item of the chosen title starts or ends inside a
        /// program sequence of its clip other than the one it plays, or a
        /// DVD cell of it has no presentation times, so it cannot be
        /// copied as one byte range. Carries
        /// [`super::import::DISC_PLAY_ITEM_FACT`].
        SeamUnaligned => "IMPORT_DISC_SEAM_UNALIGNED",
        /// The chosen title needs more byte ranges than one source
        /// carries, or a range that does not fit in 64 bits.
        LayoutTooLarge => "IMPORT_DISC_LAYOUT_TOO_LARGE",
        /// The chosen title has a Dolby Vision enhancement layer that
        /// cannot be carried: it does not play exactly one layer path
        /// over the same clips as the title, or a clip does not hold
        /// exactly one layer stream on the same packet id. The title is
        /// held rather than copied without it. Carries
        /// [`super::import::DISC_DOLBY_VISION_CHECK_FACT`], and
        /// [`super::import::DISC_PLAY_ITEM_FACT`] when one play item is
        /// the cause.
        DolbyVisionUnclear => "IMPORT_DISC_DOLBY_VISION_UNCLEAR",
        /// The chosen title has Dolby Vision and the transcode profile
        /// would lose it: the profile copies the video and converts the
        /// audio, or it keeps Dolby Vision but encodes with settings that
        /// rule out every encoder that writes it (GPU only, a pinned
        /// encoder other than SVT-AV1, libaom or x265, or 8 bits). A
        /// profile that copies every track, or encodes to 10-bit AV1 with
        /// SVT-AV1 or libaom or to 10-bit HEVC with x265, keeps it, so
        /// the title is held rather than written without it.
        DolbyVisionNeedsRemux => "IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX",
        /// Another title of this download's disc, or the title of another
        /// of its discs, is already being copied into a movie file for
        /// this import, so this pick was not copied.
        OtherTitleQueued => "IMPORT_DISC_OTHER_TITLE_QUEUED",
        /// This download's disc import already placed a movie file copied
        /// from the disc, so no other pick of the download is queued or
        /// copied. The library file is kept.
        TitleAlreadyPlaced => "IMPORT_DISC_TITLE_ALREADY_PLACED",
        /// The download is a Blu-ray folder, but the host that runs
        /// Scryer turned transcoding off with
        /// `SCRYER_DISABLE_TRANSCODING`, so nothing can turn the disc
        /// into a movie file and the import is held for review. The
        /// download and its files are kept.
        TranscodingDisabled => "IMPORT_DISC_TRANSCODING_DISABLED",
        /// The requested disc title does not exist.
        RequestedTitleMissing => "MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST",
    }
}

/// Why a title of a disc is held for review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscHoldReason {
    /// The disc does not say enough, or its import waits.
    Disc(DiscImportReason),
    /// What the read of the disc left does not give the title.
    Optical(OpticalReason),
    /// The title could not be, or was not, read alone.
    Title(OpticalTitleReason),
}

impl DiscHoldReason {
    /// The stable code clients read.
    pub fn code(self) -> &'static str {
        match self {
            Self::Disc(reason) => reason.code(),
            Self::Optical(reason) => reason.code(),
            Self::Title(reason) => reason.as_str(),
        }
    }

    /// The reason a code names; `None` for a code that is none of these.
    pub fn parse(code: &str) -> Option<Self> {
        DiscImportReason::parse(code)
            .map(Self::Disc)
            .or_else(|| OpticalReason::parse(code).map(Self::Optical))
            .or_else(|| OpticalTitleReason::parse(code).map(Self::Title))
    }
}

impl std::fmt::Display for DiscHoldReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl ReasonCode for DiscHoldReason {
    fn code(self) -> &'static str {
        Self::code(self)
    }

    fn parse(code: &str) -> Option<Self> {
        Self::parse(code)
    }
}

impl From<DiscImportReason> for DiscHoldReason {
    fn from(reason: DiscImportReason) -> Self {
        Self::Disc(reason)
    }
}

impl From<OpticalReason> for DiscHoldReason {
    fn from(reason: OpticalReason) -> Self {
        Self::Optical(reason)
    }
}

impl From<CopyLost> for DiscHoldReason {
    fn from(lost: CopyLost) -> Self {
        Self::Optical(lost.reason())
    }
}

impl From<OpticalTitleReason> for DiscHoldReason {
    fn from(reason: OpticalTitleReason) -> Self {
        Self::Title(reason)
    }
}

#[cfg(all(test, unit_test_group = "3"))]
mod tests {
    use super::*;

    /// Each reason's code reads back as a reason with that code. A title's
    /// own reasons share some codes with the read's, so the code is what is
    /// compared, not the area it was read as.
    #[test]
    fn every_hold_reason_reads_back_by_its_code() {
        let every = DiscImportReason::ALL
            .iter()
            .map(|reason| DiscHoldReason::from(*reason))
            .chain(OpticalReason::ALL.iter().map(|reason| (*reason).into()))
            .chain(OpticalTitleReason::ALL.into_iter().map(Into::into));
        for reason in every {
            assert_eq!(
                DiscHoldReason::parse(reason.code()).map(DiscHoldReason::code),
                Some(reason.code())
            );
        }
        assert_eq!(
            DiscHoldReason::parse("IMPORT_DISC_FROM_A_NEWER_BUILD"),
            None
        );
    }
}
