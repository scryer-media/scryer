//! NZBGet's state words, typed once where a reply is read.
//!
//! NZBGet writes each state as an upper-case word; the words are matched
//! without regard to case, as NZBGet's older releases and forks vary. A word
//! outside a table is `None` from `from_wire`, and the caller decides what an
//! unknown word means.

macro_rules! wire_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum $name {
            $($variant),+
        }

        impl $name {
            /// The word as NZBGet writes it.
            #[allow(dead_code, reason = "every table converts both ways; not every caller writes the word")]
            pub(super) fn wire(self) -> &'static str {
                match self {
                    $(Self::$variant => $wire),+
                }
            }

            /// The state a word names, in any case.
            pub(super) fn from_wire(value: &str) -> Option<Self> {
                $(if value.eq_ignore_ascii_case($wire) {
                    return Some(Self::$variant);
                })+
                None
            }
        }
    };
}

wire_enum!(
    /// A post-processing stage (`postqueue` `Stage`, or a `listgroups`
    /// `Status` while a job is in post-processing).
    PpStage {
        PpQueued => "PP_QUEUED",
        LoadingPars => "LOADING_PARS",
        VerifyingSources => "VERIFYING_SOURCES",
        Repairing => "REPAIRING",
        VerifyingRepaired => "VERIFYING_REPAIRED",
        Renaming => "RENAMING",
        Unpacking => "UNPACKING",
        Moving => "MOVING",
        PostUnpackRenaming => "POST_UNPACK_RENAMING",
        ExecutingScript => "EXECUTING_SCRIPT",
        PpFinished => "PP_FINISHED",
        PostDownloadRenaming => "POST_DOWNLOAD_RENAMING",
        QsExecuting => "QS_EXECUTING",
        QsQueued => "QS_QUEUED",
    }
);

impl PpStage {
    /// The stage a queue row shows for a job NZBGet still lists as
    /// downloading. Loading PAR files, a finished job and queue scripts show
    /// none.
    pub(super) fn queue_stage(self) -> Option<scryer_domain::DownloadPostProcessingStage> {
        use scryer_domain::DownloadPostProcessingStage as Stage;
        match self {
            Self::PpQueued => Some(Stage::Queued),
            Self::VerifyingSources | Self::VerifyingRepaired => Some(Stage::Verifying),
            Self::Repairing => Some(Stage::Repairing),
            Self::Renaming | Self::PostUnpackRenaming | Self::PostDownloadRenaming => {
                Some(Stage::Renaming)
            }
            Self::Unpacking => Some(Stage::Unpacking),
            Self::Moving => Some(Stage::Moving),
            Self::ExecutingScript => Some(Stage::ExecutingScript),
            Self::LoadingPars | Self::PpFinished | Self::QsExecuting | Self::QsQueued => None,
        }
    }

    /// Whether NZBGet's post-processing pause holds this stage. PAR work and
    /// post scripts obey it, and a queued job does not start its next stage;
    /// running unpack, move and rename, and queue scripts, do not.
    pub(super) fn obeys_post_pause(self) -> bool {
        match self {
            Self::PpQueued
            | Self::LoadingPars
            | Self::VerifyingSources
            | Self::Repairing
            | Self::VerifyingRepaired
            | Self::ExecutingScript => true,
            Self::Renaming
            | Self::Unpacking
            | Self::Moving
            | Self::PostUnpackRenaming
            | Self::PpFinished
            | Self::PostDownloadRenaming
            | Self::QsExecuting
            | Self::QsQueued => false,
        }
    }

    /// A queue-script stage.
    pub(super) fn is_queue_script(self) -> bool {
        match self {
            Self::QsExecuting | Self::QsQueued => true,
            Self::PpQueued
            | Self::LoadingPars
            | Self::VerifyingSources
            | Self::Repairing
            | Self::VerifyingRepaired
            | Self::Renaming
            | Self::Unpacking
            | Self::Moving
            | Self::PostUnpackRenaming
            | Self::ExecutingScript
            | Self::PpFinished
            | Self::PostDownloadRenaming => false,
        }
    }
}

wire_enum!(
    /// The deprecated `postqueue` stage aliases.
    PostqueueAlias {
        Queued => "QUEUED",
        Finished => "FINISHED",
    }
);

impl PostqueueAlias {
    pub(super) fn stage(self) -> PpStage {
        match self {
            Self::Queued => PpStage::PpQueued,
            Self::Finished => PpStage::PpFinished,
        }
    }
}

wire_enum!(
    /// A `listgroups` `Status` outside post-processing.
    GroupStatus {
        Queued => "QUEUED",
        Paused => "PAUSED",
        Downloading => "DOWNLOADING",
        Fetching => "FETCHING",
    }
);

