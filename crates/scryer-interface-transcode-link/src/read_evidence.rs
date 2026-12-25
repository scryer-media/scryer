//! The one conversion of a worker's evidence of a disc read into Scryer's
//! terms. A word this build does not know vouches for nothing.
//!
//! Bounded by [`DiscEvidence::validate`], which the report passed when it was
//! decoded: at most 99 title numbers, and 16 checks and faults for each.

use scryer_application::optical::{
    OpticalCheckOutcome, OpticalCheckRan, OpticalDescrambleCounts, OpticalReadCheck,
    OpticalReadEvidence, OpticalReread, OpticalSectorFault, OpticalTitleEvidence,
    OpticalTitleFault, OpticalTitleVerdict, OpticalUndecided,
};
use scryer_application::transcoding::jobs::OpticalReadFile;
use scryer_transcode_link::evidence::{
    CheckKind, CheckOutcome, CheckRan, DiscEvidence, FaultFound, Reread, SectorFault,
    TitleEvidence, TitleVerdict, Undecided,
};

/// `evidence` with each title under every number it goes by, and files named
/// by their path among `files`, the read's files in the order the worker was
/// given them.
pub fn read_evidence(evidence: &DiscEvidence, files: &[OpticalReadFile]) -> OpticalReadEvidence {
    OpticalReadEvidence {
        undecided: evidence.why.map(undecided),
        reread: evidence.reread.map(reread),
        titles: evidence
            .titles
            .iter()
            .flat_map(|title| {
                let found = title_evidence(title, files);
                std::iter::once(title.title)
                    .chain(title.aliases.iter().copied())
                    .map(move |number| OpticalTitleEvidence {
                        title: number,
                        ..found.clone()
                    })
            })
            .collect(),
    }
}

fn title_evidence(title: &TitleEvidence, files: &[OpticalReadFile]) -> OpticalTitleEvidence {
    // A check that failed speaks against the title whatever its verdict says.
    let failed = title
        .checks
        .iter()
        .any(|ran| ran.outcome == CheckOutcome::Failed);
    let verdict = match title.verdict {
        TitleVerdict::Vouched if failed => OpticalTitleVerdict::Inconclusive,
        TitleVerdict::Vouched => OpticalTitleVerdict::Vouched,
        TitleVerdict::Damaged => OpticalTitleVerdict::Damaged,
        TitleVerdict::NotDescrambled => OpticalTitleVerdict::NotDescrambled,
        TitleVerdict::Incomplete => OpticalTitleVerdict::Incomplete,
        TitleVerdict::Inconclusive | TitleVerdict::Unknown => OpticalTitleVerdict::Inconclusive,
    };
    OpticalTitleEvidence {
        title: title.title,
        verdict,
        undecided: (verdict == OpticalTitleVerdict::Inconclusive)
            .then(|| title.why.map_or(OpticalUndecided::Unknown, undecided)),
        checks: checks(&title.checks),
        expected_sectors: title.expected_sectors,
        walked_sectors: title.walked_sectors,
        bad_sectors: title.bad_sectors,
        faults: faults(&title.faults, files),
        descramble: OpticalDescrambleCounts {
            passed: title.descramble.passed,
            failed: title.descramble.failed,
            untested: title.descramble.untested,
            unproven: title.descramble.unproven,
        },
    }
}

