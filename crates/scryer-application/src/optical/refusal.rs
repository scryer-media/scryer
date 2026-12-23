//! Stable reasons for optical import refusals.
use scryer_domain::OpticalReadFailure;
use scryer_transcode_link::messages::PassEnd;

/// Optical imports are disabled.
pub const DISABLED: &str = "OPTICAL_DISABLED";
/// No connected worker offers this drive.
pub const DRIVE_NOT_FOUND: &str = "OPTICAL_DRIVE_NOT_FOUND";
/// Another job holds this drive.
pub const DRIVE_BUSY: &str = "OPTICAL_DRIVE_BUSY";
/// The worker cannot access the device nodes.
pub const DRIVE_PERMISSION_DENIED: &str = "OPTICAL_DRIVE_PERMISSION_DENIED";
/// The generation or fingerprint changed.
pub const DISC_CHANGED: &str = "OPTICAL_DISC_CHANGED";
/// The drive no longer contains the disc.
pub const DISC_REMOVED: &str = "OPTICAL_DISC_REMOVED";
/// The worker could not read the navigation files.
pub const DISC_UNREADABLE: &str = "OPTICAL_DISC_UNREADABLE";
/// The disc is not a supported format.
pub const DISC_FORMAT_UNSUPPORTED: &str = "OPTICAL_DISC_FORMAT_UNSUPPORTED";
/// The navigation frame exceeds a size or count limit.
pub const NAVIGATION_TOO_LARGE: &str = "OPTICAL_NAVIGATION_TOO_LARGE";
/// The requested reader is unavailable.
pub const READER_UNAVAILABLE: &str = "OPTICAL_READER_UNAVAILABLE";
/// The reader reported missing keys.
pub const READER_KEYS_MISSING: &str = "OPTICAL_READER_KEYS_MISSING";
/// The selected reader needs registration.
pub const READER_REGISTRATION_REQUIRED: &str = "OPTICAL_READER_REGISTRATION_REQUIRED";
/// The reader could not open the disc.
pub const READER_CANNOT_OPEN: &str = "OPTICAL_READER_CANNOT_OPEN";
/// The reader ended with a failure.
pub const READER_FAILED: &str = "OPTICAL_READER_FAILED";
/// The drive could not read part of the disc: a scratch, dirt or a drive
/// fault. Another reader is not tried; the read may be started again,
/// after cleaning the disc.
pub const DRIVE_READ_ERROR: &str = "OPTICAL_DRIVE_READ_ERROR";
/// The reader found that what it read does not match the disc's own
/// hashes. The read may be started again.
pub const READ_HASH_MISMATCH: &str = "OPTICAL_READ_HASH_MISMATCH";
/// The drive refused the reader the disc's volume id, and no other
/// reader was left to try. The read may be started again.
pub const READER_AUTH_REFUSED: &str = "OPTICAL_READER_AUTH_REFUSED";
/// MakeMKV did not list the drive exactly once, so it could not be told
/// which drive to read; nothing was read. The read may be started again.
pub const READER_DRIVE_UNRESOLVED: &str = "OPTICAL_READER_DRIVE_UNRESOLVED";
/// MakeMKV offers no single title of its own that is the disc title, so
/// reading only chosen titles cannot deliver it.
pub const TITLE_NOT_MAPPED: &str = "OPTICAL_TITLE_NOT_MAPPED";
/// A title MakeMKV read is larger than the space set aside for it, so it
/// was not sent.
pub const TITLE_TOO_LARGE: &str = "OPTICAL_TITLE_TOO_LARGE";
/// The worker lacks scratch space for this disc.
pub const WORKER_SCRATCH_INSUFFICIENT: &str = "OPTICAL_WORKER_SCRATCH_INSUFFICIENT";
/// The core lacks scratch space for this import.
pub const SCRATCH_INSUFFICIENT: &str = "OPTICAL_SCRATCH_INSUFFICIENT";
/// The drive worker disconnected before the operation finished.
pub const WORKER_DISCONNECTED: &str = "OPTICAL_WORKER_DISCONNECTED";
/// The drive's worker stayed connected but did not finish reading the
/// navigation files in time.
pub const NAVIGATION_TIMED_OUT: &str = "OPTICAL_NAVIGATION_TIMED_OUT";
/// One or more required files are missing.
pub const READ_INCOMPLETE: &str = "OPTICAL_READ_INCOMPLETE";
/// An uploaded file failed verification.
pub const UPLOAD_VERIFICATION_FAILED: &str = "OPTICAL_UPLOAD_VERIFICATION_FAILED";
/// The selected titles no longer match the disc.
pub const SELECTION_STALE: &str = "OPTICAL_SELECTION_STALE";
/// The stored selection exceeds its size limit.
pub const SELECTION_TOO_LARGE: &str = "OPTICAL_SELECTION_TOO_LARGE";
/// The retained copy has expired.
pub const COPY_EXPIRED: &str = "OPTICAL_COPY_EXPIRED";
/// No worker can render this preview.
pub const PREVIEW_UNAVAILABLE: &str = "OPTICAL_PREVIEW_UNAVAILABLE";
/// The requested preview exceeds its bounds.
pub const PREVIEW_LIMIT: &str = "OPTICAL_PREVIEW_LIMIT";
/// A device or executable path setting exceeds its bounds or contains invalid characters.
pub const SETTING_INVALID: &str = "OPTICAL_SETTING_INVALID";
/// No open optical import has this id.
pub const IMPORT_NOT_FOUND: &str = "OPTICAL_IMPORT_NOT_FOUND";
/// The import is not inspected yet, or its read cannot start now.
pub const IMPORT_NOT_READY: &str = "OPTICAL_IMPORT_NOT_READY";
/// Scryer reads no disc on this worker: an administrator turned it off.
pub const WORKER_DISABLED: &str = "OPTICAL_WORKER_DISABLED";
/// The import completed, expired or was cancelled; it cannot be cancelled
/// or changed, and nothing more is drawn or previewed in its folder.
pub const IMPORT_ENDED: &str = "OPTICAL_IMPORT_ENDED";
/// A page cursor that no listing gave.
pub const CURSOR_INVALID: &str = "OPTICAL_CURSOR_INVALID";
/// The worker could not open the drive's tray, for a reason it did not
/// name with an optical code.
pub const EJECT_FAILED: &str = "OPTICAL_EJECT_FAILED";
/// A key file larger than Scryer keeps.
pub const KEY_FILE_TOO_LARGE: &str = "OPTICAL_KEY_FILE_TOO_LARGE";
/// A key file with no bytes.
pub const KEY_FILE_EMPTY: &str = "OPTICAL_KEY_FILE_EMPTY";
/// Scryer already keeps as many key files as it may.
pub const KEY_FILE_LIMIT: &str = "OPTICAL_KEY_FILE_LIMIT";
/// No key file has this id.
pub const KEY_FILE_NOT_FOUND: &str = "OPTICAL_KEY_FILE_NOT_FOUND";
/// A key file name that is not a plain file name.
pub const KEY_FILE_NAME_INVALID: &str = "OPTICAL_KEY_FILE_NAME_INVALID";
/// Another key file is being uploaded; try again once it has finished.
pub const KEY_FILE_UPLOAD_BUSY: &str = "OPTICAL_KEY_FILE_UPLOAD_BUSY";
/// A chosen title already runs or was placed: the selection stays as it
/// is.
pub const SELECTION_LOCKED: &str = "OPTICAL_SELECTION_LOCKED";
/// A selection names no title, a title twice, more titles or episodes than
/// one import places, or a title the disc does not have.
pub const SELECTION_INVALID: &str = "OPTICAL_SELECTION_INVALID";
/// A chosen title of a series disc names no episode.
pub const EPISODES_REQUIRED: &str = "OPTICAL_EPISODES_REQUIRED";
/// An episode is assigned to two chosen titles of the disc.
pub const EPISODE_CHOSEN_TWICE: &str = "OPTICAL_EPISODE_CHOSEN_TWICE";
/// An assigned episode is not one of the library title's.
pub const EPISODE_NOT_IN_TITLE: &str = "OPTICAL_EPISODE_NOT_IN_TITLE";
/// One chosen title's episodes are in different seasons.
pub const EPISODE_SEASONS_MIXED: &str = "OPTICAL_EPISODE_SEASONS_MIXED";
/// A chosen title plays two or more other chosen titles one after another.
pub const TITLE_PLAY_ALL: &str = "OPTICAL_TITLE_PLAY_ALL";
/// Two chosen titles play the same clips.
pub const TITLE_DUPLICATE: &str = "OPTICAL_TITLE_DUPLICATE";
/// A chosen title is one whose contents the disc reader could not
/// describe, so Scryer cannot copy it.
pub const TITLE_UNSUPPORTED: &str = "OPTICAL_TITLE_UNSUPPORTED";
/// The title, or every title, has not ended without a file: nothing to try
/// again.
pub const TITLE_NOT_RETRYABLE: &str = "OPTICAL_TITLE_NOT_RETRYABLE";
/// The library title was deleted before the disc title was placed.
pub const TITLE_DELETED: &str = "OPTICAL_TITLE_DELETED";
/// The optical import was cancelled before the disc title was placed.
pub const IMPORT_CANCELLED: &str = "OPTICAL_IMPORT_CANCELLED";
/// The quality profile copies no disc title: it has no transcode policy.
pub const NO_TRANSCODE_POLICY: &str = "OPTICAL_NO_TRANSCODE_POLICY";
/// The reader cannot read this disc: MakeMKV reads no DVD.
pub const READER_UNSUITED: &str = "OPTICAL_READER_UNSUITED";
/// The import's menu has no picture of that page, button and state.
pub const MENU_PICTURE_NOT_FOUND: &str = "OPTICAL_MENU_PICTURE_NOT_FOUND";
/// The import has no preview of that number, or it has not arrived.
pub const PREVIEW_NOT_FOUND: &str = "OPTICAL_PREVIEW_NOT_FOUND";
/// The preview was not done by its deadline.
pub const PREVIEW_TIMED_OUT: &str = "OPTICAL_PREVIEW_TIMED_OUT";
/// The menu was not drawn by its deadline.
pub const MENU_TIMED_OUT: &str = "OPTICAL_MENU_TIMED_OUT";
/// A preview file ticket Scryer does not hold, or one for another file.
pub const PREVIEW_TICKET_INVALID: &str = "OPTICAL_PREVIEW_TICKET_INVALID";
/// A preview file ticket that lapsed: ask for a new one.
pub const PREVIEW_TICKET_EXPIRED: &str = "OPTICAL_PREVIEW_TICKET_EXPIRED";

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

