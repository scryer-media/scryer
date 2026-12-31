//! Stable reasons for optical import refusals.
//!
//! [`OpticalReason`] is every reason of the area and holds the one conversion
//! to a code and back. The other types here are the parts of it that some
//! workflow decides on, each converted to it by `reason`.
use scryer_domain::{
    OpticalPieceReason, OpticalReadFailure, OpticalReadReport, OpticalTitleReason,
};
use scryer_transcode_link::messages::PassEnd;

use crate::reason_codes::{ReasonCode, StoredReason};
use crate::transcoding::jobs::refusal::PassEndCode;

crate::reason_codes! {
    /// Why the optical disc import refused, held or ended something.
    pub enum OpticalReason {
        /// Optical imports are disabled.
        Disabled => "OPTICAL_DISABLED",
        /// No connected worker offers this drive.
        DriveNotFound => "OPTICAL_DRIVE_NOT_FOUND",
        /// Another job holds this drive.
        DriveBusy => "OPTICAL_DRIVE_BUSY",
        /// The worker cannot access the device nodes.
        DrivePermissionDenied => "OPTICAL_DRIVE_PERMISSION_DENIED",
        /// The generation or fingerprint changed.
        DiscChanged => "OPTICAL_DISC_CHANGED",
        /// The drive no longer contains the disc.
        DiscRemoved => "OPTICAL_DISC_REMOVED",
        /// The worker could not read the navigation files.
        DiscUnreadable => "OPTICAL_DISC_UNREADABLE",
        /// The drive refused to read the disc's information files because of
        /// its copy protection.
        DiscCopyProtected => "OPTICAL_DISC_COPY_PROTECTED",
        /// The disc is not a supported format.
        DiscFormatUnsupported => "OPTICAL_DISC_FORMAT_UNSUPPORTED",
        /// The navigation frame exceeds a size or count limit.
        NavigationTooLarge => "OPTICAL_NAVIGATION_TOO_LARGE",
        /// The requested reader is unavailable.
        ReaderUnavailable => "OPTICAL_READER_UNAVAILABLE",
        /// The reader reported missing keys.
        ReaderKeysMissing => "OPTICAL_READER_KEYS_MISSING",
        /// The selected reader needs registration.
        ReaderRegistrationRequired => "OPTICAL_READER_REGISTRATION_REQUIRED",
        /// The reader could not open the disc.
        ReaderCannotOpen => "OPTICAL_READER_CANNOT_OPEN",
        /// The reader ended with a failure.
        ReaderFailed => "OPTICAL_READER_FAILED",
        /// The drive could not read part of the disc: a scratch, dirt or a drive
        /// fault. Another reader is not tried; the read may be started again,
        /// after cleaning the disc.
        DriveReadError => "OPTICAL_DRIVE_READ_ERROR",
        /// The reader found that what it read does not match the disc's own
        /// hashes. The read may be started again.
        ReadHashMismatch => "OPTICAL_READ_HASH_MISMATCH",
        /// The drive refused the reader the disc's volume id, and no other
        /// reader was left to try. The read may be started again.
        ReaderAuthRefused => "OPTICAL_READER_AUTH_REFUSED",
        /// MakeMKV did not list the drive exactly once, so it could not be told
        /// which drive to read; nothing was read. The read may be started again.
        ReaderDriveUnresolved => "OPTICAL_READER_DRIVE_UNRESOLVED",
        /// MakeMKV offers no single title of its own that is the disc title, so
        /// reading only chosen titles cannot deliver it.
        TitleNotMapped => "OPTICAL_TITLE_NOT_MAPPED",
        /// A title MakeMKV read is larger than the space set aside for it, so it
        /// was not sent.
        TitleTooLarge => "OPTICAL_TITLE_TOO_LARGE",
        /// The worker lacks scratch space for this disc.
        WorkerScratchInsufficient => "OPTICAL_WORKER_SCRATCH_INSUFFICIENT",
        /// The core lacks scratch space for this import.
        ScratchInsufficient => "OPTICAL_SCRATCH_INSUFFICIENT",
        /// The drive worker disconnected before the operation finished.
        WorkerDisconnected => "OPTICAL_WORKER_DISCONNECTED",
        /// The drive's worker stayed connected but did not finish reading the
        /// navigation files in time.
        NavigationTimedOut => "OPTICAL_NAVIGATION_TIMED_OUT",
        /// One or more required files are missing.
        ReadIncomplete => "OPTICAL_READ_INCOMPLETE",
        /// An uploaded file failed verification.
        UploadVerificationFailed => "OPTICAL_UPLOAD_VERIFICATION_FAILED",
        /// The selected titles no longer match the disc.
        SelectionStale => "OPTICAL_SELECTION_STALE",
        /// The stored selection exceeds its size limit.
        SelectionTooLarge => "OPTICAL_SELECTION_TOO_LARGE",
        /// The retained copy has expired.
        CopyExpired => "OPTICAL_COPY_EXPIRED",
        /// No worker can render this preview.
        PreviewUnavailable => "OPTICAL_PREVIEW_UNAVAILABLE",
        /// The requested preview exceeds its bounds.
        PreviewLimit => "OPTICAL_PREVIEW_LIMIT",
        /// A device or executable path setting exceeds its bounds or contains invalid characters.
        SettingInvalid => "OPTICAL_SETTING_INVALID",
        /// No open optical import has this id.
        ImportNotFound => "OPTICAL_IMPORT_NOT_FOUND",
        /// The import is not inspected yet, or its read cannot start now.
        ImportNotReady => "OPTICAL_IMPORT_NOT_READY",
        /// Scryer reads no disc on this worker: an administrator turned it off.
        WorkerDisabled => "OPTICAL_WORKER_DISABLED",
        /// The worker does not run Scryer's own ffmpeg at the level disc and
        /// menu work needs, so it reads no disc and makes no menu or preview.
        WorkerFfmpegUnsupported => "OPTICAL_WORKER_FFMPEG_UNSUPPORTED",
        /// The worker is paused on its machine and takes no new disc work.
        WorkerPaused => "OPTICAL_WORKER_PAUSED",
        /// The import completed, expired or was cancelled; it cannot be cancelled
        /// or changed, and nothing more is kept or previewed in its folder.
        ImportEnded => "OPTICAL_IMPORT_ENDED",
        /// A page cursor that no listing gave.
        CursorInvalid => "OPTICAL_CURSOR_INVALID",
        /// The worker could not open the drive's tray, for a reason it did not
        /// name with an optical code.
        EjectFailed => "OPTICAL_EJECT_FAILED",
        /// A key file larger than Scryer keeps.
        KeyFileTooLarge => "OPTICAL_KEY_FILE_TOO_LARGE",
        /// A key file with no bytes.
        KeyFileEmpty => "OPTICAL_KEY_FILE_EMPTY",
        /// Scryer already keeps as many key files as it may.
        KeyFileLimit => "OPTICAL_KEY_FILE_LIMIT",
        /// No key file has this id.
        KeyFileNotFound => "OPTICAL_KEY_FILE_NOT_FOUND",
        /// A key file name that is not a plain file name.
        KeyFileNameInvalid => "OPTICAL_KEY_FILE_NAME_INVALID",
        /// Another key file is being uploaded; try again once it has finished.
        KeyFileUploadBusy => "OPTICAL_KEY_FILE_UPLOAD_BUSY",
        /// A chosen title already runs or was placed: the selection stays as it
        /// is.
        SelectionLocked => "OPTICAL_SELECTION_LOCKED",
        /// A selection names no title, a title twice, more titles or episodes than
        /// one import places, or a title the disc does not have.
        SelectionInvalid => "OPTICAL_SELECTION_INVALID",
        /// A chosen title of a series disc names no episode.
        EpisodesRequired => "OPTICAL_EPISODES_REQUIRED",
        /// An episode is assigned to two chosen titles of the disc.
        EpisodeChosenTwice => "OPTICAL_EPISODE_CHOSEN_TWICE",
        /// An assigned episode is not one of the library title's.
        EpisodeNotInTitle => "OPTICAL_EPISODE_NOT_IN_TITLE",
        /// One chosen title's episodes are in different seasons.
        EpisodeSeasonsMixed => "OPTICAL_EPISODE_SEASONS_MIXED",
        /// A chosen title plays two or more other chosen titles one after another.
        TitlePlayAll => "OPTICAL_TITLE_PLAY_ALL",
        /// Two chosen titles play the same clips.
        TitleDuplicate => "OPTICAL_TITLE_DUPLICATE",
        /// A chosen title is one whose contents the disc reader could not
        /// describe, so Scryer cannot copy it.
        TitleUnsupported => "OPTICAL_TITLE_UNSUPPORTED",
        /// The title, or every title, has not ended without a file: nothing to try
        /// again.
        TitleNotRetryable => "OPTICAL_TITLE_NOT_RETRYABLE",
        /// The library title was deleted before the disc title was placed.
        TitleDeleted => "OPTICAL_TITLE_DELETED",
        /// The optical import was cancelled before the disc title was placed.
        ImportCancelled => "OPTICAL_IMPORT_CANCELLED",
        /// The quality profile the disc's titles are made with, or the transcode
        /// profile it names, is not there any more.
        ProfileNotFound => "OPTICAL_PROFILE_NOT_FOUND",
        /// The import's menu has no picture of that page, button and state.
        MenuPictureNotFound => "OPTICAL_MENU_PICTURE_NOT_FOUND",
        /// The import has no preview of that number, or it has not arrived.
        PreviewNotFound => "OPTICAL_PREVIEW_NOT_FOUND",
        /// The preview was not done by its deadline.
        PreviewTimedOut => "OPTICAL_PREVIEW_TIMED_OUT",
        /// A preview file ticket Scryer does not hold, or one for another file.
        PreviewTicketInvalid => "OPTICAL_PREVIEW_TICKET_INVALID",
        /// A preview file ticket that lapsed: ask for a new one.
        PreviewTicketExpired => "OPTICAL_PREVIEW_TICKET_EXPIRED",
        /// No chosen title, or not that one, is held for a file its read could
        /// not read whole: there is no read to accept.
        ReadNotAcceptable => "OPTICAL_READ_NOT_ACCEPTABLE",
        /// A read waits for its disc, and the disc in its drive is another one.
        AnotherDiscInDrive => "OPTICAL_ANOTHER_DISC_IN_DRIVE",
        /// The worker stayed connected but kept refusing the read, or a
        /// preview, as busy with another job, more often than Scryer asks.
        WorkerBusy => "OPTICAL_WORKER_BUSY",
        /// The drive's worker has no MakeMKV that reads chosen titles alone.
        TitlesModeUnavailable => "OPTICAL_TITLES_MODE_UNAVAILABLE",
        /// MakeMKV has not listed the disc's titles yet, which a read of chosen
        /// titles needs.
        TitleScanRequired => "OPTICAL_TITLE_SCAN_REQUIRED",
        /// Listing the disc's titles took longer than Scryer waits.
        TitleScanTimedOut => "OPTICAL_TITLE_SCAN_TIMED_OUT",
        /// MakeMKV cannot deliver a title that was chosen for a read of chosen
        /// titles.
        TitleNotOffered => "OPTICAL_TITLE_NOT_OFFERED",
        /// A chosen title plays a file two attempts at the read got different
        /// bytes of; it is held until the operator accepts the read for it.
        ReadsDisagree => "OPTICAL_READS_DISAGREE",
        /// The title's files were read by a reader that reported nothing wrong
        /// with them and cannot vouch for them.
        ReadUnvouched => "OPTICAL_READ_UNVOUCHED",
        /// Sectors the title plays are still scrambled, or were descrambled
        /// wrongly: the read's files do not play.
        ReadNotDescrambled => "OPTICAL_READ_NOT_DESCRAMBLED",
        /// The read's files end before the title does.
        ReadIncompleteTitle => "OPTICAL_READ_INCOMPLETE_TITLE",
        /// A chosen episode or film has a file already, and nobody said whether
        /// it is replaced.
        ExistingFilesUnanswered => "OPTICAL_EXISTING_FILES_UNANSWERED",
        /// The title is held: its episode or film has a file already, and the
        /// operator chose to keep it.
        ExistingFileKept => "OPTICAL_EXISTING_FILE_KEPT",
        /// The quality profile would lose the Dolby Vision of a chosen title.
        DolbyVisionLost => "OPTICAL_DOLBY_VISION_LOST",
        /// No connected worker can encode what the quality profile asks for.
        ProfileNotEncodable => "OPTICAL_PROFILE_NOT_ENCODABLE",
        /// A start that waited for the disc's titles to be scanned could not go
        /// on, for a reason no optical code names.
        StartFailed => "OPTICAL_START_FAILED",
        /// The title's copy failed, and nothing more is known of why.
        TitleFailed => "OPTICAL_TITLE_FAILED",
        /// A file of the read did not reach Scryer.
        ReadUploadFailed => "OPTICAL_READ_UPLOAD_FAILED",
        /// The pass stopped making progress.
        ReaderStalled => "OPTICAL_READER_STALLED",
        /// The worker had a fault of its own.
        WorkerFailed => "OPTICAL_WORKER_FAILED",
        /// The worker refused the pass for a reason of its own.
        WorkerRefused => "OPTICAL_WORKER_REFUSED",
        /// What was entered cannot be a MakeMKV registration key.
        MakemkvKeyInvalid => "OPTICAL_MAKEMKV_KEY_INVALID",
        /// A kept preview that browsers cannot draw is not made again: Scryer no
        /// longer keeps the disc's copy it is made from.
        PreviewCannotBeRemade => "OPTICAL_PREVIEW_CANNOT_BE_REMADE",
        /// The worker holds no copy of the disc any more, or not the one it
        /// read.
        WorkerCopyGone => "OPTICAL_WORKER_COPY_GONE",
        /// The worker's disk damaged a file the title plays since the read.
        WorkerCopyDamaged => "OPTICAL_WORKER_COPY_DAMAGED",
    }
}

