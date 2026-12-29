//! Why a disc read did not end well, as its worker reports it.
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What kind of cause ended a disc read. Its wire and
/// stored form is its code; [`Self::code`] and [`Self::parse`] are the one
/// conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpticalReadCauseKind {
    /// The drive's check before any reader started failed.
    DriveCheckFailed,
    /// The disc's navigation files could not be read.
    NavigationFailed,
    /// The files the disc's menu is drawn from could not be fetched; when the
    /// worker's scratch folder has no room for them, `expected_bytes` needed
    /// and `actual_bytes` free.
    MenuClipsFailed,
    /// The worker's scratch folder is short of room: `expected_bytes` needed, `actual_bytes` free.
    ScratchRoom,
    /// The worker's scratch folder is short of room to read the disc again
    /// beside what is kept of an earlier attempt: `expected_bytes` needed,
    /// `actual_bytes` free.
    RereadRoom,
    /// The reader's scratch folder could not be cleared or made.
    ScratchFolder,
    /// The reader cannot be used for this disc and was not started.
    ReaderNotStarted,
    /// The reader wrote a line longer than the worker takes.
    ReaderOutputOverlong,
    /// The reader's output is out of its form.
    ReaderOutputGarbled,
    /// The reader gave the message `message`, MakeMKV's own number for it.
    ReaderMessage,
    /// The reader said it failed; `error` is its library's code, when it gave one.
    ReaderError,
    /// The reader exited with `exit_status`.
    ReaderExited,
    /// A signal ended the reader.
    ReaderKilled,
    /// The reader exited well without saying how it ended.
    ReaderNoEnd,
    /// The reader exited well and left no copy the worker can use.
    ReaderNoTree,
    /// The reader's copy is a disc image the worker could not read.
    ImageUnreadable,
    /// The files of the reader's disc image could not be written to the worker's scratch.
    ImageNotUnpacked,
    /// libdvdcss could not open the DVD; `error` is the system's code, when it
    /// gave one.
    DvdNotOpened,
    /// libdvdcss found no key for a part of the DVD's video.
    DvdKeyNotFound,
    /// A sector libdvdcss read is still scrambled.
    DvdStillScrambled,
    /// The key libdvdcss found does not unscramble the DVD's video.
    DvdKeyWrong,
    /// The DVD's file system does not say where all of its video lies.
    DvdNotPlaced,
    /// libdvdcss could not read a sector of the DVD's video; `error` is the
    /// system's code, when it gave one.
    DvdSectorNotRead,
    /// libdvdcss read everything, and the titles' sectors failed their check;
    /// nothing was sent.
    DvdChecksFailed,
    /// Listing the disc's titles ran past its time bound.
    ScanTimedOut,
    /// The list of the disc's titles has too many lines.
    ScanTooLong,
    /// The list of the disc's titles has too many titles or clips, or no count.
    ScanTooMany,
    /// The reader ended well without naming the file in its result.
    FileNotReported,
    /// The reader called the file incomplete.
    FileIncomplete,
    /// The file is not in the reader's copy.
    FileMissing,
    /// Several files of the reader's copy have the file's name in other letter cases.
    FileAmbiguous,
    /// The one file with the file's name is also another listed file's.
    FileShared,
    /// The file is `actual_bytes` long, not `expected_bytes`.
    FileLength,
    /// The file cannot be opened as a regular file.
    FileUnopened,
    /// The reader's copy holds too many entries to look for the file in.
    FolderTooMany,
    /// A folder on the way to the file cannot be listed.
    FolderUnlistable,
    /// A file's upload to Scryer did not complete: `upload_stage` and `upload_fault`.
    UploadFailed,
    /// The file was sent and could not be removed from the worker's scratch.
    FileKept,
    /// Another pass still used what was kept of this read when this one had
    /// waited as long as it may.
    KeptInUse,
    /// Everything was sent, `count` files with damage.
    Damaged,
    /// Everything was sent and no damage was found: the reader cannot confirm
    /// `count` files itself, as MakeMKV confirms none.
    Unvouched,
    /// Two reads of `count` of `of` files got different bytes from the disc.
    ReadsDisagree,
    /// `count` of `of` stretches of the chosen titles' clips were not read.
    RangesNotRead,
    /// The drive's disc is no longer the one being read.
    DiscNotHeld,
    /// `count` of `of` requested titles were not sent.
    TitleNotSent,
    /// The title is no single title of MakeMKV's.
    TitleNotMapped,
    /// MakeMKV estimates the title at `actual_bytes`, past the `expected_bytes` asked for at most.
    TitleEstimateTooLarge,
    /// The title's file is `actual_bytes`, past the `expected_bytes` asked for at most.
    TitleTooLarge,
    /// MakeMKV's list names no file for the title.
    TitleUnnamed,
    /// The reader exited well without writing the title's file.
    TitleNoFile,
    /// A cause this version does not know; the worker's own words say it.
    Unknown,
}

