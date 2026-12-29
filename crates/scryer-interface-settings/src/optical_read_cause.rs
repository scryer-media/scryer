//! Why a disc read did not end well, as GraphQL shows it.
use graphql_turbo::{Enum, SimpleObject};
use scryer_interface_media::types::Long;

/// What ended a disc read, or one of its readers.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReadCauseKind")]
pub enum OpticalReadCauseKindValue {
    /// The drive's check before any reader started failed.
    #[graphql(name = "READ_DRIVE_CHECK_FAILED")]
    DriveCheckFailed,
    /// The disc's navigation files could not be read.
    #[graphql(name = "READ_NAVIGATION_FAILED")]
    NavigationFailed,
    /// The files the disc's menu is drawn from could not be fetched. When the
    /// worker's scratch folder has no room for them, `expectedBytes` needed and
    /// `actualBytes` free.
    #[graphql(name = "READ_MENU_CLIPS_FAILED")]
    MenuClipsFailed,
    /// The worker's scratch folder is short of room: `expectedBytes` needed, `actualBytes` free.
    #[graphql(name = "READ_SCRATCH_ROOM")]
    ScratchRoom,
    /// The worker's scratch folder is short of room to read the disc again
    /// beside what is kept of an earlier attempt: `expectedBytes` needed,
    /// `actualBytes` free.
    #[graphql(name = "READ_REREAD_ROOM")]
    RereadRoom,
    /// The reader's scratch folder could not be cleared or made.
    #[graphql(name = "READ_SCRATCH_FOLDER")]
    ScratchFolder,
    /// The reader cannot be used for this disc and was not started.
    #[graphql(name = "READ_READER_NOT_STARTED")]
    ReaderNotStarted,
    /// The reader wrote a line longer than the worker takes.
    #[graphql(name = "READ_READER_OUTPUT_OVERLONG")]
    ReaderOutputOverlong,
    /// The reader's output is out of its form.
    #[graphql(name = "READ_READER_OUTPUT_GARBLED")]
    ReaderOutputGarbled,
    /// The reader gave the message `message`, MakeMKV's own number for it.
    #[graphql(name = "READ_READER_MESSAGE")]
    ReaderMessage,
    /// The reader said it failed; `error` is its library's code, when it gave one.
    #[graphql(name = "READ_READER_ERROR")]
    ReaderError,
    /// The reader exited with `exitStatus`.
    #[graphql(name = "READ_READER_EXITED")]
    ReaderExited,
    /// A signal ended the reader.
    #[graphql(name = "READ_READER_KILLED")]
    ReaderKilled,
    /// The reader exited well without saying how it ended.
    #[graphql(name = "READ_READER_NO_END")]
    ReaderNoEnd,
    /// The reader exited well and left no copy the worker can use.
    #[graphql(name = "READ_READER_NO_TREE")]
    ReaderNoTree,
    /// The reader's copy is a disc image the worker could not read.
    #[graphql(name = "READ_IMAGE_UNREADABLE")]
    ImageUnreadable,
    /// The files of the reader's disc image could not be written to the worker's scratch.
    #[graphql(name = "READ_IMAGE_NOT_UNPACKED")]
    ImageNotUnpacked,
    /// libdvdcss could not open the DVD; `error` is the system's code, when it
    /// gave one.
    #[graphql(name = "READ_DVD_NOT_OPENED")]
    DvdNotOpened,
    /// libdvdcss found no key for a part of the DVD's video.
    #[graphql(name = "READ_DVD_KEY_NOT_FOUND")]
    DvdKeyNotFound,
    /// A sector libdvdcss read is still scrambled.
    #[graphql(name = "READ_DVD_STILL_SCRAMBLED")]
    DvdStillScrambled,
    /// The key libdvdcss found does not unscramble the DVD's video.
    #[graphql(name = "READ_DVD_KEY_WRONG")]
    DvdKeyWrong,
    /// The DVD's file system does not say where all of its video lies.
    #[graphql(name = "READ_DVD_NOT_PLACED")]
    DvdNotPlaced,
    /// libdvdcss could not read a sector of the DVD's video; `error` is the
    /// system's code, when it gave one.
    #[graphql(name = "READ_DVD_SECTOR_NOT_READ")]
    DvdSectorNotRead,
    /// libdvdcss read everything, and the titles' sectors failed their check;
    /// nothing was sent.
    #[graphql(name = "READ_DVD_CHECKS_FAILED")]
    DvdChecksFailed,
    /// Listing the disc's titles ran past its time bound.
    #[graphql(name = "READ_SCAN_TIMED_OUT")]
    ScanTimedOut,
    /// The list of the disc's titles has too many lines.
    #[graphql(name = "READ_SCAN_TOO_LONG")]
    ScanTooLong,
    /// The list of the disc's titles has too many titles or clips, or no count.
    #[graphql(name = "READ_SCAN_TOO_MANY")]
    ScanTooMany,
    /// The reader ended well without naming the file in its result.
    #[graphql(name = "READ_FILE_NOT_REPORTED")]
    FileNotReported,
    /// The reader called the file incomplete.
    #[graphql(name = "READ_FILE_INCOMPLETE")]
    FileIncomplete,
    /// The file is not in the reader's copy.
    #[graphql(name = "READ_FILE_MISSING")]
    FileMissing,
    /// Several files of the reader's copy have the file's name in other letter cases.
    #[graphql(name = "READ_FILE_AMBIGUOUS")]
    FileAmbiguous,
    /// The one file with the file's name is also another listed file's.
    #[graphql(name = "READ_FILE_SHARED")]
    FileShared,
    /// The file is `actualBytes` long, not `expectedBytes`.
    #[graphql(name = "READ_FILE_LENGTH")]
    FileLength,
    /// The file cannot be opened as a regular file.
    #[graphql(name = "READ_FILE_UNOPENED")]
    FileUnopened,
    /// The reader's copy holds too many entries to look for the file in.
    #[graphql(name = "READ_FOLDER_TOO_MANY")]
    FolderTooMany,
    /// A folder on the way to the file cannot be listed.
    #[graphql(name = "READ_FOLDER_UNLISTABLE")]
    FolderUnlistable,
    /// A file's upload to Scryer did not complete: `uploadStage` and `uploadFault`.
    #[graphql(name = "READ_UPLOAD_FAILED")]
    UploadFailed,
    /// The file was sent and could not be removed from the worker's scratch.
    #[graphql(name = "READ_FILE_KEPT")]
    FileKept,
    /// Another pass still used what was kept of this read when this one had
    /// waited as long as it may.
    #[graphql(name = "READ_KEPT_IN_USE")]
    KeptInUse,
    /// Everything was sent, `count` files with damage.
    #[graphql(name = "READ_DAMAGED")]
    Damaged,
    /// Everything was sent and no damage was found: the reader cannot confirm
    /// `count` files itself, as MakeMKV confirms none.
    #[graphql(name = "READ_UNVOUCHED")]
    Unvouched,
    /// Two reads of `count` of `of` files got different bytes from the disc.
    #[graphql(name = "READ_READS_DISAGREE")]
    ReadsDisagree,
    /// `count` of `of` stretches of the chosen titles' clips were not read.
    #[graphql(name = "READ_RANGES_NOT_READ")]
    RangesNotRead,
    /// The drive's disc is no longer the one being read.
    #[graphql(name = "READ_DISC_NOT_HELD")]
    DiscNotHeld,
    /// `count` of `of` requested titles were not sent.
    #[graphql(name = "READ_TITLE_NOT_SENT")]
    TitleNotSent,
    /// The title is no single title of MakeMKV's.
    #[graphql(name = "READ_TITLE_NOT_MAPPED")]
    TitleNotMapped,
    /// MakeMKV estimates the title at `actualBytes`, past the `expectedBytes` asked for at most.
    #[graphql(name = "READ_TITLE_ESTIMATE_TOO_LARGE")]
    TitleEstimateTooLarge,
    /// The title's file is `actualBytes`, past the `expectedBytes` asked for at most.
    #[graphql(name = "READ_TITLE_TOO_LARGE")]
    TitleTooLarge,
    /// MakeMKV's list names no file for the title.
    #[graphql(name = "READ_TITLE_UNNAMED")]
    TitleUnnamed,
    /// The reader exited well without writing the title's file.
    #[graphql(name = "READ_TITLE_NO_FILE")]
    TitleNoFile,
    /// A cause this version does not know; the worker's own words say it.
    #[graphql(name = "UNKNOWN")]
    Unknown,
}