/// The fact naming the disc titles a code is about.
pub const TITLE_IDS_FACT: &str = "titleIds";
/// The fact naming the episodes a code is about.
pub const EPISODE_IDS_FACT: &str = "episodeIds";
/// The fact naming the disc's stream files a code is about, by their path
/// on the disc.
pub const FILES_FACT: &str = "files";
/// The fact carrying the worker's own words on a read that failed, for
/// showing only.
pub const WORKER_SAID_FACT: &str = "workerSaid";

/// The reasons a title is held with for the files it plays, named in
/// [`FILES_FACT`]: its read reported damage in them, cannot vouch for them,
/// got different bytes of them at two attempts, left them scrambled or left
/// their end out. The operator may accept the read for such a title.
pub const FILE_HOLD_REASONS: [OpticalReason; 5] = [
    OpticalReason::DiscUnreadable,
    OpticalReason::ReadUnvouched,
    OpticalReason::ReadsDisagree,
    OpticalReason::ReadNotDescrambled,
    OpticalReason::ReadIncompleteTitle,
];

/// Why a title is held whose disc stayed on the worker that read it: the
/// worker can no longer make the title of its copy, and the disc is to be
/// read again. Its wire form is the refusal code; [`CopyLost::code`] and
/// [`CopyLost::parse`] are the one conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CopyLost {
    /// The worker holds no copy of the disc any more, or not the one it
    /// read: `OPTICAL_WORKER_COPY_GONE`.
    Gone,
    /// The worker's disk damaged a file the title plays since the read:
    /// `OPTICAL_WORKER_COPY_DAMAGED`.
    Damaged,
}