/// Each check once, with the worst way it ended. One this build does not know
/// is left out: the verdict carries it.
fn checks(ran: &[CheckRan]) -> Vec<OpticalCheckRan> {
    let gravity = |outcome: OpticalCheckOutcome| match outcome {
        OpticalCheckOutcome::Passed => 0,
        OpticalCheckOutcome::Undecided => 1,
        OpticalCheckOutcome::Failed => 2,
    };
    let mut all: Vec<OpticalCheckRan> = Vec::new();
    for ran in ran {
        let check = match ran.check {
            CheckKind::Extent => OpticalReadCheck::Extent,
            CheckKind::Packs => OpticalReadCheck::Packs,
            CheckKind::Position => OpticalReadCheck::Position,
            CheckKind::Chain => OpticalReadCheck::Chain,
            CheckKind::ScramblingControl => OpticalReadCheck::ScramblingControl,
            CheckKind::Descrambled => OpticalReadCheck::Descrambled,
            CheckKind::Unknown => continue,
        };
        let outcome = match ran.outcome {
            CheckOutcome::Passed => OpticalCheckOutcome::Passed,
            CheckOutcome::Failed => OpticalCheckOutcome::Failed,
            CheckOutcome::Undecided | CheckOutcome::Unknown => OpticalCheckOutcome::Undecided,
        };
        match all.iter_mut().find(|known| known.check == check) {
            Some(known) if gravity(outcome) > gravity(known.outcome) => known.outcome = outcome,
            Some(_) => {}
            None => all.push(OpticalCheckRan { check, outcome }),
        }
    }
    all
}

/// Each kind of fault once: the worker names each at most once.
fn faults(found: &[FaultFound], files: &[OpticalReadFile]) -> Vec<OpticalTitleFault> {
    let mut all: Vec<OpticalTitleFault> = Vec::new();
    for fault in found {
        let kind = match fault.kind {
            SectorFault::Missing => OpticalSectorFault::Missing,
            SectorFault::ZeroFilled => OpticalSectorFault::ZeroFilled,
            SectorFault::NotAPack => OpticalSectorFault::NotAPack,
            SectorFault::Misplaced => OpticalSectorFault::Misplaced,
            SectorFault::StillScrambled => OpticalSectorFault::StillScrambled,
            SectorFault::DescrambleFailed => OpticalSectorFault::DescrambleFailed,
            SectorFault::ChainBroken => OpticalSectorFault::ChainBroken,
            SectorFault::Unknown => OpticalSectorFault::Unknown,
        };
        if all.iter().any(|known| known.kind == kind) {
            continue;
        }
        let file = usize::try_from(fault.first.file)
            .ok()
            .and_then(|index| files.get(index));
        all.push(OpticalTitleFault {
            kind,
            sectors: fault.sectors,
            first_path: file.map(|file| file.path.clone()),
            first_sector: fault.first.sector,
        });
    }
    all
}

fn undecided(why: Undecided) -> OpticalUndecided {
    match why {
        Undecided::NavigationUnread => OpticalUndecided::NavigationUnread,
        Undecided::CellsUnknown => OpticalUndecided::CellsUnknown,
        Undecided::TooManyCells => OpticalUndecided::TooManyCells,
        Undecided::FileNotListed => OpticalUndecided::FileNotListed,
        Undecided::FileGone => OpticalUndecided::FileGone,
        Undecided::TooLittleTested => OpticalUndecided::TooLittleTested,
        Undecided::ReaderMissedBytes => OpticalUndecided::ReaderMissedBytes,
        Undecided::OutOfTime => OpticalUndecided::OutOfTime,
        Undecided::NeedsDecode => OpticalUndecided::NeedsDecode,
        Undecided::Unknown => OpticalUndecided::Unknown,
    }
}

