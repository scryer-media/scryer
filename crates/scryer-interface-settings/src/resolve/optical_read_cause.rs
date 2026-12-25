use crate::optical_read_cause::*;
use scryer_domain::{
    OpticalReadCause, OpticalReadCauseKind, OpticalUploadFaultKind, OpticalUploadRefusal,
    OpticalUploadStage,
};

impl From<OpticalReadCauseKind> for OpticalReadCauseKindValue {
    fn from(value: OpticalReadCauseKind) -> Self {
        match value {
            OpticalReadCauseKind::DriveCheckFailed => Self::DriveCheckFailed,
            OpticalReadCauseKind::NavigationFailed => Self::NavigationFailed,
            OpticalReadCauseKind::ScratchRoom => Self::ScratchRoom,
            OpticalReadCauseKind::RereadRoom => Self::RereadRoom,
            OpticalReadCauseKind::ScratchFolder => Self::ScratchFolder,
            OpticalReadCauseKind::ReaderNotStarted => Self::ReaderNotStarted,
            OpticalReadCauseKind::ReaderOutputOverlong => Self::ReaderOutputOverlong,
            OpticalReadCauseKind::ReaderOutputGarbled => Self::ReaderOutputGarbled,
            OpticalReadCauseKind::ReaderMessage => Self::ReaderMessage,
            OpticalReadCauseKind::ReaderError => Self::ReaderError,
            OpticalReadCauseKind::ReaderExited => Self::ReaderExited,
            OpticalReadCauseKind::ReaderKilled => Self::ReaderKilled,
            OpticalReadCauseKind::ReaderNoEnd => Self::ReaderNoEnd,
            OpticalReadCauseKind::ReaderNoTree => Self::ReaderNoTree,
            OpticalReadCauseKind::ImageUnreadable => Self::ImageUnreadable,
            OpticalReadCauseKind::ImageNotUnpacked => Self::ImageNotUnpacked,
            OpticalReadCauseKind::ScanTimedOut => Self::ScanTimedOut,
            OpticalReadCauseKind::ScanTooLong => Self::ScanTooLong,
            OpticalReadCauseKind::ScanTooMany => Self::ScanTooMany,
            OpticalReadCauseKind::FileNotReported => Self::FileNotReported,
            OpticalReadCauseKind::FileIncomplete => Self::FileIncomplete,
            OpticalReadCauseKind::FileMissing => Self::FileMissing,
            OpticalReadCauseKind::FileAmbiguous => Self::FileAmbiguous,
            OpticalReadCauseKind::FileShared => Self::FileShared,
            OpticalReadCauseKind::FileLength => Self::FileLength,
            OpticalReadCauseKind::FileUnopened => Self::FileUnopened,
            OpticalReadCauseKind::FolderTooMany => Self::FolderTooMany,
            OpticalReadCauseKind::FolderUnlistable => Self::FolderUnlistable,
            OpticalReadCauseKind::UploadFailed => Self::UploadFailed,
            OpticalReadCauseKind::FileKept => Self::FileKept,
            OpticalReadCauseKind::KeptInUse => Self::KeptInUse,
            OpticalReadCauseKind::Damaged => Self::Damaged,
            OpticalReadCauseKind::ReadsDisagree => Self::ReadsDisagree,
            OpticalReadCauseKind::DiscNotHeld => Self::DiscNotHeld,
            OpticalReadCauseKind::TitleNotSent => Self::TitleNotSent,
            OpticalReadCauseKind::TitleNotMapped => Self::TitleNotMapped,
            OpticalReadCauseKind::TitleEstimateTooLarge => Self::TitleEstimateTooLarge,
            OpticalReadCauseKind::TitleTooLarge => Self::TitleTooLarge,
            OpticalReadCauseKind::TitleUnnamed => Self::TitleUnnamed,
            OpticalReadCauseKind::TitleNoFile => Self::TitleNoFile,
            OpticalReadCauseKind::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalUploadStage> for OpticalUploadStageValue {
    fn from(value: OpticalUploadStage) -> Self {
        match value {
            OpticalUploadStage::Ask => Self::Ask,
            OpticalUploadStage::Block => Self::Block,
            OpticalUploadStage::Finish => Self::Finish,
            OpticalUploadStage::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalUploadFaultKind> for OpticalUploadFaultKindValue {
    fn from(value: OpticalUploadFaultKind) -> Self {
        match value {
            OpticalUploadFaultKind::Refused => Self::Refused,
            OpticalUploadFaultKind::Busy => Self::Busy,
            OpticalUploadFaultKind::TimedOut => Self::TimedOut,
            OpticalUploadFaultKind::ConnectionFailed => Self::ConnectionFailed,
            OpticalUploadFaultKind::SourceUnreadable => Self::SourceUnreadable,
            OpticalUploadFaultKind::SourceDamaged => Self::SourceDamaged,
            OpticalUploadFaultKind::Stopped => Self::Stopped,
            OpticalUploadFaultKind::WorkerFailed => Self::WorkerFailed,
            OpticalUploadFaultKind::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalUploadRefusal> for OpticalUploadRefusalValue {
    fn from(value: OpticalUploadRefusal) -> Self {
        match value {
            OpticalUploadRefusal::StoreFull => Self::StoreFull,
            OpticalUploadRefusal::StoreFailed => Self::StoreFailed,
            OpticalUploadRefusal::ChunkMismatch => Self::ChunkMismatch,
            OpticalUploadRefusal::Incomplete => Self::Incomplete,
            OpticalUploadRefusal::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalReadCause> for OpticalReadCausePayload {
    fn from(cause: OpticalReadCause) -> Self {
        Self {
            kind: cause.kind.into(),
            file: cause.file,
            count: cause.count.map(long),
            of: cause.of.map(long),
            expected_bytes: cause.expected_bytes.map(long),
            actual_bytes: cause.actual_bytes.map(long),
            message: cause.message.map(long),
            error: cause.error.map(long),
            exit_status: cause.exit_status,
            upload_stage: cause.upload.map(|fault| fault.stage.into()),
            upload_fault: cause.upload.map(|fault| fault.kind.into()),
            upload_status: cause.upload.and_then(|fault| fault.status).map(i32::from),
            upload_refusal: cause.upload.and_then(|fault| fault.refusal).map(Into::into),
        }
    }
}