impl CopyLost {
    pub const ALL: [Self; 2] = [Self::Gone, Self::Damaged];

    /// The area's reason.
    pub const fn reason(self) -> OpticalReason {
        match self {
            Self::Gone => OpticalReason::WorkerCopyGone,
            Self::Damaged => OpticalReason::WorkerCopyDamaged,
        }
    }

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        self.reason().code()
    }

    /// What the area's reason says was lost; `None` for any other reason.
    pub fn of(reason: OpticalReason) -> Option<Self> {
        Self::ALL.into_iter().find(|lost| lost.reason() == reason)
    }

    /// The reason a code names; `None` for any other code.
    pub fn parse(code: &str) -> Option<Self> {
        OpticalReason::parse(code).and_then(Self::of)
    }
}

/// Why a disc pass, a navigation or a read, ended without what it was
/// for, as the import acts on it: one variant per refusal a pass end maps
/// to. Its wire form is the refusal code; [`PassReason::code`] and
/// [`PassReason::parse`] are the one conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PassReason {
    /// The drive no longer holds a disc: `OPTICAL_DISC_REMOVED`.
    DiscRemoved,
    /// Another disc is in the drive, or the disc was taken out and put
    /// back: `OPTICAL_DISC_CHANGED`.
    DiscChanged,
    /// The drive could not read the navigation files, or a read delivered
    /// files with bytes it could not read: `OPTICAL_DISC_UNREADABLE`.
    DiscUnreadable,
    /// The navigation files exceed their bounds: `OPTICAL_NAVIGATION_TOO_LARGE`.
    NavigationTooLarge,
    /// `OPTICAL_READER_UNAVAILABLE`.
    ReaderUnavailable,
    /// `OPTICAL_READER_KEYS_MISSING`.
    ReaderKeysMissing,
    /// `OPTICAL_READER_REGISTRATION_REQUIRED`.
    ReaderRegistrationRequired,
    /// `OPTICAL_READER_CANNOT_OPEN`.
    ReaderCannotOpen,
    /// `OPTICAL_READER_FAILED`.
    ReaderFailed,
    /// The drive could not read part of the disc: `OPTICAL_DRIVE_READ_ERROR`.
    DriveReadError,
    /// A copied file failed the disc's own hash: `OPTICAL_READ_HASH_MISMATCH`.
    ReadHashMismatch,
    /// The drive refused the reader's authentication: `OPTICAL_READER_AUTH_REFUSED`.
    ReaderAuthRefused,
    /// The reader could not name the drive in its own terms:
    /// `OPTICAL_READER_DRIVE_UNRESOLVED`.
    ReaderDriveUnresolved,
    /// A title read's title is none of MakeMKV's: `OPTICAL_TITLE_NOT_MAPPED`.
    TitleNotMapped,
    /// A title read's title outgrew its limit: `OPTICAL_TITLE_TOO_LARGE`.
    TitleTooLarge,
    /// The worker went away: `OPTICAL_WORKER_DISCONNECTED`.
    WorkerDisconnected,
    /// The worker did not take the job, as it held another one:
    /// `OPTICAL_WORKER_BUSY`.
    WorkerBusy,
    /// The worker's scratch fell short: `OPTICAL_WORKER_SCRATCH_INSUFFICIENT`.
    WorkerScratchInsufficient,
    /// A file of the read did not reach Scryer: `OPTICAL_READ_UPLOAD_FAILED`.
    UploadFailed,
    /// The pass stopped making progress: `OPTICAL_READER_STALLED`.
    ReaderStalled,
    /// The worker had a fault of its own: `OPTICAL_WORKER_FAILED`.
    WorkerFailed,
    /// The worker refused the pass for a reason of its own:
    /// `OPTICAL_WORKER_REFUSED`.
    WorkerRefused,
    /// The worker does not run Scryer's own ffmpeg at the level the pass
    /// needs: `OPTICAL_WORKER_FFMPEG_UNSUPPORTED`.
    WorkerFfmpegUnsupported,
    /// The pass ended before it was done with nothing more to say of it: it
    /// was cancelled, ended as only a transcode does, or ended in a way this
    /// build does not know. `OPTICAL_READ_INCOMPLETE`.
    ReadIncomplete,
}