/// Which part of a file's upload to Scryer failed.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalUploadStage")]
pub enum OpticalUploadStageValue {
    /// Before a byte was sent, while the worker asked what Scryer already held.
    #[graphql(name = "UPLOAD_ASK")]
    Ask,
    /// While the file's bytes were sent.
    #[graphql(name = "UPLOAD_BLOCK")]
    Block,
    /// After every byte was sent, while Scryer checked the file.
    #[graphql(name = "UPLOAD_FINISH")]
    Finish,
    /// A stage this version does not know.
    #[graphql(name = "UNKNOWN")]
    Unknown,
}

/// How a file's upload to Scryer failed.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalUploadFaultKind")]
pub enum OpticalUploadFaultKindValue {
    /// Scryer refused it for good.
    #[graphql(name = "UPLOAD_REFUSED")]
    Refused,
    /// Scryer still could not take it when the worker stopped trying.
    #[graphql(name = "UPLOAD_BUSY")]
    Busy,
    /// Scryer did not answer in time.
    #[graphql(name = "UPLOAD_TIMED_OUT")]
    TimedOut,
    /// The connection failed.
    #[graphql(name = "UPLOAD_CONNECTION_FAILED")]
    ConnectionFailed,
    /// The worker could not read what it was sending.
    #[graphql(name = "UPLOAD_SOURCE_UNREADABLE")]
    SourceUnreadable,
    /// What the worker kept to send is no longer what it read from the disc.
    #[graphql(name = "UPLOAD_SOURCE_DAMAGED")]
    SourceDamaged,
    /// The worker stopped sending.
    #[graphql(name = "UPLOAD_STOPPED")]
    Stopped,
    /// A fault of the worker's own.
    #[graphql(name = "UPLOAD_WORKER_FAILED")]
    WorkerFailed,
    /// A fault this version does not know.
    #[graphql(name = "UNKNOWN")]
    Unknown,
}