pub const ALL: &[&str] = &[
    DISABLED,
    DRIVE_NOT_FOUND,
    DRIVE_BUSY,
    DRIVE_PERMISSION_DENIED,
    DISC_CHANGED,
    DISC_REMOVED,
    DISC_UNREADABLE,
    DISC_FORMAT_UNSUPPORTED,
    NAVIGATION_TOO_LARGE,
    READER_UNAVAILABLE,
    READER_KEYS_MISSING,
    READER_REGISTRATION_REQUIRED,
    READER_CANNOT_OPEN,
    READER_FAILED,
    WORKER_SCRATCH_INSUFFICIENT,
    SCRATCH_INSUFFICIENT,
    WORKER_DISCONNECTED,
    NAVIGATION_TIMED_OUT,
    READ_INCOMPLETE,
    UPLOAD_VERIFICATION_FAILED,
    SELECTION_STALE,
    SELECTION_TOO_LARGE,
    COPY_EXPIRED,
    PREVIEW_UNAVAILABLE,
    PREVIEW_LIMIT,
    SETTING_INVALID,
    IMPORT_NOT_FOUND,
    IMPORT_NOT_READY,
    WORKER_DISABLED,
    IMPORT_ENDED,
    CURSOR_INVALID,
    EJECT_FAILED,
    KEY_FILE_TOO_LARGE,
    KEY_FILE_EMPTY,
    KEY_FILE_LIMIT,
    KEY_FILE_NOT_FOUND,
    KEY_FILE_NAME_INVALID,
    KEY_FILE_UPLOAD_BUSY,
    SELECTION_LOCKED,
    SELECTION_INVALID,
    EPISODES_REQUIRED,
    EPISODE_CHOSEN_TWICE,
    EPISODE_NOT_IN_TITLE,
    EPISODE_SEASONS_MIXED,
    TITLE_PLAY_ALL,
    TITLE_DUPLICATE,
    TITLE_UNSUPPORTED,
    TITLE_NOT_RETRYABLE,
    ReadReason::NotAcceptable.code(),
    ReadReason::AnotherDisc.code(),
    ReadReason::WorkerBusy.code(),
    ReadReason::TitlesModeUnavailable.code(),
    ReadReason::TitleScanRequired.code(),
    ReadReason::TitleScanTimedOut.code(),
    ReadReason::TitleNotOffered.code(),
    ReadReason::ReadsDisagree.code(),
    ReadReason::Unvouched.code(),
    ImportReason::ExistingFilesUnanswered.code(),
    ImportReason::ExistingFileKept.code(),
    ImportReason::DolbyVisionLost.code(),
    ImportReason::ProfileNotEncodable.code(),
    ImportReason::TitleFailed.code(),
    PassReason::UploadFailed.code(),
    PassReason::ReaderStalled.code(),
    PassReason::WorkerFailed.code(),
    PassReason::WorkerRefused.code(),
    Refusal::MakemkvKeyInvalid.code(),
    NO_TRANSCODE_POLICY,
    READER_UNSUITED,
    TITLE_DELETED,
    IMPORT_CANCELLED,
    DRIVE_READ_ERROR,
    READ_HASH_MISMATCH,
    READER_AUTH_REFUSED,
    READER_DRIVE_UNRESOLVED,
    TITLE_NOT_MAPPED,
    TITLE_TOO_LARGE,
    MENU_PICTURE_NOT_FOUND,
    PREVIEW_NOT_FOUND,
    PREVIEW_TIMED_OUT,
    MENU_TIMED_OUT,
    PREVIEW_TICKET_INVALID,
    PREVIEW_TICKET_EXPIRED,
    PreviewReason::CannotBeRemade.code(),
    CopyLost::Gone.code(),
    CopyLost::Damaged.code(),
];