impl OpticalReadCauseKind {
    /// Every one, `Unknown` last.
    pub const ALL: [Self; 51] = [
        Self::DriveCheckFailed,
        Self::NavigationFailed,
        Self::MenuClipsFailed,
        Self::ScratchRoom,
        Self::RereadRoom,
        Self::ScratchFolder,
        Self::ReaderNotStarted,
        Self::ReaderOutputOverlong,
        Self::ReaderOutputGarbled,
        Self::ReaderMessage,
        Self::ReaderError,
        Self::ReaderExited,
        Self::ReaderKilled,
        Self::ReaderNoEnd,
        Self::ReaderNoTree,
        Self::ImageUnreadable,
        Self::ImageNotUnpacked,
        Self::DvdNotOpened,
        Self::DvdKeyNotFound,
        Self::DvdStillScrambled,
        Self::DvdKeyWrong,
        Self::DvdNotPlaced,
        Self::DvdSectorNotRead,
        Self::DvdChecksFailed,
        Self::ScanTimedOut,
        Self::ScanTooLong,
        Self::ScanTooMany,
        Self::FileNotReported,
        Self::FileIncomplete,
        Self::FileMissing,
        Self::FileAmbiguous,
        Self::FileShared,
        Self::FileLength,
        Self::FileUnopened,
        Self::FolderTooMany,
        Self::FolderUnlistable,
        Self::UploadFailed,
        Self::FileKept,
        Self::KeptInUse,
        Self::Damaged,
        Self::Unvouched,
        Self::ReadsDisagree,
        Self::RangesNotRead,
        Self::DiscNotHeld,
        Self::TitleNotSent,
        Self::TitleNotMapped,
        Self::TitleEstimateTooLarge,
        Self::TitleTooLarge,
        Self::TitleUnnamed,
        Self::TitleNoFile,
        Self::Unknown,
    ];

