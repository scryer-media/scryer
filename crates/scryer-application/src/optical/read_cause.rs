//! A worker's cause for a disc read that did not end well, in Scryer's own
//! types.
use scryer_domain::{
    OpticalIoFault, OpticalIoFaultKind, OpticalNavigationFault, OpticalNavigationFaultKind,
    OpticalReadCause, OpticalReadCauseKind, OpticalUploadFault, OpticalUploadFaultKind,
    OpticalUploadRefusal, OpticalUploadStage,
};
use scryer_transcode_link::ErrorKind;
use scryer_transcode_link::navigation_fault::{IoFaultKind, NavigationFault, NavigationFaultKind};
use scryer_transcode_link::read_cause::{ReadCause, ReadCauseKind, UploadFaultKind, UploadStage};

/// `cause` with its file named by `path`, which gives the path of the file
/// at an index of the pass's list.
pub fn read_cause(
    cause: &ReadCause,
    path: impl FnOnce(usize) -> Option<String>,
) -> OpticalReadCause {
    OpticalReadCause {
        kind: kind(cause.kind),
        file: cause
            .file
            .and_then(|index| usize::try_from(index).ok())
            .and_then(path),
        count: cause.count,
        of: cause.of,
        expected_bytes: cause.expected_bytes,
        actual_bytes: cause.actual_bytes,
        message: cause.message,
        error: cause.error,
        exit_status: cause.exit_status,
        upload: cause.upload.map(|fault| OpticalUploadFault {
            stage: upload_stage(fault.stage),
            kind: upload_fault(fault.kind),
            status: fault.status,
            refusal: fault.reason.and_then(upload_refusal),
        }),
        navigation: None,
    }
}

/// `cause` with what failed in the look at the disc's navigation, and the
/// file that names, when the cause names none. A fault a worker gave no cause
/// for is one of reading the navigation.
pub fn with_navigation_fault(
    cause: Option<OpticalReadCause>,
    fault: Option<&NavigationFault>,
) -> Option<OpticalReadCause> {
    let Some(fault) = fault else { return cause };
    let mut cause = cause.unwrap_or(OpticalReadCause::new(
        OpticalReadCauseKind::NavigationFailed,
    ));
    if cause.file.is_none() {
        cause.file = fault.file.clone();
    }
    cause.navigation = Some(OpticalNavigationFault {
        kind: navigation_fault(fault.kind),
        length: fault.length,
        offset: fault.offset,
        io: fault.io.map(|io| OpticalIoFault {
            kind: io_fault(io.kind),
            code: io.code,
        }),
    });
    Some(cause)
}