/// The codes a title is held with for the files it plays, named in
/// [`FILES_FACT`]: its read reported damage in them, cannot vouch for them,
/// or got different bytes of them at two attempts. The operator may accept
/// the read for such a title.
pub const FILE_HOLD_CODES: [&str; 3] = [
    DISC_UNREADABLE,
    ReadReason::Unvouched.code(),
    ReadReason::ReadsDisagree.code(),
];

/// Why a kept preview that browsers cannot draw is not made again. Its wire
/// form is the refusal code; [`PreviewReason::code`] and
/// [`PreviewReason::parse`] are the one conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PreviewReason {
    /// Scryer no longer keeps the disc's copy the preview is made from:
    /// `OPTICAL_PREVIEW_CANNOT_BE_REMADE`.
    CannotBeRemade,
}

impl PreviewReason {
    pub const ALL: [Self; 1] = [Self::CannotBeRemade];

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::CannotBeRemade => "OPTICAL_PREVIEW_CANNOT_BE_REMADE",
        }
    }

    /// The reason a code names; `None` for any other code.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }
}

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

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Gone => "OPTICAL_WORKER_COPY_GONE",
            Self::Damaged => "OPTICAL_WORKER_COPY_DAMAGED",
        }
    }

    /// The reason a code names; `None` for any other code.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }
}

