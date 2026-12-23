//! A worker's cause for a disc read that did not end well, in Scryer's own
//! types.
use scryer_domain::{
    OpticalReadCause, OpticalReadCauseKind, OpticalUploadFault, OpticalUploadFaultKind,
    OpticalUploadRefusal, OpticalUploadStage,
};
use scryer_transcode_link::ErrorKind;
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
    }
}

fn kind(kind: ReadCauseKind) -> OpticalReadCauseKind {
    match kind {
        ReadCauseKind::DriveCheckFailed => OpticalReadCauseKind::DriveCheckFailed,
        ReadCauseKind::NavigationFailed => OpticalReadCauseKind::NavigationFailed,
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
        ReadCauseKind::ReadsDisagree => OpticalReadCauseKind::ReadsDisagree,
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

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_transcode_link::read_cause::UploadFault;

    #[test]
    fn a_workers_cause_keeps_its_code_and_facts() {
        for known in ReadCauseKind::ALL {
            assert_eq!(kind(*known).code(), known.code());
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