fn navigation_fault(kind: NavigationFaultKind) -> OpticalNavigationFaultKind {
    match kind {
        NavigationFaultKind::DriveGone => OpticalNavigationFaultKind::DriveGone,
        NavigationFaultKind::DriveHeld => OpticalNavigationFaultKind::DriveHeld,
        NavigationFaultKind::NoDisc => OpticalNavigationFaultKind::NoDisc,
        NavigationFaultKind::OtherDisc => OpticalNavigationFaultKind::OtherDisc,
        NavigationFaultKind::DriveNotReady => OpticalNavigationFaultKind::DriveNotReady,
        NavigationFaultKind::VolumeNotMounted => OpticalNavigationFaultKind::VolumeNotMounted,
        NavigationFaultKind::MediaNotRead => OpticalNavigationFaultKind::MediaNotRead,
        NavigationFaultKind::DeviceNotOpened => OpticalNavigationFaultKind::DeviceNotOpened,
        NavigationFaultKind::NotABlockDevice => OpticalNavigationFaultKind::NotABlockDevice,
        NavigationFaultKind::FileSystemNotRead => OpticalNavigationFaultKind::FileSystemNotRead,
        NavigationFaultKind::FolderNotListed => OpticalNavigationFaultKind::FolderNotListed,
        NavigationFaultKind::ListingCutShort => OpticalNavigationFaultKind::ListingCutShort,
        NavigationFaultKind::NameNotUnicode => OpticalNavigationFaultKind::NameNotUnicode,
        NavigationFaultKind::NameRefused => OpticalNavigationFaultKind::NameRefused,
        NavigationFaultKind::LinkRefused => OpticalNavigationFaultKind::LinkRefused,
        NavigationFaultKind::EntryNotRead => OpticalNavigationFaultKind::EntryNotRead,
        NavigationFaultKind::NotARegularFile => OpticalNavigationFaultKind::NotARegularFile,
        NavigationFaultKind::LengthNotRead => OpticalNavigationFaultKind::LengthNotRead,
        NavigationFaultKind::TooManyFolders => OpticalNavigationFaultKind::TooManyFolders,
        NavigationFaultKind::TooManyFiles => OpticalNavigationFaultKind::TooManyFiles,
        NavigationFaultKind::NoFiles => OpticalNavigationFaultKind::NoFiles,
        NavigationFaultKind::NameRepeated => OpticalNavigationFaultKind::NameRepeated,
        NavigationFaultKind::FileTooLong => OpticalNavigationFaultKind::FileTooLong,
        NavigationFaultKind::NavigationTooLarge => OpticalNavigationFaultKind::NavigationTooLarge,
        NavigationFaultKind::FileNotNavigation => OpticalNavigationFaultKind::FileNotNavigation,
        NavigationFaultKind::FileNotOpened => OpticalNavigationFaultKind::FileNotOpened,
        NavigationFaultKind::FileNotRead => OpticalNavigationFaultKind::FileNotRead,
        NavigationFaultKind::FileCutShort => OpticalNavigationFaultKind::FileCutShort,
        NavigationFaultKind::FileLongerThanListed => {
            OpticalNavigationFaultKind::FileLongerThanListed
        }
        NavigationFaultKind::FileMalformed => OpticalNavigationFaultKind::FileMalformed,
        NavigationFaultKind::ListingNotEncoded => OpticalNavigationFaultKind::ListingNotEncoded,
        NavigationFaultKind::FingerprintDiffers => OpticalNavigationFaultKind::FingerprintDiffers,
        NavigationFaultKind::StreamsDiffer => OpticalNavigationFaultKind::StreamsDiffer,
        NavigationFaultKind::FrameNotDecoded => OpticalNavigationFaultKind::FrameNotDecoded,
        NavigationFaultKind::MenuFileTooLarge => OpticalNavigationFaultKind::MenuFileTooLarge,
        NavigationFaultKind::Unknown => OpticalNavigationFaultKind::Unknown,
    }
}

fn io_fault(kind: IoFaultKind) -> OpticalIoFaultKind {
    match kind {
        IoFaultKind::NotFound => OpticalIoFaultKind::NotFound,
        IoFaultKind::PermissionDenied => OpticalIoFaultKind::PermissionDenied,
        IoFaultKind::Busy => OpticalIoFaultKind::Busy,
        IoFaultKind::DeviceError => OpticalIoFaultKind::DeviceError,
        IoFaultKind::CopyProtected => OpticalIoFaultKind::CopyProtected,
        IoFaultKind::DeviceNotReady => OpticalIoFaultKind::DeviceNotReady,
        IoFaultKind::DeviceGone => OpticalIoFaultKind::DeviceGone,
        IoFaultKind::NoMedia => OpticalIoFaultKind::NoMedia,
        IoFaultKind::MediaChanged => OpticalIoFaultKind::MediaChanged,
        IoFaultKind::InvalidData => OpticalIoFaultKind::InvalidData,
        IoFaultKind::InvalidInput => OpticalIoFaultKind::InvalidInput,
        IoFaultKind::EndOfFile => OpticalIoFaultKind::EndOfFile,
        IoFaultKind::TooLarge => OpticalIoFaultKind::TooLarge,
        IoFaultKind::Unsupported => OpticalIoFaultKind::Unsupported,
        IoFaultKind::TimedOut => OpticalIoFaultKind::TimedOut,
        IoFaultKind::Interrupted => OpticalIoFaultKind::Interrupted,
        IoFaultKind::OutOfMemory => OpticalIoFaultKind::OutOfMemory,
        IoFaultKind::Other => OpticalIoFaultKind::Other,
        IoFaultKind::Unknown => OpticalIoFaultKind::Unknown,
    }
}