/// Why a disc's read is not settled as asked, or waits. Its wire form is
/// the refusal code; [`ReadReason::code`] and [`ReadReason::parse`] are the
/// one conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReadReason {
    /// No chosen title, or not that one, is held for a file its read could
    /// not read whole: there is no read to accept.
    NotAcceptable,
    /// A read waits for its disc, and the disc in its drive is another one.
    AnotherDisc,
    /// The worker stayed connected but kept refusing the read, or a
    /// preview, as busy with another job, more often than Scryer asks.
    WorkerBusy,
    /// The drive's worker has no MakeMKV that reads chosen titles alone.
    TitlesModeUnavailable,
    /// MakeMKV has not listed the disc's titles yet, which a read of chosen
    /// titles needs.
    TitleScanRequired,
    /// Listing the disc's titles took longer than Scryer waits.
    TitleScanTimedOut,
    /// MakeMKV cannot deliver a title that was chosen for a read of chosen
    /// titles.
    TitleNotOffered,
    /// A chosen title plays a file two attempts at the read got different
    /// bytes of; it is held until the operator accepts the read for it.
    ReadsDisagree,
    /// The title's files were read by a reader that reported nothing wrong
    /// with them and cannot vouch for them.
    Unvouched,
}

impl ReadReason {
    pub const ALL: [Self; 9] = [
        Self::NotAcceptable,
        Self::AnotherDisc,
        Self::WorkerBusy,
        Self::TitlesModeUnavailable,
        Self::TitleScanRequired,
        Self::TitleScanTimedOut,
        Self::TitleNotOffered,
        Self::ReadsDisagree,
        Self::Unvouched,
    ];

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotAcceptable => "OPTICAL_READ_NOT_ACCEPTABLE",
            Self::AnotherDisc => "OPTICAL_ANOTHER_DISC_IN_DRIVE",
            Self::WorkerBusy => "OPTICAL_WORKER_BUSY",
            Self::TitlesModeUnavailable => "OPTICAL_TITLES_MODE_UNAVAILABLE",
            Self::TitleScanRequired => "OPTICAL_TITLE_SCAN_REQUIRED",
            Self::TitleScanTimedOut => "OPTICAL_TITLE_SCAN_TIMED_OUT",
            Self::TitleNotOffered => "OPTICAL_TITLE_NOT_OFFERED",
            Self::ReadsDisagree => "OPTICAL_READS_DISAGREE",
            Self::Unvouched => "OPTICAL_READ_UNVOUCHED",
        }
    }

    /// The reason a code names; `None` for any other code.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }
}