/// Why Scryer did not take a file of a disc read.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalUploadRefusal")]
pub enum OpticalUploadRefusalValue {
    /// Scryer's transcode scratch folder is full.
    #[graphql(name = "UPLOAD_STORE_FULL")]
    StoreFull,
    /// Scryer's transcode scratch folder could not be read or written.
    #[graphql(name = "UPLOAD_STORE_FAILED")]
    StoreFailed,
    /// A part of the file did not arrive as it was sent.
    #[graphql(name = "UPLOAD_CHUNK_MISMATCH")]
    ChunkMismatch,
    /// Parts of the file were missing when the worker said it was sent.
    #[graphql(name = "UPLOAD_INCOMPLETE")]
    Incomplete,
    /// A reason this version does not know.
    #[graphql(name = "UNKNOWN")]
    Unknown,
}

/// How an operation of the worker's system failed.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalIoFaultKind")]
pub enum OpticalIoFaultKindValue {
    /// It is not there.
    #[graphql(name = "IO_NOT_FOUND")]
    NotFound,
    /// The worker may not read it.
    #[graphql(name = "IO_PERMISSION_DENIED")]
    PermissionDenied,
    /// Another program uses it.
    #[graphql(name = "IO_BUSY")]
    Busy,
    /// The drive failed to read it.
    #[graphql(name = "IO_DEVICE_ERROR")]
    DeviceError,
    /// The drive refused because of the disc's copy protection.
    #[graphql(name = "IO_COPY_PROTECTED")]
    CopyProtected,
    /// The drive is not ready.
    #[graphql(name = "IO_DEVICE_NOT_READY")]
    DeviceNotReady,
    /// The drive is gone.
    #[graphql(name = "IO_DEVICE_GONE")]
    DeviceGone,
    /// The drive holds no disc.
    #[graphql(name = "IO_NO_MEDIA")]
    NoMedia,
    /// The disc changed.
    #[graphql(name = "IO_MEDIA_CHANGED")]
    MediaChanged,
    /// What was read is not valid.
    #[graphql(name = "IO_INVALID_DATA")]
    InvalidData,
    /// The system took the request as not valid.
    #[graphql(name = "IO_INVALID_INPUT")]
    InvalidInput,
    /// It ended early.
    #[graphql(name = "IO_END_OF_FILE")]
    EndOfFile,
    /// It is too large.
    #[graphql(name = "IO_TOO_LARGE")]
    TooLarge,
    /// The system does not do this.
    #[graphql(name = "IO_UNSUPPORTED")]
    Unsupported,
    /// It took too long.
    #[graphql(name = "IO_TIMED_OUT")]
    TimedOut,
    /// It was interrupted.
    #[graphql(name = "IO_INTERRUPTED")]
    Interrupted,
    /// The worker ran out of memory.
    #[graphql(name = "IO_OUT_OF_MEMORY")]
    OutOfMemory,
    /// It failed for no named reason.
    #[graphql(name = "IO_OTHER")]
    Other,
    /// A fault this version does not know.
    #[graphql(name = "UNKNOWN")]
    Unknown,
}