    /// The stable code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::DriveCheckFailed => "READ_DRIVE_CHECK_FAILED",
            Self::NavigationFailed => "READ_NAVIGATION_FAILED",
            Self::MenuClipsFailed => "READ_MENU_CLIPS_FAILED",
            Self::ScratchRoom => "READ_SCRATCH_ROOM",
            Self::RereadRoom => "READ_REREAD_ROOM",
            Self::ScratchFolder => "READ_SCRATCH_FOLDER",
            Self::ReaderNotStarted => "READ_READER_NOT_STARTED",
            Self::ReaderOutputOverlong => "READ_READER_OUTPUT_OVERLONG",
            Self::ReaderOutputGarbled => "READ_READER_OUTPUT_GARBLED",
            Self::ReaderMessage => "READ_READER_MESSAGE",
            Self::ReaderError => "READ_READER_ERROR",
            Self::ReaderExited => "READ_READER_EXITED",
            Self::ReaderKilled => "READ_READER_KILLED",
            Self::ReaderNoEnd => "READ_READER_NO_END",
            Self::ReaderNoTree => "READ_READER_NO_TREE",
            Self::ImageUnreadable => "READ_IMAGE_UNREADABLE",
            Self::ImageNotUnpacked => "READ_IMAGE_NOT_UNPACKED",
            Self::DvdNotOpened => "READ_DVD_NOT_OPENED",
            Self::DvdKeyNotFound => "READ_DVD_KEY_NOT_FOUND",
            Self::DvdStillScrambled => "READ_DVD_STILL_SCRAMBLED",
            Self::DvdKeyWrong => "READ_DVD_KEY_WRONG",
            Self::DvdNotPlaced => "READ_DVD_NOT_PLACED",
            Self::DvdSectorNotRead => "READ_DVD_SECTOR_NOT_READ",
            Self::DvdChecksFailed => "READ_DVD_CHECKS_FAILED",
            Self::ScanTimedOut => "READ_SCAN_TIMED_OUT",
            Self::ScanTooLong => "READ_SCAN_TOO_LONG",
            Self::ScanTooMany => "READ_SCAN_TOO_MANY",
            Self::FileNotReported => "READ_FILE_NOT_REPORTED",
            Self::FileIncomplete => "READ_FILE_INCOMPLETE",
            Self::FileMissing => "READ_FILE_MISSING",
            Self::FileAmbiguous => "READ_FILE_AMBIGUOUS",
            Self::FileShared => "READ_FILE_SHARED",
            Self::FileLength => "READ_FILE_LENGTH",
            Self::FileUnopened => "READ_FILE_UNOPENED",
            Self::FolderTooMany => "READ_FOLDER_TOO_MANY",
            Self::FolderUnlistable => "READ_FOLDER_UNLISTABLE",
            Self::UploadFailed => "READ_UPLOAD_FAILED",
            Self::FileKept => "READ_FILE_KEPT",
            Self::KeptInUse => "READ_KEPT_IN_USE",
            Self::Damaged => "READ_DAMAGED",
            Self::Unvouched => "READ_UNVOUCHED",
            Self::ReadsDisagree => "READ_READS_DISAGREE",
            Self::RangesNotRead => "READ_RANGES_NOT_READ",
            Self::DiscNotHeld => "READ_DISC_NOT_HELD",
            Self::TitleNotSent => "READ_TITLE_NOT_SENT",
            Self::TitleNotMapped => "READ_TITLE_NOT_MAPPED",
            Self::TitleEstimateTooLarge => "READ_TITLE_ESTIMATE_TOO_LARGE",
            Self::TitleTooLarge => "READ_TITLE_TOO_LARGE",
            Self::TitleUnnamed => "READ_TITLE_UNNAMED",
            Self::TitleNoFile => "READ_TITLE_NO_FILE",
            Self::Unknown => "UNKNOWN",
        }
    }

    /// The one a code names; [`Self::Unknown`] for a code this version does
    /// not know.
    pub fn parse(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|one| one.code() == code)
            .unwrap_or(Self::Unknown)
    }
}

impl Serialize for OpticalReadCauseKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for OpticalReadCauseKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|code| Self::parse(&code))
    }
}

/// Which part of an upload failed. Its wire and
/// stored form is its code; [`Self::code`] and [`Self::parse`] are the one
/// conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpticalUploadStage {
    /// Before a byte was sent, while the worker asked what Scryer already held.
    Ask,
    /// While the file's bytes were sent.
    Block,
    /// After every byte was sent, while Scryer checked the file.
    Finish,
    /// A stage this version does not know.
    Unknown,
}

impl OpticalUploadStage {
    /// Every one, `Unknown` last.
    pub const ALL: [Self; 4] = [Self::Ask, Self::Block, Self::Finish, Self::Unknown];

    /// The stable code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Ask => "UPLOAD_ASK",
            Self::Block => "UPLOAD_BLOCK",
            Self::Finish => "UPLOAD_FINISH",
            Self::Unknown => "UNKNOWN",
        }
    }

    /// The one a code names; [`Self::Unknown`] for a code this version does
    /// not know.
    pub fn parse(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|one| one.code() == code)
            .unwrap_or(Self::Unknown)
    }
}

impl Serialize for OpticalUploadStage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for OpticalUploadStage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|code| Self::parse(&code))
    }
}