impl PassReason {
    pub const ALL: [Self; 24] = [
        Self::DiscRemoved,
        Self::DiscChanged,
        Self::DiscUnreadable,
        Self::NavigationTooLarge,
        Self::ReaderUnavailable,
        Self::ReaderKeysMissing,
        Self::ReaderRegistrationRequired,
        Self::ReaderCannotOpen,
        Self::ReaderFailed,
        Self::DriveReadError,
        Self::ReadHashMismatch,
        Self::ReaderAuthRefused,
        Self::ReaderDriveUnresolved,
        Self::TitleNotMapped,
        Self::TitleTooLarge,
        Self::WorkerDisconnected,
        Self::WorkerBusy,
        Self::WorkerScratchInsufficient,
        Self::UploadFailed,
        Self::ReaderStalled,
        Self::WorkerFailed,
        Self::WorkerRefused,
        Self::WorkerFfmpegUnsupported,
        Self::ReadIncomplete,
    ];

    /// The area's reason.
    pub const fn reason(self) -> OpticalReason {
        match self {
            Self::DiscRemoved => OpticalReason::DiscRemoved,
            Self::DiscChanged => OpticalReason::DiscChanged,
            Self::DiscUnreadable => OpticalReason::DiscUnreadable,
            Self::NavigationTooLarge => OpticalReason::NavigationTooLarge,
            Self::ReaderUnavailable => OpticalReason::ReaderUnavailable,
            Self::ReaderKeysMissing => OpticalReason::ReaderKeysMissing,
            Self::ReaderRegistrationRequired => OpticalReason::ReaderRegistrationRequired,
            Self::ReaderCannotOpen => OpticalReason::ReaderCannotOpen,
            Self::ReaderFailed => OpticalReason::ReaderFailed,
            Self::DriveReadError => OpticalReason::DriveReadError,
            Self::ReadHashMismatch => OpticalReason::ReadHashMismatch,
            Self::ReaderAuthRefused => OpticalReason::ReaderAuthRefused,
            Self::ReaderDriveUnresolved => OpticalReason::ReaderDriveUnresolved,
            Self::TitleNotMapped => OpticalReason::TitleNotMapped,
            Self::TitleTooLarge => OpticalReason::TitleTooLarge,
            Self::WorkerDisconnected => OpticalReason::WorkerDisconnected,
            Self::WorkerBusy => OpticalReason::WorkerBusy,
            Self::WorkerScratchInsufficient => OpticalReason::WorkerScratchInsufficient,
            Self::UploadFailed => OpticalReason::ReadUploadFailed,
            Self::ReaderStalled => OpticalReason::ReaderStalled,
            Self::WorkerFailed => OpticalReason::WorkerFailed,
            Self::WorkerRefused => OpticalReason::WorkerRefused,
            Self::WorkerFfmpegUnsupported => OpticalReason::WorkerFfmpegUnsupported,
            Self::ReadIncomplete => OpticalReason::ReadIncomplete,
        }
    }

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        self.reason().code()
    }

    /// The pass reason one of the area's reasons is; `None` for a reason no
    /// pass ends with.
    pub fn from_reason(reason: OpticalReason) -> Option<Self> {
        Self::ALL.into_iter().find(|pass| pass.reason() == reason)
    }

    /// The reason a stored refusal code names; `None` for a code that is
    /// not one of a pass's.
    pub fn parse(code: &str) -> Option<Self> {
        OpticalReason::parse(code).and_then(Self::from_reason)
    }

    /// How a pass that ended with `end` ended for the import; `None` for a
    /// pass that ended well. Every end is named, so a new one is decided
    /// here; an end a newer worker sends that this build does not know
    /// reads as an incomplete read.
    pub fn of(end: PassEnd) -> Option<Self> {
        Some(match end {
            PassEnd::PassDone => return None,
            PassEnd::PassDiscRemoved => Self::DiscRemoved,
            PassEnd::PassDiscChanged => Self::DiscChanged,
            PassEnd::PassDiscUnreadable => Self::DiscUnreadable,
            PassEnd::PassDiscTooLarge => Self::NavigationTooLarge,
            PassEnd::PassReaderUnavailable => Self::ReaderUnavailable,
            PassEnd::PassReaderKeysMissing => Self::ReaderKeysMissing,
            PassEnd::PassReaderRegistrationRequired => Self::ReaderRegistrationRequired,
            PassEnd::PassReaderCannotOpen => Self::ReaderCannotOpen,
            PassEnd::PassReaderFailed => Self::ReaderFailed,
            PassEnd::PassReaderReadError => Self::DriveReadError,
            PassEnd::PassReaderHashMismatch => Self::ReadHashMismatch,
            PassEnd::PassReaderAuthRefused => Self::ReaderAuthRefused,
            PassEnd::PassReaderDriveUnresolved => Self::ReaderDriveUnresolved,
            PassEnd::PassTitleNotMapped => Self::TitleNotMapped,
            PassEnd::PassTitleTooLarge => Self::TitleTooLarge,
            PassEnd::PassNotHeld => Self::WorkerBusy,
            PassEnd::PassScratchLow => Self::WorkerScratchInsufficient,
            PassEnd::PassUploadFailed => Self::UploadFailed,
            PassEnd::PassStalled => Self::ReaderStalled,
            PassEnd::PassWorkerError | PassEnd::PassWorkerPanicked | PassEnd::PassStopTimedOut => {
                Self::WorkerFailed
            }
            PassEnd::PassRefused => Self::WorkerRefused,
            // A pass stopped on request, and ends only a transcode, a title
            // made of a kept read, or a pass Scryer never asks for has.
            PassEnd::PassCancelled
            | PassEnd::PassFfmpegFailed
            | PassEnd::PassSourceFailed
            | PassEnd::PassFieldScanTimedOut
            | PassEnd::PassMenuTextTimedOut
            | PassEnd::PassKeptGone
            | PassEnd::PassKeptDamaged
            | PassEnd::PassTitleChanged
            | PassEnd::PassTitleNoRoom
            | PassEnd::PassTitleJoinFailed
            | PassEnd::PassAudioPhase
            | PassEnd::Unknown => Self::ReadIncomplete,
        })
    }

    /// [`Self::of`] for a pass of disc or menu work whose report names the
    /// guard `guard`: one its worker refused because of its ffmpeg build
    /// says so. A plain encode breaks the same guard for reasons of its own
    /// and is not read here.
    pub fn of_report(end: PassEnd, guard: Option<&str>) -> Option<Self> {
        if end == PassEnd::PassRefused && guard.is_some_and(is_ffmpeg_build_guard) {
            return Some(Self::WorkerFfmpegUnsupported);
        }
        Self::of(end)
    }

    /// The failure of an attempt that ended this way before every file was
    /// delivered, when reading the disc again may mend it; `None` for an end
    /// another attempt would only repeat, that needs the operator, or that
    /// has its own way on: the disc's return, or a run that starts by itself
    /// after a lost worker. No such end spends one of the read's attempts.
    pub fn failed_attempt(self) -> Option<OpticalReadFailure> {
        match self {
            Self::DiscUnreadable => Some(OpticalReadFailure::DiscUnreadable),
            Self::DriveReadError => Some(OpticalReadFailure::ReadError),
            Self::ReadHashMismatch => Some(OpticalReadFailure::HashMismatch),
            Self::ReaderStalled => Some(OpticalReadFailure::Stalled),
            Self::ReaderFailed => Some(OpticalReadFailure::ReaderFailed),
            Self::DiscRemoved
            | Self::DiscChanged
            | Self::NavigationTooLarge
            | Self::ReaderUnavailable
            | Self::ReaderKeysMissing
            | Self::ReaderRegistrationRequired
            | Self::ReaderCannotOpen
            | Self::ReaderAuthRefused
            | Self::ReaderDriveUnresolved
            | Self::TitleNotMapped
            | Self::TitleTooLarge
            | Self::WorkerDisconnected
            | Self::WorkerBusy
            | Self::WorkerScratchInsufficient
            | Self::UploadFailed
            | Self::WorkerFailed
            | Self::WorkerRefused
            | Self::WorkerFfmpegUnsupported
            | Self::ReadIncomplete => None,
        }
    }

    /// Whether the next reader of a read's list may try the same disc after
    /// a reader ended this way: a reader that is missing, lacks keys or its
    /// registration, cannot open the disc, failed on its own, was refused
    /// authentication by the drive, or could not tell which drive to read. A
    /// read error, a hash mismatch and a damaged, removed or changed disc end
    /// the read instead.
    pub fn lets_next_reader_try(self) -> bool {
        match self {
            Self::ReaderUnavailable
            | Self::ReaderKeysMissing
            | Self::ReaderRegistrationRequired
            | Self::ReaderCannotOpen
            | Self::ReaderFailed
            | Self::ReaderAuthRefused
            | Self::ReaderDriveUnresolved => true,
            Self::DiscRemoved
            | Self::DiscChanged
            | Self::DiscUnreadable
            | Self::NavigationTooLarge
            | Self::DriveReadError
            | Self::ReadHashMismatch
            | Self::TitleNotMapped
            | Self::TitleTooLarge
            | Self::WorkerDisconnected
            | Self::WorkerBusy
            | Self::WorkerScratchInsufficient
            | Self::UploadFailed
            | Self::ReaderStalled
            | Self::WorkerFailed
            | Self::WorkerRefused
            | Self::WorkerFfmpegUnsupported
            | Self::ReadIncomplete => false,
        }
    }
}