/// Why an import is not started as it was answered, or one of its titles
/// is not placed. Its wire form is the refusal code; [`ImportReason::code`]
/// and [`ImportReason::parse`] are the one conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImportReason {
    /// A chosen episode or film has a file already, and nobody said whether
    /// it is replaced.
    ExistingFilesUnanswered,
    /// The title is held: its episode or film has a file already, and the
    /// operator chose to keep it.
    ExistingFileKept,
    /// The quality profile would lose the Dolby Vision of a chosen title.
    DolbyVisionLost,
    /// No connected worker can encode what the quality profile asks for.
    ProfileNotEncodable,
    /// The title's copy failed, and nothing more is known of why.
    TitleFailed,
}

impl ImportReason {
    pub const ALL: [Self; 5] = [
        Self::ExistingFilesUnanswered,
        Self::ExistingFileKept,
        Self::DolbyVisionLost,
        Self::ProfileNotEncodable,
        Self::TitleFailed,
    ];

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::ExistingFilesUnanswered => "OPTICAL_EXISTING_FILES_UNANSWERED",
            Self::ExistingFileKept => "OPTICAL_EXISTING_FILE_KEPT",
            Self::DolbyVisionLost => "OPTICAL_DOLBY_VISION_LOST",
            Self::ProfileNotEncodable => "OPTICAL_PROFILE_NOT_ENCODABLE",
            Self::TitleFailed => "OPTICAL_TITLE_FAILED",
        }
    }

    /// The reason a code names; `None` for any other code.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }
}