/// How an upload failed. Its wire and
/// stored form is its code; [`Self::code`] and [`Self::parse`] are the one
/// conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpticalUploadFaultKind {
    /// Scryer refused it for good.
    Refused,
    /// Scryer still could not take it when the worker stopped trying.
    Busy,
    /// Scryer did not answer in time.
    TimedOut,
    /// The connection failed.
    ConnectionFailed,
    /// The worker could not read what it was sending.
    SourceUnreadable,
    /// What the worker kept to send is no longer what it read from the disc.
    SourceDamaged,
    /// The worker stopped sending.
    Stopped,
    /// A fault of the worker's own.
    WorkerFailed,
    /// A fault this version does not know.
    Unknown,
}

impl OpticalUploadFaultKind {
    /// Every one, `Unknown` last.
    pub const ALL: [Self; 9] = [
        Self::Refused,
        Self::Busy,
        Self::TimedOut,
        Self::ConnectionFailed,
        Self::SourceUnreadable,
        Self::SourceDamaged,
        Self::Stopped,
        Self::WorkerFailed,
        Self::Unknown,
    ];

    /// The stable code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Refused => "UPLOAD_REFUSED",
            Self::Busy => "UPLOAD_BUSY",
            Self::TimedOut => "UPLOAD_TIMED_OUT",
            Self::ConnectionFailed => "UPLOAD_CONNECTION_FAILED",
            Self::SourceUnreadable => "UPLOAD_SOURCE_UNREADABLE",
            Self::SourceDamaged => "UPLOAD_SOURCE_DAMAGED",
            Self::Stopped => "UPLOAD_STOPPED",
            Self::WorkerFailed => "UPLOAD_WORKER_FAILED",
            Self::Unknown => "UNKNOWN",
        }
    }

    /// The one a code names; [`Self::Unknown`] for a code this version does
    /// not know.
    pub fn parse(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|one| one.code() == code)
            .unwrap_or(Self::Unknown)
    }
}

impl Serialize for OpticalUploadFaultKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for OpticalUploadFaultKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|code| Self::parse(&code))
    }
}

/// Why Scryer did not take a file of a disc read, where the operator can
/// tell the reasons apart. Its wire and stored form is its code;
/// [`Self::code`] and [`Self::parse`] are the one conversion each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpticalUploadRefusal {
    /// Scryer's transcode scratch folder is full.
    StoreFull,
    /// Scryer's transcode scratch folder could not be read or written.
    StoreFailed,
    /// A part of the file did not arrive as it was sent.
    ChunkMismatch,
    /// Parts of the file were missing when the worker said it was sent.
    Incomplete,
    /// A reason this version does not know.
    Unknown,
}

impl OpticalUploadRefusal {
    /// Every one, `Unknown` last.
    pub const ALL: [Self; 5] = [
        Self::StoreFull,
        Self::StoreFailed,
        Self::ChunkMismatch,
        Self::Incomplete,
        Self::Unknown,
    ];

    /// The stable code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::StoreFull => "UPLOAD_STORE_FULL",
            Self::StoreFailed => "UPLOAD_STORE_FAILED",
            Self::ChunkMismatch => "UPLOAD_CHUNK_MISMATCH",
            Self::Incomplete => "UPLOAD_INCOMPLETE",
            Self::Unknown => "UNKNOWN",
        }
    }

    /// The one a code names; [`Self::Unknown`] for a code this version does
    /// not know.
    pub fn parse(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|one| one.code() == code)
            .unwrap_or(Self::Unknown)
    }
}

impl Serialize for OpticalUploadRefusal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for OpticalUploadRefusal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|code| Self::parse(&code))
    }
}

/// Where and how a file's upload to Scryer failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalUploadFault {
    pub stage: OpticalUploadStage,
    pub kind: OpticalUploadFaultKind,
    /// The HTTP status Scryer answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Why Scryer did not take it, where that has a name of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<OpticalUploadRefusal>,
}