/// Whether a pass's guard code says its worker's ffmpeg is not the build the
/// pass needs.
fn is_ffmpeg_build_guard(guard: &str) -> bool {
    guard == scryer_transcode_command::codes::FFMPEG_BUILD
}

/// Why a preview whose pass broke the guard `guard` failed. A preview is
/// menu and disc work, so a wrong ffmpeg build has the area's own reason.
pub fn preview_guard_reason(guard: &str) -> StoredPreviewReason {
    if is_ffmpeg_build_guard(guard) {
        OpticalReason::WorkerFfmpegUnsupported.into()
    } else {
        StoredPreviewReason::parse(guard)
    }
}

/// Why a preview of an import failed: a reason of the area, or how its pass
/// ended on its worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewReason {
    Optical(OpticalReason),
    Pass(PassEndCode),
}

/// A preview's reason as it is stored and reported. The guard a pass broke,
/// and a refusal of another area, keep their own code.
pub type StoredPreviewReason = StoredReason<PreviewReason>;

impl ReasonCode for PreviewReason {
    fn code(self) -> &'static str {
        match self {
            Self::Optical(reason) => reason.code(),
            Self::Pass(end) => end.code(),
        }
    }

    fn parse(code: &str) -> Option<Self> {
        OpticalReason::parse(code)
            .map(Self::Optical)
            .or_else(|| PassEndCode::parse(code).map(Self::Pass))
    }
}