fn kind(kind: ReadCauseKind) -> OpticalReadCauseKind {
    match kind {
        ReadCauseKind::DriveCheckFailed => OpticalReadCauseKind::DriveCheckFailed,
        ReadCauseKind::NavigationFailed => OpticalReadCauseKind::NavigationFailed,
        ReadCauseKind::MenuClipsFailed => OpticalReadCauseKind::MenuClipsFailed,
        ReadCauseKind::ScratchRoom => OpticalReadCauseKind::ScratchRoom,
        ReadCauseKind::RereadRoom => OpticalReadCauseKind::RereadRoom,
        ReadCauseKind::ScratchFolder => OpticalReadCauseKind::ScratchFolder,
        ReadCauseKind::ReaderNotStarted => OpticalReadCauseKind::ReaderNotStarted,
        ReadCauseKind::ReaderOutputOverlong => OpticalReadCauseKind::ReaderOutputOverlong,
        ReadCauseKind::ReaderOutputGarbled => OpticalReadCauseKind::ReaderOutputGarbled,
        ReadCauseKind::ReaderMessage => OpticalReadCauseKind::ReaderMessage,
        ReadCauseKind::ReaderError => OpticalReadCauseKind::ReaderError,
        ReadCauseKind::ReaderExited => OpticalReadCauseKind::ReaderExited,
        ReadCauseKind::ReaderKilled => OpticalReadCauseKind::ReaderKilled,
        ReadCauseKind::ReaderNoEnd => OpticalReadCauseKind::ReaderNoEnd,
        ReadCauseKind::ReaderNoTree => OpticalReadCauseKind::ReaderNoTree,
        ReadCauseKind::ImageUnreadable => OpticalReadCauseKind::ImageUnreadable,
        ReadCauseKind::ImageNotUnpacked => OpticalReadCauseKind::ImageNotUnpacked,
        ReadCauseKind::DvdNotOpened => OpticalReadCauseKind::DvdNotOpened,
        ReadCauseKind::DvdKeyNotFound => OpticalReadCauseKind::DvdKeyNotFound,
        ReadCauseKind::DvdStillScrambled => OpticalReadCauseKind::DvdStillScrambled,
        ReadCauseKind::DvdKeyWrong => OpticalReadCauseKind::DvdKeyWrong,
        ReadCauseKind::DvdNotPlaced => OpticalReadCauseKind::DvdNotPlaced,
        ReadCauseKind::DvdSectorNotRead => OpticalReadCauseKind::DvdSectorNotRead,
        ReadCauseKind::DvdChecksFailed => OpticalReadCauseKind::DvdChecksFailed,
        ReadCauseKind::ScanTimedOut => OpticalReadCauseKind::ScanTimedOut,
        ReadCauseKind::ScanTooLong => OpticalReadCauseKind::ScanTooLong,
        ReadCauseKind::ScanTooMany => OpticalReadCauseKind::ScanTooMany,
        ReadCauseKind::FileNotReported => OpticalReadCauseKind::FileNotReported,
        ReadCauseKind::FileIncomplete => OpticalReadCauseKind::FileIncomplete,
        ReadCauseKind::FileMissing => OpticalReadCauseKind::FileMissing,
        ReadCauseKind::FileAmbiguous => OpticalReadCauseKind::FileAmbiguous,
        ReadCauseKind::FileShared => OpticalReadCauseKind::FileShared,
        ReadCauseKind::FileLength => OpticalReadCauseKind::FileLength,
        ReadCauseKind::FileUnopened => OpticalReadCauseKind::FileUnopened,
        ReadCauseKind::FolderTooMany => OpticalReadCauseKind::FolderTooMany,
        ReadCauseKind::FolderUnlistable => OpticalReadCauseKind::FolderUnlistable,
        ReadCauseKind::UploadFailed => OpticalReadCauseKind::UploadFailed,
        ReadCauseKind::FileKept => OpticalReadCauseKind::FileKept,
        ReadCauseKind::KeptInUse => OpticalReadCauseKind::KeptInUse,
        ReadCauseKind::Damaged => OpticalReadCauseKind::Damaged,
        ReadCauseKind::Unvouched => OpticalReadCauseKind::Unvouched,
        ReadCauseKind::ReadsDisagree => OpticalReadCauseKind::ReadsDisagree,
        ReadCauseKind::RangesNotRead => OpticalReadCauseKind::RangesNotRead,
        ReadCauseKind::DiscNotHeld => OpticalReadCauseKind::DiscNotHeld,
        ReadCauseKind::TitleNotSent => OpticalReadCauseKind::TitleNotSent,
        ReadCauseKind::TitleNotMapped => OpticalReadCauseKind::TitleNotMapped,
        ReadCauseKind::TitleEstimateTooLarge => OpticalReadCauseKind::TitleEstimateTooLarge,
        ReadCauseKind::TitleTooLarge => OpticalReadCauseKind::TitleTooLarge,
        ReadCauseKind::TitleUnnamed => OpticalReadCauseKind::TitleUnnamed,
        ReadCauseKind::TitleNoFile => OpticalReadCauseKind::TitleNoFile,
        ReadCauseKind::Unknown => OpticalReadCauseKind::Unknown,
    }
}