/// Why Scryer refused something of the optical settings. Its wire form is
/// the refusal code; [`Refusal::code`] and [`Refusal::parse`] are the one
/// conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// What was entered cannot be a MakeMKV registration key:
    /// `OPTICAL_MAKEMKV_KEY_INVALID`.
    MakemkvKeyInvalid,
}

impl Refusal {
    pub const ALL: [Self; 1] = [Self::MakemkvKeyInvalid];

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::MakemkvKeyInvalid => "OPTICAL_MAKEMKV_KEY_INVALID",
        }
    }

    /// The refusal a code names, or `None` for any other code.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|refusal| refusal.code() == code)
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
    /// The pass ended before it was done with nothing more to say of it: it
    /// was cancelled, ended as only a transcode does, or ended in a way this
    /// build does not know. `OPTICAL_READ_INCOMPLETE`.
    ReadIncomplete,
}

impl PassReason {
    pub const ALL: [Self; 23] = [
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
        Self::ReadIncomplete,
    ];

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::DiscRemoved => DISC_REMOVED,
            Self::DiscChanged => DISC_CHANGED,
            Self::DiscUnreadable => DISC_UNREADABLE,
            Self::NavigationTooLarge => NAVIGATION_TOO_LARGE,
            Self::ReaderUnavailable => READER_UNAVAILABLE,
            Self::ReaderKeysMissing => READER_KEYS_MISSING,
            Self::ReaderRegistrationRequired => READER_REGISTRATION_REQUIRED,
            Self::ReaderCannotOpen => READER_CANNOT_OPEN,
            Self::ReaderFailed => READER_FAILED,
            Self::DriveReadError => DRIVE_READ_ERROR,
            Self::ReadHashMismatch => READ_HASH_MISMATCH,
            Self::ReaderAuthRefused => READER_AUTH_REFUSED,
            Self::ReaderDriveUnresolved => READER_DRIVE_UNRESOLVED,
            Self::TitleNotMapped => TITLE_NOT_MAPPED,
            Self::TitleTooLarge => TITLE_TOO_LARGE,
            Self::WorkerDisconnected => WORKER_DISCONNECTED,
            Self::WorkerBusy => ReadReason::WorkerBusy.code(),
            Self::WorkerScratchInsufficient => WORKER_SCRATCH_INSUFFICIENT,
            Self::UploadFailed => "OPTICAL_READ_UPLOAD_FAILED",
            Self::ReaderStalled => "OPTICAL_READER_STALLED",
            Self::WorkerFailed => "OPTICAL_WORKER_FAILED",
            Self::WorkerRefused => "OPTICAL_WORKER_REFUSED",
            Self::ReadIncomplete => READ_INCOMPLETE,
        }
    }

    /// The reason a stored refusal code names; `None` for a code that is
    /// not one of a pass's.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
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
            // made of a kept read, or a menu text pass has.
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
            | Self::ReadIncomplete => None,
        }
    }

    /// Whether the next reader of a read's list may try the same disc after
    /// a reader ended this way: a reader that is missing,
    /// lacks keys, cannot open the disc, failed on its own, was refused
    /// authentication by the drive, or could not tell which drive to read. A read error, a hash mismatch, a
    /// damaged, removed or changed disc and a missing registration end the
    /// read instead.
    pub fn lets_next_reader_try(self) -> bool {
        match self {
            Self::ReaderUnavailable
            | Self::ReaderKeysMissing
            | Self::ReaderCannotOpen
            | Self::ReaderFailed
            | Self::ReaderAuthRefused
            | Self::ReaderDriveUnresolved => true,
            Self::DiscRemoved
            | Self::DiscChanged
            | Self::DiscUnreadable
            | Self::NavigationTooLarge
            | Self::ReaderRegistrationRequired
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
            | Self::ReadIncomplete => false,
        }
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
    /// How the request's pass ended, or would have on this disc.
    Pass(PassReason),
}

impl DriveRequestError {
    /// The reasons that are not a pass's.
    const OWN: [Self; 5] = [
        Self::DriveNotFound,
        Self::DriveBusy,
        Self::DrivePermissionDenied,
        Self::TitlesModeUnavailable,
        Self::UploadVerificationFailed,
    ];