impl From<OpticalReason> for StoredPreviewReason {
    fn from(reason: OpticalReason) -> Self {
        Self::Known(PreviewReason::Optical(reason))
    }
}

/// Why a direct request of a drive, for its disc's navigation data or its
/// titles, gave no answer: Scryer or the worker did not take it, or its
/// pass ended without one. Its wire form is the refusal code;
/// [`DriveRequestError::code`] and [`DriveRequestError::parse`] are the one
/// conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DriveRequestError {
    /// The worker has no such drive: `OPTICAL_DRIVE_NOT_FOUND`.
    DriveNotFound,
    /// Another job has the drive, or it is not free again yet:
    /// `OPTICAL_DRIVE_BUSY`.
    DriveBusy,
    /// The worker may not open the drive: `OPTICAL_DRIVE_PERMISSION_DENIED`.
    DrivePermissionDenied,
    /// The worker cannot read chosen titles alone:
    /// `OPTICAL_TITLES_MODE_UNAVAILABLE`.
    TitlesModeUnavailable,
    /// The uploaded data failed its check: `OPTICAL_UPLOAD_VERIFICATION_FAILED`.
    UploadVerificationFailed,
    /// The drive refused to read the navigation files because of the disc's
    /// copy protection: `OPTICAL_DISC_COPY_PROTECTED`.
    DiscCopyProtected,
    /// How the request's pass ended, or would have on this disc.
    Pass(PassReason),
}

impl DriveRequestError {
    /// The reasons that are not a pass's.
    const OWN: [Self; 6] = [
        Self::DriveNotFound,
        Self::DriveBusy,
        Self::DrivePermissionDenied,
        Self::TitlesModeUnavailable,
        Self::UploadVerificationFailed,
        Self::DiscCopyProtected,
    ];

    /// The area's reason.
    pub const fn reason(self) -> OpticalReason {
        match self {
            Self::DriveNotFound => OpticalReason::DriveNotFound,
            Self::DriveBusy => OpticalReason::DriveBusy,
            Self::DrivePermissionDenied => OpticalReason::DrivePermissionDenied,
            Self::TitlesModeUnavailable => OpticalReason::TitlesModeUnavailable,
            Self::UploadVerificationFailed => OpticalReason::UploadVerificationFailed,
            Self::DiscCopyProtected => OpticalReason::DiscCopyProtected,
            Self::Pass(reason) => reason.reason(),
        }
    }

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        self.reason().code()
    }

    /// The request error one of the area's reasons is; `None` for a reason
    /// no direct request ends with.
    pub fn from_reason(reason: OpticalReason) -> Option<Self> {
        Self::OWN
            .into_iter()
            .find(|own| own.reason() == reason)
            .or_else(|| PassReason::from_reason(reason).map(Self::Pass))
    }

    /// The reason a refusal code names; `None` for a code no direct
    /// request ends with.
    pub fn parse(code: &str) -> Option<Self> {
        OpticalReason::parse(code).and_then(Self::from_reason)
    }

    /// Whether the request says nothing about the disc, as its drive or
    /// worker was not free for it or went away: it may be asked again.
    pub fn is_busy(self) -> bool {
        match self {
            Self::DriveBusy => true,
            Self::DriveNotFound
            | Self::DrivePermissionDenied
            | Self::TitlesModeUnavailable
            | Self::UploadVerificationFailed
            | Self::DiscCopyProtected => false,
            Self::Pass(reason) => match reason {
                PassReason::WorkerBusy | PassReason::WorkerDisconnected => true,
                PassReason::DiscRemoved
                | PassReason::DiscChanged
                | PassReason::DiscUnreadable
                | PassReason::NavigationTooLarge
                | PassReason::ReaderUnavailable
                | PassReason::ReaderKeysMissing
                | PassReason::ReaderRegistrationRequired
                | PassReason::ReaderCannotOpen
                | PassReason::ReaderFailed
                | PassReason::DriveReadError
                | PassReason::ReadHashMismatch
                | PassReason::ReaderAuthRefused
                | PassReason::ReaderDriveUnresolved
                | PassReason::TitleNotMapped
                | PassReason::TitleTooLarge
                | PassReason::WorkerScratchInsufficient
                | PassReason::UploadFailed
                | PassReason::ReaderStalled
                | PassReason::WorkerFailed
                | PassReason::WorkerRefused
                | PassReason::WorkerFfmpegUnsupported
                | PassReason::ReadIncomplete => false,
            },
        }
    }
}

impl From<PassReason> for DriveRequestError {
    fn from(reason: PassReason) -> Self {
        Self::Pass(reason)
    }
}