fn upload_stage(kind: UploadStage) -> OpticalUploadStage {
    match kind {
        UploadStage::Ask => OpticalUploadStage::Ask,
        UploadStage::Block => OpticalUploadStage::Block,
        UploadStage::Finish => OpticalUploadStage::Finish,
        UploadStage::Unknown => OpticalUploadStage::Unknown,
    }
}

fn upload_fault(kind: UploadFaultKind) -> OpticalUploadFaultKind {
    match kind {
        UploadFaultKind::Refused => OpticalUploadFaultKind::Refused,
        UploadFaultKind::Busy => OpticalUploadFaultKind::Busy,
        UploadFaultKind::TimedOut => OpticalUploadFaultKind::TimedOut,
        UploadFaultKind::ConnectionFailed => OpticalUploadFaultKind::ConnectionFailed,
        UploadFaultKind::SourceUnreadable => OpticalUploadFaultKind::SourceUnreadable,
        UploadFaultKind::SourceDamaged => OpticalUploadFaultKind::SourceDamaged,
        UploadFaultKind::Stopped => OpticalUploadFaultKind::Stopped,
        UploadFaultKind::WorkerFailed => OpticalUploadFaultKind::WorkerFailed,
        UploadFaultKind::Unknown => OpticalUploadFaultKind::Unknown,
    }
}

/// The refusals an operator can act on or tell apart; any other is told by
/// the kind of its fault.
fn upload_refusal(kind: ErrorKind) -> Option<OpticalUploadRefusal> {
    match kind {
        ErrorKind::StoreFull => Some(OpticalUploadRefusal::StoreFull),
        ErrorKind::StoreFailed => Some(OpticalUploadRefusal::StoreFailed),
        ErrorKind::ChunkMismatch | ErrorKind::UploadMismatch => {
            Some(OpticalUploadRefusal::ChunkMismatch)
        }
        ErrorKind::UploadIncomplete => Some(OpticalUploadRefusal::Incomplete),
        // The link's enum is open to other crates, so the rest cannot be
        // listed for the compiler to check.
        _ => None,
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use scryer_transcode_link::read_cause::UploadFault;

    #[test]
    fn a_workers_cause_keeps_its_code_and_facts() {
        for known in ReadCauseKind::ALL {
            assert_eq!(kind(*known).code(), known.code());
        }
        for known in NavigationFaultKind::ALL {
            let ours = navigation_fault(*known);
            assert_eq!(ours.code(), known.code());
            assert_eq!(OpticalNavigationFaultKind::parse(ours.code()), ours);
        }
        for known in IoFaultKind::ALL {
            let ours = io_fault(*known);
            assert_eq!(ours.code(), known.code());
            assert_eq!(OpticalIoFaultKind::parse(ours.code()), ours);
        }
        let cause = ReadCause {
            file: Some(1),
            count: Some(1),
            of: Some(3),
            expected_bytes: Some(13),
            actual_bytes: Some(12),
            ..ReadCause::new(ReadCauseKind::FileLength)
        };
        let paths = ["00001.m2ts", "00002.m2ts"];
        let named = read_cause(&cause, |index| {
            paths.get(index).map(|path| path.to_string())
        });
        assert_eq!(
            named,
            OpticalReadCause {
                file: Some("00002.m2ts".into()),
                count: Some(1),
                of: Some(3),
                expected_bytes: Some(13),
                actual_bytes: Some(12),
                ..OpticalReadCause::new(OpticalReadCauseKind::FileLength)
            }
        );
        let refused = ReadCause {
            upload: Some(UploadFault {
                stage: UploadStage::Block,
                kind: UploadFaultKind::Refused,
                status: Some(507),
                reason: Some(ErrorKind::StoreFull),
            }),
            ..ReadCause::new(ReadCauseKind::UploadFailed)
        };
        assert_eq!(
            read_cause(&refused, |_| None).upload,
            Some(OpticalUploadFault {
                stage: OpticalUploadStage::Block,
                kind: OpticalUploadFaultKind::Refused,
                status: Some(507),
                refusal: Some(OpticalUploadRefusal::StoreFull),
            })
        );
        let past = ReadCause {
            file: Some(9),
            ..cause
        };
        assert_eq!(
            read_cause(&past, |index| paths.get(index).map(|path| path.to_string())).file,
            None
        );
    }
}
