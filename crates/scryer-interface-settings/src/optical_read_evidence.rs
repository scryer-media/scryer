//! What a worker's look at the bytes of a disc read found of one title, as
//! `OpticalImportTitle` answers it.

use async_graphql::{Enum, SimpleObject};
use scryer_application::optical::{
    OpticalCheckOutcome, OpticalReadCheck, OpticalReread, OpticalSectorFault, OpticalTitleEvidence,
    OpticalTitleFault, OpticalTitleVerdict, OpticalUndecided,
};
use scryer_interface_media::types::Long;

/// What the checks of a disc read make of one title.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalTitleVerdict", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalTitleVerdictValue {
    /// Every sector it plays was looked at and no check failed: it needs
    /// nobody's acceptance, whichever reader read it.
    Vouched,
    /// Sectors it plays are bad. Held as `OPTICAL_DISC_UNREADABLE`.
    Damaged,
    /// Sectors it plays are still scrambled, or were descrambled wrongly.
    /// Held as `OPTICAL_READ_NOT_DESCRAMBLED`.
    NotDescrambled,
    /// The read's files end before it does. Held as
    /// `OPTICAL_READ_INCOMPLETE_TITLE`.
    Incomplete,
    /// The checks cannot tell; `undecided` says why. Held as
    /// `OPTICAL_READ_UNVOUCHED` unless unvouched files were accepted.
    Inconclusive,
}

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

/// Why the checks of a disc read cannot tell.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReadUndecided", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReadUndecidedValue {
    /// The disc's navigation could not be read.
    NavigationUnread,
    /// The navigation does not say which parts of the disc the title plays.
    CellsUnknown,
    /// The title's set plays more parts than are looked at.
    TooManyCells,
    /// A file it plays was not part of the read.
    FileNotListed,
    /// A file it plays was no longer there to look at, or is not the one that
    /// was looked at.
    FileGone,
    /// Too much of it holds nothing that can be tested.
    TooLittleTested,
    /// The reader missed bytes that the checks did not find.
    ReaderMissedBytes,
    /// The checks ran out of time.
    OutOfTime,
    /// The worker vouches only for what it also decoded.
    NeedsDecode,
    /// The worker did not say, or gave a reason Scryer does not know.
    Unknown,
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

/// What a check of a disc read looks at.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReadCheck", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReadCheckValue {
    /// The files are as long as the title needs.
    Extent,
    /// Each sector is whole and not filled in.
    Packs,
    /// Each sector is where its own numbers say.
    Position,
    /// The disc's navigation leads through the title to its end.
    Chain,
    /// No sector says it is scrambled.
    ScramblingControl,
    /// What was scrambled reads as the streams it should be.
    Descrambled,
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

/// How a check of a disc read ended.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalReadCheckOutcome",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalReadCheckOutcomeValue {
    /// It found nothing wrong.
    Passed,
    /// It found the title bad.
    Failed,
    /// It could not tell for too much of the title.
    Undecided,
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

/// What is wrong with a sector of a disc read.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalSectorFault", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalSectorFaultValue {
    /// The files end before it.
    Missing,
    /// It holds zeros only.
    ZeroFilled,
    /// It does not start as a sector of video does.
    NotAPack,
    /// Its own numbers place it elsewhere on the disc.
    Misplaced,
    /// It is still scrambled.
    StillScrambled,
    /// It was descrambled wrongly.
    DescrambleFailed,
    /// The disc's navigation does not account for it.
    ChainBroken,
    /// The worker named a fault Scryer does not know.
    Unknown,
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

/// What came of reading a disc once more after a check failed.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReread", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalRereadValue {
    /// The bad files came out the same.
    Same,
    /// At least one came out otherwise and took the first one's place.
    Replaced,
    /// The worker's scratch folder had no room for it.
    NoRoom,
    /// The reader did not finish it.
    ReaderFailed,
    /// The worker keeps nothing to compare a second read with.
    NotKept,
    /// The worker named an outcome Scryer does not know.
    Unknown,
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

/// A check that ran on a title, and how it ended.
#[derive(SimpleObject)]
#[graphql(name = "OpticalReadCheckRan")]
pub struct OpticalReadCheckRanPayload {
    /// The check.
    check: OpticalReadCheckValue,
    /// How it ended.
    outcome: OpticalReadCheckOutcomeValue,
}

/// The sectors of a title with one kind of fault, and where the first is.
#[derive(SimpleObject)]
#[graphql(name = "OpticalTitleFault")]
pub struct OpticalTitleFaultPayload {
    /// What is wrong with them.
    kind: OpticalSectorFaultValue,
    /// How many sectors have it.
    sectors: Long,
    /// The disc's file with the first one; null when the worker named none.
    first_file: Option<String>,
    /// The first one, counted in sectors of 2,048 bytes from the start of its
    /// file.
    first_sector: Long,
}

/// A title's scrambled sectors by what they show of the descrambling.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDescrambleCounts")]
pub struct OpticalDescrambleCountsPayload {
    /// Sectors that read as the streams they should be.
    passed: Long,
    /// Sectors that do not.
    failed: Long,
    /// Sectors that hold nothing to test.
    untested: Long,
    /// Sectors in stretches with too few that pass to speak for the rest.
    unproven: Long,
}

/// What the worker's look at the bytes of a disc read found of one title.
/// It decides whether the title is held, whichever reader read the disc.
#[derive(SimpleObject)]
#[graphql(name = "OpticalTitleEvidence")]
pub struct OpticalTitleEvidencePayload {
    /// What the checks make of it.
    verdict: OpticalTitleVerdictValue,
    /// Why the checks cannot tell, with `INCONCLUSIVE`; null otherwise.
    undecided: Option<OpticalReadUndecidedValue>,
    /// The checks that ran, each once.
    checks: Vec<OpticalReadCheckRanPayload>,
    /// The sectors of 2,048 bytes it plays, each counted once.
    expected_sectors: Long,
    /// Those that were there to look at.
    walked_sectors: Long,
    /// Those that are bad.
    bad_sectors: Long,
    /// What is wrong with the bad ones, each kind once.
    faults: Vec<OpticalTitleFaultPayload>,
    /// The one of `faults` the verdict is about, to name first; null when
    /// there are none.
    first_fault: Option<OpticalTitleFaultPayload>,
    /// Its scrambled sectors by what they show of the descrambling.
    descramble: OpticalDescrambleCountsPayload,
    /// What came of reading the disc once more; null when no check failed on
    /// the first read.
    reread: Option<OpticalRereadValue>,
}

fn long(count: u64) -> Long {
    Long(i64::try_from(count).unwrap_or(i64::MAX))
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