/// Why a request for a disc's navigation data gave none, with what the worker
/// said of the pass when it ran one and reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedNavigation {
    pub error: DriveRequestError,
    pub report: Option<Box<OpticalReadReport>>,
}

impl From<DriveRequestError> for FailedNavigation {
    fn from(error: DriveRequestError) -> Self {
        Self {
            error,
            report: None,
        }
    }
}

impl From<PassReason> for FailedNavigation {
    fn from(reason: PassReason) -> Self {
        DriveRequestError::from(reason).into()
    }
}

impl From<CopyLost> for OpticalReason {
    fn from(lost: CopyLost) -> Self {
        lost.reason()
    }
}

impl From<PassReason> for OpticalReason {
    fn from(reason: PassReason) -> Self {
        reason.reason()
    }
}

impl From<DriveRequestError> for OpticalReason {
    fn from(error: DriveRequestError) -> Self {
        error.reason()
    }
}

/// A successful pass has no refusal. A transport failure alone does not
/// imply that the contents failed digest verification.
pub fn pass_reason(end: PassEnd) -> Option<OpticalReason> {
    PassReason::of(end).map(PassReason::reason)
}

impl ReasonCode for OpticalPieceReason {
    fn code(self) -> &'static str {
        self.as_str()
    }

    fn parse(code: &str) -> Option<Self> {
        Self::parse(code)
    }
}

impl ReasonCode for OpticalTitleReason {
    fn code(self) -> &'static str {
        self.as_str()
    }

    fn parse(code: &str) -> Option<Self> {
        Self::parse(code)
    }
}

crate::reason_codes! {
    /// The names a stored fact may have: those the optical codes carry.
    pub enum OpticalFactKey {
        /// The drive, as `worker:drive`.
        DriveId => "driveId",
        /// The worker.
        WorkerId => "workerId",
        /// The disc's files a reason is about.
        Files => "files",
        /// The disc's type.
        DiscType => "discType",
        /// How many bytes.
        Bytes => "bytes",
        /// How many of the disc's sectors that a title plays are bad.
        BadSectors => "badSectors",
        /// The disc's file with the first bad sector.
        FirstBadFile => "firstBadFile",
        /// The first bad sector, counted from the start of its file.
        FirstBadSector => "firstBadSector",
        /// The disc reader.
        Reader => "reader",
        /// The free space needed.
        RequiredBytes => "requiredBytes",
        /// The free space there is.
        AvailableBytes => "availableBytes",
        /// The disc titles a reason is about.
        TitleIds => "titleIds",
        /// The episodes a reason is about.
        EpisodeIds => "episodeIds",
        /// The transcode profile no worker can run, by its name.
        TranscodeProfile => "transcodeProfile",
        /// The video format it asks for.
        VideoFormat => "videoFormat",
    }
}