fn reread(outcome: Reread) -> OpticalReread {
    match outcome {
        Reread::Same => OpticalReread::Same,
        Reread::Replaced => OpticalReread::Replaced,
        Reread::NoRoom => OpticalReread::NoRoom,
        Reread::ReaderFailed => OpticalReread::ReaderFailed,
        Reread::NotKept => OpticalReread::NotKept,
        Reread::Unknown => OpticalReread::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_transcode_link::evidence::{DescrambleTests, SectorAt};

    fn title(number: u32, verdict: TitleVerdict) -> TitleEvidence {
        TitleEvidence {
            title: number,
            aliases: Vec::new(),
            verdict,
            why: None,
            checks: Vec::new(),
            expected_sectors: 10,
            walked_sectors: 10,
            bad_sectors: 0,
            faults: Vec::new(),
            descramble: DescrambleTests::default(),
        }
    }

    fn files() -> [OpticalReadFile; 2] {
        ["VIDEO_TS/VTS_01_1.VOB", "VIDEO_TS/VTS_01_2.VOB"].map(|path| OpticalReadFile {
            path: path.into(),
            length: 20_480,
        })
    }

    #[test]
    fn only_a_vouched_title_with_no_failed_check_is_vouched() {
        let ran = |outcome| CheckRan {
            check: CheckKind::Unknown,
            outcome,
        };
        for (verdict, checks, expected) in [
            (TitleVerdict::Vouched, vec![], OpticalTitleVerdict::Vouched),
            (
                TitleVerdict::Vouched,
                vec![ran(CheckOutcome::Failed)],
                OpticalTitleVerdict::Inconclusive,
            ),
            (TitleVerdict::Damaged, vec![], OpticalTitleVerdict::Damaged),
            (
                TitleVerdict::NotDescrambled,
                vec![],
                OpticalTitleVerdict::NotDescrambled,
            ),
            (
                TitleVerdict::Incomplete,
                vec![],
                OpticalTitleVerdict::Incomplete,
            ),
            (
                TitleVerdict::Inconclusive,
                vec![],
                OpticalTitleVerdict::Inconclusive,
            ),
            (
                TitleVerdict::Unknown,
                vec![],
                OpticalTitleVerdict::Inconclusive,
            ),
        ] {
            let evidence = DiscEvidence {
                titles: vec![TitleEvidence {
                    checks,
                    ..title(1, verdict)
                }],
                ..DiscEvidence::default()
            };
            let read = read_evidence(&evidence, &files());
            assert_eq!(read.titles[0].verdict, expected, "{verdict:?}");
            assert_eq!(
                read.titles[0].undecided.is_some(),
                expected == OpticalTitleVerdict::Inconclusive,
                "{verdict:?}"
            );
        }
    }

    #[test]
    fn a_title_is_found_by_each_of_its_numbers_with_where_it_failed() {
        let at = |file, sector| SectorAt { file, sector };
        let evidence = DiscEvidence {
            why: None,
            titles: vec![TitleEvidence {
                aliases: vec![3],
                checks: vec![
                    CheckRan {
                        check: CheckKind::Packs,
                        outcome: CheckOutcome::Passed,
                    },
                    CheckRan {
                        check: CheckKind::Packs,
                        outcome: CheckOutcome::Failed,
                    },
                    CheckRan {
                        check: CheckKind::Chain,
                        outcome: CheckOutcome::Unknown,
                    },
                ],
                bad_sectors: 3,
                faults: vec![
                    FaultFound {
                        kind: SectorFault::ZeroFilled,
                        sectors: 2,
                        first: at(1, 7),
                    },
                    FaultFound {
                        kind: SectorFault::Unknown,
                        sectors: 1,
                        first: at(9, 8),
                    },
                ],
                ..title(1, TitleVerdict::Damaged)
            }],
            files: Vec::new(),
            reread: Some(Reread::Same),
        };
        let read = read_evidence(&evidence, &files());
        assert_eq!(read.reread, Some(OpticalReread::Same));
        for id in ["1", "3"] {
            let title = read.of(id);
            assert_eq!(title.verdict, OpticalTitleVerdict::Damaged);
            assert_eq!(
                title.checks,
                [
                    OpticalCheckRan {
                        check: OpticalReadCheck::Packs,
                        outcome: OpticalCheckOutcome::Failed,
                    },
                    OpticalCheckRan {
                        check: OpticalReadCheck::Chain,
                        outcome: OpticalCheckOutcome::Undecided,
                    },
                ]
            );
            assert_eq!(
                title.faults,
                [
                    OpticalTitleFault {
                        kind: OpticalSectorFault::ZeroFilled,
                        sectors: 2,
                        first_path: Some("VIDEO_TS/VTS_01_2.VOB".into()),
                        first_sector: 7,
                    },
                    // Of a file the read does not have, no path is told.
                    OpticalTitleFault {
                        kind: OpticalSectorFault::Unknown,
                        sectors: 1,
                        first_path: None,
                        first_sector: 8,
                    },
                ]
            );
        }
        assert_eq!(read.of("2").verdict, OpticalTitleVerdict::Inconclusive);
    }
}