/// An enum stored as one stable code a variant, with `Unknown` for a code
/// this version does not know. `code` and `parse` are the one conversion each
/// way.
macro_rules! fault_codes {
    ($(#[$about:meta])* $name:ident { $($variant:ident => $code:literal),+ $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant,)+
            /// One this version does not know.
            Unknown,
        }

        impl $name {
            /// Every one, `Unknown` last.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+ Self::Unknown];

            /// The stable code.
            pub const fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)+
                    Self::Unknown => "UNKNOWN",
                }
            }

            /// The one a code names; [`Self::Unknown`] for a code this
            /// version does not know.
            pub fn parse(code: &str) -> Self {
                match code {
                    $($code => Self::$variant,)+
                    _ => Self::Unknown,
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.code())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer).map(|code| Self::parse(&code))
            }
        }
    };
}

fault_codes!(
    /// Which step of a look at a disc's navigation failed.
    OpticalNavigationFaultKind {
        DriveGone => "NAV_DRIVE_GONE",
        DriveHeld => "NAV_DRIVE_HELD",
        NoDisc => "NAV_NO_DISC",
        OtherDisc => "NAV_OTHER_DISC",
        DriveNotReady => "NAV_DRIVE_NOT_READY",
        VolumeNotMounted => "NAV_VOLUME_NOT_MOUNTED",
        MediaNotRead => "NAV_MEDIA_NOT_READ",
        DeviceNotOpened => "NAV_DEVICE_NOT_OPENED",
        NotABlockDevice => "NAV_NOT_A_BLOCK_DEVICE",
        FileSystemNotRead => "NAV_FILE_SYSTEM_NOT_READ",
        FolderNotListed => "NAV_FOLDER_NOT_LISTED",
        ListingCutShort => "NAV_LISTING_CUT_SHORT",
        NameNotUnicode => "NAV_NAME_NOT_UNICODE",
        NameRefused => "NAV_NAME_REFUSED",
        LinkRefused => "NAV_LINK_REFUSED",
        EntryNotRead => "NAV_ENTRY_NOT_READ",
        NotARegularFile => "NAV_NOT_A_REGULAR_FILE",
        LengthNotRead => "NAV_LENGTH_NOT_READ",
        TooManyFolders => "NAV_TOO_MANY_FOLDERS",
        TooManyFiles => "NAV_TOO_MANY_FILES",
        NoFiles => "NAV_NO_FILES",
        NameRepeated => "NAV_NAME_REPEATED",
        FileTooLong => "NAV_FILE_TOO_LONG",
        NavigationTooLarge => "NAV_NAVIGATION_TOO_LARGE",
        FileNotNavigation => "NAV_FILE_NOT_NAVIGATION",
        FileNotOpened => "NAV_FILE_NOT_OPENED",
        FileNotRead => "NAV_FILE_NOT_READ",
        FileCutShort => "NAV_FILE_CUT_SHORT",
        FileLongerThanListed => "NAV_FILE_LONGER_THAN_LISTED",
        FileMalformed => "NAV_FILE_MALFORMED",
        ListingNotEncoded => "NAV_LISTING_NOT_ENCODED",
        FingerprintDiffers => "NAV_FINGERPRINT_DIFFERS",
        StreamsDiffer => "NAV_STREAMS_DIFFER",
        FrameNotDecoded => "NAV_FRAME_NOT_DECODED",
        MenuFileTooLarge => "NAV_MENU_FILE_TOO_LARGE",
    }
);

fault_codes!(
    /// How an operation of the worker's system failed.
    OpticalIoFaultKind {
        NotFound => "IO_NOT_FOUND",
        PermissionDenied => "IO_PERMISSION_DENIED",
        Busy => "IO_BUSY",
        DeviceError => "IO_DEVICE_ERROR",
        CopyProtected => "IO_COPY_PROTECTED",
        DeviceNotReady => "IO_DEVICE_NOT_READY",
        DeviceGone => "IO_DEVICE_GONE",
        NoMedia => "IO_NO_MEDIA",
        MediaChanged => "IO_MEDIA_CHANGED",
        InvalidData => "IO_INVALID_DATA",
        InvalidInput => "IO_INVALID_INPUT",
        EndOfFile => "IO_END_OF_FILE",
        TooLarge => "IO_TOO_LARGE",
        Unsupported => "IO_UNSUPPORTED",
        TimedOut => "IO_TIMED_OUT",
        Interrupted => "IO_INTERRUPTED",
        OutOfMemory => "IO_OUT_OF_MEMORY",
        Other => "IO_OTHER",
    }
);