wire_enum!(
    /// A history entry's `Status`, `KIND/DETAIL`.
    HistoryStatus {
        SuccessAll => "SUCCESS/ALL",
        SuccessUnpack => "SUCCESS/UNPACK",
        SuccessPar => "SUCCESS/PAR",
        SuccessHealth => "SUCCESS/HEALTH",
        SuccessGood => "SUCCESS/GOOD",
        SuccessMark => "SUCCESS/MARK",
        FailurePar => "FAILURE/PAR",
        FailureUnpack => "FAILURE/UNPACK",
        FailureMove => "FAILURE/MOVE",
        FailureHealth => "FAILURE/HEALTH",
        FailureBad => "FAILURE/BAD",
        FailureFetch => "FAILURE/FETCH",
        FailureScan => "FAILURE/SCAN",
        FailureInternalError => "FAILURE/INTERNAL_ERROR",
        WarningDamaged => "WARNING/DAMAGED",
        WarningRepairable => "WARNING/REPAIRABLE",
        WarningHealth => "WARNING/HEALTH",
        WarningSpace => "WARNING/SPACE",
        WarningPassword => "WARNING/PASSWORD",
        WarningScript => "WARNING/SCRIPT",
        WarningSkipped => "WARNING/SKIPPED",
        DeletedManual => "DELETED/MANUAL",
        DeletedDupe => "DELETED/DUPE",
        DeletedGood => "DELETED/GOOD",
        DeletedCopy => "DELETED/COPY",
    }
);

wire_enum!(
    /// `ParStatus`.
    ParStatus {
        None => "NONE",
        Success => "SUCCESS",
        Failure => "FAILURE",
        RepairPossible => "REPAIR_POSSIBLE",
        Manual => "MANUAL",
    }
);

wire_enum!(
    /// `UnpackStatus`.
    UnpackStatus {
        None => "NONE",
        Success => "SUCCESS",
        Failure => "FAILURE",
        Space => "SPACE",
        Password => "PASSWORD",
    }
);

wire_enum!(
    /// `MoveStatus` and `ScriptStatus`.
    StepStatus {
        None => "NONE",
        Success => "SUCCESS",
        Failure => "FAILURE",
    }
);

wire_enum!(
    /// `DeleteStatus`.
    DeleteStatus {
        None => "NONE",
        Manual => "MANUAL",
        Health => "HEALTH",
        Dupe => "DUPE",
        Bad => "BAD",
        Good => "GOOD",
        Copy => "COPY",
        Scan => "SCAN",
    }
);

wire_enum!(
    /// `MarkStatus`.
    MarkStatus {
        None => "NONE",
        Bad => "BAD",
        Good => "GOOD",
        Success => "SUCCESS",
    }
);

wire_enum!(
    /// `UrlStatus`.
    UrlStatus {
        None => "NONE",
        Unknown => "UNKNOWN",
        Success => "SUCCESS",
        Failure => "FAILURE",
        ScanSkipped => "SCAN_SKIPPED",
        ScanFailure => "SCAN_FAILURE",
    }
);

/// NZBGet counts a stage that passed or was skipped as passing.
pub(super) trait StagePasses {
    fn passes(self) -> bool;
}

impl StagePasses for ParStatus {
    fn passes(self) -> bool {
        match self {
            Self::None | Self::Success => true,
            Self::Failure | Self::RepairPossible | Self::Manual => false,
        }
    }
}

impl StagePasses for UnpackStatus {
    fn passes(self) -> bool {
        match self {
            Self::None | Self::Success => true,
            Self::Failure | Self::Space | Self::Password => false,
        }
    }
}

impl StagePasses for StepStatus {
    fn passes(self) -> bool {
        match self {
            Self::None | Self::Success => true,
            Self::Failure => false,
        }
    }
}

impl StagePasses for DeleteStatus {
    fn passes(self) -> bool {
        match self {
            Self::None => true,
            Self::Manual
            | Self::Health
            | Self::Dupe
            | Self::Bad
            | Self::Good
            | Self::Copy
            | Self::Scan => false,
        }
    }
}

/// A history entry whose state words were all read and agree with each
/// other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct HistoryState {
    pub(super) status: HistoryStatus,
    pub(super) par: ParStatus,
    pub(super) unpack: UnpackStatus,
    pub(super) movement: StepStatus,
    pub(super) script: StepStatus,
    pub(super) delete: DeleteStatus,
    pub(super) mark: MarkStatus,
    pub(super) url: UrlStatus,
}