/// What ended a disc read, or one of its readers, and its facts. A fact is
/// null when it does not apply or is not known.
#[derive(SimpleObject)]
#[graphql(name = "OpticalReadCause")]
pub struct OpticalReadCausePayload {
    /// What happened.
    pub(crate) kind: OpticalReadCauseKindValue,
    /// The path on the disc of the first file affected.
    pub(crate) file: Option<String>,
    /// How many files or titles are affected.
    pub(crate) count: Option<Long>,
    /// Of how many looked at.
    pub(crate) of: Option<Long>,
    /// The length listed, the room needed or the most asked for, in bytes.
    pub(crate) expected_bytes: Option<Long>,
    /// The length, room or size found instead, in bytes.
    pub(crate) actual_bytes: Option<Long>,
    /// The reader's own number for the message it gave.
    pub(crate) message: Option<Long>,
    /// The error code of the reader's library, or of the worker's system
    /// where the kind says so.
    pub(crate) error: Option<Long>,
    /// The status the reader exited with.
    pub(crate) exit_status: Option<i32>,
    /// How the worker's system failed at `file`, or at the disc when that is
    /// null.
    pub(crate) io_fault: Option<OpticalIoFaultKindValue>,
    /// With `READ_UPLOAD_FAILED`: which part of the upload failed. With another
    /// kind: that of an earlier upload that was not made good.
    pub(crate) upload_stage: Option<OpticalUploadStageValue>,
    /// With `READ_UPLOAD_FAILED`: how it failed. With another
    /// kind: that of an earlier upload that was not made good.
    pub(crate) upload_fault: Option<OpticalUploadFaultKindValue>,
    /// With `READ_UPLOAD_FAILED`: the HTTP status Scryer answered. With another
    /// kind: that of an earlier upload that was not made good.
    pub(crate) upload_status: Option<i32>,
    /// With `READ_UPLOAD_FAILED`: why Scryer did not take the file, where
    /// that has a name of its own. With another kind: that of an earlier
    /// upload that was not made good.
    pub(crate) upload_refusal: Option<OpticalUploadRefusalValue>,
}

pub(crate) fn long(value: impl TryInto<i64>) -> Long {
    Long(value.try_into().unwrap_or(i64::MAX))
}
