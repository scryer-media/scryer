use crate::optical_read_evidence::*;
use scryer_application::optical::{
    OpticalCheckOutcome, OpticalReadCheck, OpticalReread, OpticalSectorFault, OpticalTitleEvidence,
    OpticalTitleFault, OpticalTitleVerdict, OpticalUndecided,
};
use scryer_interface_media::types::Long;

impl From<OpticalTitleVerdict> for OpticalTitleVerdictValue {
    fn from(verdict: OpticalTitleVerdict) -> Self {
        match verdict {
            OpticalTitleVerdict::Vouched => Self::Vouched,
            OpticalTitleVerdict::Damaged => Self::Damaged,
            OpticalTitleVerdict::NotDescrambled => Self::NotDescrambled,
            OpticalTitleVerdict::Incomplete => Self::Incomplete,
            OpticalTitleVerdict::Inconclusive => Self::Inconclusive,
        }
    }
}

impl From<OpticalUndecided> for OpticalReadUndecidedValue {
    fn from(why: OpticalUndecided) -> Self {
        match why {
            OpticalUndecided::NavigationUnread => Self::NavigationUnread,
            OpticalUndecided::CellsUnknown => Self::CellsUnknown,
            OpticalUndecided::TooManyCells => Self::TooManyCells,
            OpticalUndecided::FileNotListed => Self::FileNotListed,
            OpticalUndecided::FileGone => Self::FileGone,
            OpticalUndecided::TooLittleTested => Self::TooLittleTested,
            OpticalUndecided::ReaderMissedBytes => Self::ReaderMissedBytes,
            OpticalUndecided::OutOfTime => Self::OutOfTime,
            OpticalUndecided::NeedsDecode => Self::NeedsDecode,
            OpticalUndecided::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalReadCheck> for OpticalReadCheckValue {
    fn from(check: OpticalReadCheck) -> Self {
        match check {
            OpticalReadCheck::Extent => Self::Extent,
            OpticalReadCheck::Packs => Self::Packs,
            OpticalReadCheck::Position => Self::Position,
            OpticalReadCheck::Chain => Self::Chain,
            OpticalReadCheck::ScramblingControl => Self::ScramblingControl,
            OpticalReadCheck::Descrambled => Self::Descrambled,
        }
    }
}

impl From<OpticalCheckOutcome> for OpticalReadCheckOutcomeValue {
    fn from(outcome: OpticalCheckOutcome) -> Self {
        match outcome {
            OpticalCheckOutcome::Passed => Self::Passed,
            OpticalCheckOutcome::Failed => Self::Failed,
            OpticalCheckOutcome::Undecided => Self::Undecided,
        }
    }
}

impl From<OpticalSectorFault> for OpticalSectorFaultValue {
    fn from(fault: OpticalSectorFault) -> Self {
        match fault {
            OpticalSectorFault::Missing => Self::Missing,
            OpticalSectorFault::ZeroFilled => Self::ZeroFilled,
            OpticalSectorFault::NotAPack => Self::NotAPack,
            OpticalSectorFault::Misplaced => Self::Misplaced,
            OpticalSectorFault::StillScrambled => Self::StillScrambled,
            OpticalSectorFault::DescrambleFailed => Self::DescrambleFailed,
            OpticalSectorFault::ChainBroken => Self::ChainBroken,
            OpticalSectorFault::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalReread> for OpticalRereadValue {
    fn from(reread: OpticalReread) -> Self {
        match reread {
            OpticalReread::Same => Self::Same,
            OpticalReread::Replaced => Self::Replaced,
            OpticalReread::NoRoom => Self::NoRoom,
            OpticalReread::ReaderFailed => Self::ReaderFailed,
            OpticalReread::NotKept => Self::NotKept,
            OpticalReread::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalTitleFault> for OpticalTitleFaultPayload {
    fn from(fault: OpticalTitleFault) -> Self {
        Self {
            kind: fault.kind.into(),
            sectors: long(fault.sectors),
            first_file: fault.first_path,
            first_sector: long(fault.first_sector),
        }
    }
}

impl OpticalTitleEvidencePayload {
    pub fn new(found: OpticalTitleEvidence, reread: Option<OpticalReread>) -> Self {
        let first_fault = found.first_fault().cloned().map(Into::into);
        Self {
            first_fault,
            verdict: found.verdict.into(),
            undecided: found.undecided.map(Into::into),
            checks: found
                .checks
                .into_iter()
                .map(|ran| OpticalReadCheckRanPayload {
                    check: ran.check.into(),
                    outcome: ran.outcome.into(),
                })
                .collect(),
            expected_sectors: long(found.expected_sectors),
            walked_sectors: long(found.walked_sectors),
            bad_sectors: long(found.bad_sectors),
            faults: found.faults.into_iter().map(Into::into).collect(),
            descramble: OpticalDescrambleCountsPayload {
                passed: long(found.descramble.passed),
                failed: long(found.descramble.failed),
                untested: long(found.descramble.untested),
                unproven: long(found.descramble.unproven),
            },
            reread: reread.map(Into::into),
        }
    }
}