impl crate::reason_codes::ReasonCode for scryer_domain::OpticalEjectCode {
    fn code(self) -> &'static str {
        self.as_str()
    }

    fn parse(code: &str) -> Option<Self> {
        Self::parse(code)
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    /// Every reason has its own stable code, prefixed for the area, and the
    /// code reads back as it.
    #[test]
    fn distinct_stable_optical_reasons() {
        let mut seen = std::collections::HashSet::new();
        for reason in OpticalReason::ALL {
            let code = reason.code();
            assert!(code.starts_with("OPTICAL_") && seen.insert(code), "{code}");
            assert!(
                code.bytes()
                    .all(|c| c.is_ascii_uppercase() || c == b'_' || c.is_ascii_digit())
            );
            assert_eq!(OpticalReason::parse(code), Some(*reason));
        }
        assert_eq!(OpticalReason::parse("OPTICAL_FROM_A_NEWER_BUILD"), None);
        assert_eq!(
            FILE_HOLD_REASONS.map(OpticalReason::code),
            [
                "OPTICAL_DISC_UNREADABLE",
                "OPTICAL_READ_UNVOUCHED",
                "OPTICAL_READS_DISAGREE",
                "OPTICAL_READ_NOT_DESCRAMBLED",
                "OPTICAL_READ_INCOMPLETE_TITLE",
            ]
        );
        for lost in CopyLost::ALL {
            assert_eq!(CopyLost::parse(lost.code()), Some(lost));
        }
        assert_eq!(CopyLost::of(OpticalReason::DiscChanged), None);
        assert_eq!(pass_reason(PassEnd::PassDone), None);
        assert_eq!(
            pass_reason(PassEnd::PassDiscChanged),
            Some(OpticalReason::DiscChanged)
        );
        assert_eq!(
            pass_reason(PassEnd::PassDiscRemoved),
            Some(OpticalReason::DiscRemoved)
        );
        assert_eq!(
            pass_reason(PassEnd::PassReaderCannotOpen),
            Some(OpticalReason::ReaderCannotOpen)
        );
        assert_eq!(
            pass_reason(PassEnd::PassReaderReadError),
            Some(OpticalReason::DriveReadError)
        );
        assert_eq!(
            pass_reason(PassEnd::PassReaderHashMismatch),
            Some(OpticalReason::ReadHashMismatch)
        );
    }

    /// Every pass end maps to one reason, a refused authentication to its
    /// own, and the reasons convert to their codes and back.
    #[test]
    fn every_pass_end_has_its_reason_and_fallback() {
        use PassReason as R;
        let expected = [
            (PassEnd::PassDone, None, false),
            (PassEnd::PassRefused, Some(R::WorkerRefused), false),
            (PassEnd::PassFfmpegFailed, Some(R::ReadIncomplete), false),
            (PassEnd::PassStalled, Some(R::ReaderStalled), false),
            (PassEnd::PassUploadFailed, Some(R::UploadFailed), false),
            (PassEnd::PassWorkerError, Some(R::WorkerFailed), false),
            (PassEnd::PassSourceFailed, Some(R::ReadIncomplete), false),
            (
                PassEnd::PassScratchLow,
                Some(R::WorkerScratchInsufficient),
                false,
            ),
            (PassEnd::PassCancelled, Some(R::ReadIncomplete), false),
            (PassEnd::PassWorkerPanicked, Some(R::WorkerFailed), false),
            (PassEnd::PassNotHeld, Some(R::WorkerBusy), false),
            (PassEnd::PassStopTimedOut, Some(R::WorkerFailed), false),
            (PassEnd::PassDiscChanged, Some(R::DiscChanged), false),
            (PassEnd::PassDiscRemoved, Some(R::DiscRemoved), false),
            (PassEnd::PassDiscUnreadable, Some(R::DiscUnreadable), false),
            (
                PassEnd::PassDiscTooLarge,
                Some(R::NavigationTooLarge),
                false,
            ),
            (
                PassEnd::PassReaderUnavailable,
                Some(R::ReaderUnavailable),
                true,
            ),
            (
                PassEnd::PassReaderKeysMissing,
                Some(R::ReaderKeysMissing),
                true,
            ),
            (
                PassEnd::PassReaderRegistrationRequired,
                Some(R::ReaderRegistrationRequired),
                true,
            ),
            (
                PassEnd::PassReaderCannotOpen,
                Some(R::ReaderCannotOpen),
                true,
            ),
            (PassEnd::PassReaderFailed, Some(R::ReaderFailed), true),
            (PassEnd::PassReaderReadError, Some(R::DriveReadError), false),
            (
                PassEnd::PassReaderHashMismatch,
                Some(R::ReadHashMismatch),
                false,
            ),
            (
                PassEnd::PassReaderAuthRefused,
                Some(R::ReaderAuthRefused),
                true,
            ),
            (
                PassEnd::PassFieldScanTimedOut,
                Some(R::ReadIncomplete),
                false,
            ),
            (
                PassEnd::PassMenuTextTimedOut,
                Some(R::ReadIncomplete),
                false,
            ),
            (
                PassEnd::PassReaderDriveUnresolved,
                Some(R::ReaderDriveUnresolved),
                true,
            ),
            (PassEnd::PassTitleNotMapped, Some(R::TitleNotMapped), false),
            (PassEnd::PassTitleTooLarge, Some(R::TitleTooLarge), false),
            (PassEnd::PassKeptGone, Some(R::ReadIncomplete), false),
            (PassEnd::PassKeptDamaged, Some(R::ReadIncomplete), false),
            (PassEnd::PassTitleChanged, Some(R::ReadIncomplete), false),
            (PassEnd::PassTitleNoRoom, Some(R::ReadIncomplete), false),
            (PassEnd::PassTitleJoinFailed, Some(R::ReadIncomplete), false),
            (PassEnd::PassAudioPhase, Some(R::ReadIncomplete), false),
            (PassEnd::Unknown, Some(R::ReadIncomplete), false),
        ];
        assert_eq!(expected.len(), PassEnd::ALL.len(), "every end is listed");
        for (end, reason, falls_back) in expected {
            assert!(PassEnd::ALL.contains(&end), "{end:?}");
            assert_eq!(PassReason::of(end), reason, "{end:?}");
            assert_eq!(
                reason.is_some_and(PassReason::lets_next_reader_try),
                falls_back,
                "{end:?}"
            );
        }
        assert_eq!(
            pass_reason(PassEnd::PassReaderAuthRefused),
            Some(OpticalReason::ReaderAuthRefused)
        );
        for reason in PassReason::ALL {
            assert_eq!(PassReason::parse(reason.code()), Some(reason));
        }
        assert_eq!(
            PassReason::parse(OpticalReason::SelectionLocked.code()),
            None
        );
    }

    /// A disc or menu pass its worker refused because of its ffmpeg says so;
    /// any other guard, and that guard with any other end, does not.
    #[test]
    fn a_pass_refused_for_the_ffmpeg_build_says_so() {
        let build = Some(scryer_transcode_command::codes::FFMPEG_BUILD);
        for (end, guard, reason) in [
            (
                PassEnd::PassRefused,
                build,
                Some(PassReason::WorkerFfmpegUnsupported),
            ),
            (PassEnd::PassRefused, None, Some(PassReason::WorkerRefused)),
            (
                PassEnd::PassRefused,
                Some("GUARD_OF_A_NEWER_WORKER"),
                Some(PassReason::WorkerRefused),
            ),
            (
                PassEnd::PassDiscRemoved,
                build,
                Some(PassReason::DiscRemoved),
            ),
            (PassEnd::PassDone, build, None),
        ] {
            assert_eq!(PassReason::of_report(end, guard), reason, "{end:?}");
        }
        assert_eq!(
            preview_guard_reason(scryer_transcode_command::codes::FFMPEG_BUILD),
            OpticalReason::WorkerFfmpegUnsupported.into()
        );
        assert_eq!(
            preview_guard_reason("GUARD_OF_A_NEWER_WORKER").code(),
            "GUARD_OF_A_NEWER_WORKER"
        );
    }

    /// Each reason of a direct request has one code and one spelling, and
    /// only a drive or worker that was not free is worth asking again.
    #[test]
    fn a_drive_requests_reasons_convert_and_say_when_to_ask_again() {
        let reasons = || {
            DriveRequestError::OWN
                .into_iter()
                .chain(PassReason::ALL.map(DriveRequestError::Pass))
        };
        let mut seen = std::collections::HashSet::new();
        for reason in reasons() {
            assert!(seen.insert(reason.code()), "{reason:?}");
            assert_eq!(DriveRequestError::parse(reason.code()), Some(reason));
        }
        assert_eq!(
            DriveRequestError::parse(OpticalReason::SelectionLocked.code()),
            None
        );
        assert_eq!(
            reasons()
                .filter(|reason| reason.is_busy())
                .collect::<Vec<_>>(),
            [
                DriveRequestError::DriveBusy,
                PassReason::WorkerDisconnected.into(),
                PassReason::WorkerBusy.into(),
            ]
        );
    }
}