/// An operation of the worker's system that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalIoFault {
    pub kind: OpticalIoFaultKind,
    /// The system's own number for it, where it gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
}

/// What failed in a look at a disc's navigation, beside the cause that names
/// the file: [`OpticalReadCause::file`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalNavigationFault {
    pub kind: OpticalNavigationFaultKind,
    /// The file's length as listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<u64>,
    /// Where in the file the piece starts that was being read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io: Option<OpticalIoFault>,
}

/// A cause and its facts; [`OpticalReadCauseKind`] says which go with which
/// kind. A fact is absent when it does not apply or is not known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalReadCause {
    pub kind: OpticalReadCauseKind,
    /// The path, in the disc's navigation listing, of the first file affected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// How many files or titles are affected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// Of how many looked at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<u32>,
    /// The length listed, the room needed or the most asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_bytes: Option<u64>,
    /// The length, room or size found instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual_bytes: Option<u64>,
    /// The reader's own number for the message it gave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<u32>,
    /// The error code of the reader's library, or of the worker's system
    /// where the kind says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<u32>,
    /// The status the reader exited with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_status: Option<i32>,
    /// With [`OpticalReadCauseKind::UploadFailed`]: where and how. With any
    /// other kind: how an upload had failed before and was not made good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload: Option<OpticalUploadFault>,
    /// What failed in a look at the disc's navigation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub navigation: Option<OpticalNavigationFault>,
}

impl OpticalReadCause {
    /// `kind` with no facts.
    pub const fn new(kind: OpticalReadCauseKind) -> Self {
        Self {
            kind,
            file: None,
            count: None,
            of: None,
            expected_bytes: None,
            actual_bytes: None,
            message: None,
            error: None,
            exit_status: None,
            upload: None,
            navigation: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_cause_keeps_its_code_and_facts() {
        let mut seen = std::collections::HashSet::new();
        for kind in OpticalReadCauseKind::ALL {
            assert!(seen.insert(kind.code()), "{kind:?}");
            assert_eq!(OpticalReadCauseKind::parse(kind.code()), kind);
        }
        for stage in OpticalUploadStage::ALL {
            assert_eq!(OpticalUploadStage::parse(stage.code()), stage);
        }
        for fault in OpticalUploadFaultKind::ALL {
            assert_eq!(OpticalUploadFaultKind::parse(fault.code()), fault);
        }
        let mut refusals = std::collections::HashSet::new();
        for refusal in OpticalUploadRefusal::ALL {
            assert!(refusals.insert(refusal.code()), "{refusal:?}");
            assert_eq!(OpticalUploadRefusal::parse(refusal.code()), refusal);
        }
        assert_eq!(
            OpticalReadCauseKind::parse("READ_SOMETHING_NEWER"),
            OpticalReadCauseKind::Unknown
        );
        let cause = OpticalReadCause {
            file: Some("BDMV/STREAM/00001.m2ts".into()),
            upload: Some(OpticalUploadFault {
                stage: OpticalUploadStage::Finish,
                kind: OpticalUploadFaultKind::TimedOut,
                status: None,
                refusal: None,
            }),
            ..OpticalReadCause::new(OpticalReadCauseKind::UploadFailed)
        };
        let stored = serde_json::to_value(&cause).unwrap();
        assert_eq!(
            stored,
            serde_json::json!({
                "kind": "READ_UPLOAD_FAILED",
                "file": "BDMV/STREAM/00001.m2ts",
                "upload": {"stage": "UPLOAD_FINISH", "kind": "UPLOAD_TIMED_OUT"},
            })
        );
        assert_eq!(
            serde_json::from_value::<OpticalReadCause>(stored).unwrap(),
            cause
        );
    }
}