    /// The refusal code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::DriveNotFound => DRIVE_NOT_FOUND,
            Self::DriveBusy => DRIVE_BUSY,
            Self::DrivePermissionDenied => DRIVE_PERMISSION_DENIED,
            Self::TitlesModeUnavailable => ReadReason::TitlesModeUnavailable.code(),
            Self::UploadVerificationFailed => UPLOAD_VERIFICATION_FAILED,
            Self::Pass(reason) => reason.code(),
        }
    }

    /// The reason a refusal code names; `None` for a code no direct
    /// request ends with.
    pub fn parse(code: &str) -> Option<Self> {
        Self::OWN
            .into_iter()
            .find(|reason| reason.code() == code)
            .or_else(|| PassReason::parse(code).map(Self::Pass))
    }

    /// Whether the request says nothing about the disc, as its drive or
    /// worker was not free for it or went away: it may be asked again.
    pub fn is_busy(self) -> bool {
        match self {
            Self::DriveBusy => true,
            Self::DriveNotFound
            | Self::DrivePermissionDenied
            | Self::TitlesModeUnavailable
            | Self::UploadVerificationFailed => false,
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

/// A successful pass has no refusal. A transport failure alone does not
/// imply that the contents failed digest verification.
pub fn pass_reason(end: PassEnd) -> Option<&'static str> {
    PassReason::of(end).map(PassReason::code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_stable_optical_reasons() {
        let mut seen = std::collections::HashSet::new();
        for code in ALL {
            assert!(code.starts_with("OPTICAL_") && seen.insert(*code));
            assert!(
                code.bytes()
                    .all(|c| c.is_ascii_uppercase() || c == b'_' || c.is_ascii_digit())
            );
        }
        for reason in ReadReason::ALL {
            assert!(ALL.contains(&reason.code()));
            assert_eq!(ReadReason::parse(reason.code()), Some(reason));
        }
        for reason in ImportReason::ALL {
            assert!(ALL.contains(&reason.code()));
            assert_eq!(ImportReason::parse(reason.code()), Some(reason));
        }
        for refusal in Refusal::ALL {
            assert!(ALL.contains(&refusal.code()));
            assert_eq!(Refusal::parse(refusal.code()), Some(refusal));
        }
        assert_eq!(Refusal::parse(DISABLED), None);
        for reason in PreviewReason::ALL {
            assert!(ALL.contains(&reason.code()));
            assert_eq!(PreviewReason::parse(reason.code()), Some(reason));
        }
        assert_eq!(PreviewReason::parse(PREVIEW_NOT_FOUND), None);
        assert_eq!(pass_reason(PassEnd::PassDone), None);
        assert_eq!(pass_reason(PassEnd::PassDiscChanged), Some(DISC_CHANGED));
        assert_eq!(pass_reason(PassEnd::PassDiscRemoved), Some(DISC_REMOVED));
        assert_eq!(
            pass_reason(PassEnd::PassReaderCannotOpen),
            Some(READER_CANNOT_OPEN)
        );
        assert_eq!(
            pass_reason(PassEnd::PassReaderReadError),
            Some(DRIVE_READ_ERROR)
        );
        assert_eq!(
            pass_reason(PassEnd::PassReaderHashMismatch),
            Some(READ_HASH_MISMATCH)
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
                false,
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
            Some(READER_AUTH_REFUSED)
        );
        for reason in PassReason::ALL {
            assert!(ALL.contains(&reason.code()), "{reason:?}");
            assert_eq!(PassReason::parse(reason.code()), Some(reason));
        }
        assert_eq!(PassReason::parse(SELECTION_LOCKED), None);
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
            assert!(ALL.contains(&reason.code()), "{reason:?}");
            assert!(seen.insert(reason.code()), "{reason:?}");
            assert_eq!(DriveRequestError::parse(reason.code()), Some(reason));
        }
        assert_eq!(DriveRequestError::parse(SELECTION_LOCKED), None);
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
