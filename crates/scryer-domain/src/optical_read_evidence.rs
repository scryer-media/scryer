//! What a worker's look at the bytes of a whole-disc read found, title by
//! title. Which reader made the bytes is no part of it: only
//! [`OpticalTitleVerdict::Vouched`] says a title was read whole.
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::DiscTitleId;
use crate::optical::optical_codes;

optical_codes!(
    /// What the checks make of one title.
    OpticalTitleVerdict {
        /// Every sector the title plays was looked at and no check failed.
        Vouched => "vouched",
        /// Sectors it plays are bad.
        Damaged => "damaged",
        /// Sectors it plays are still scrambled, or were descrambled wrongly.
        NotDescrambled => "not_descrambled",
        /// The files end before the title does.
        Incomplete => "incomplete",
        /// The checks cannot tell.
        Inconclusive => "inconclusive",
    }
);

impl OpticalTitleVerdict {
    /// Whether a check found the title bad, which nobody can have accepted
    /// before the read.
    pub const fn failed(self) -> bool {
        match self {
            Self::Damaged | Self::NotDescrambled | Self::Incomplete => true,
            Self::Vouched | Self::Inconclusive => false,
        }
    }

    pub const ALL: [Self; 5] = [
        Self::Vouched,
        Self::Damaged,
        Self::NotDescrambled,
        Self::Incomplete,
        Self::Inconclusive,
    ];
}

optical_codes!(
    /// What a check looks at.
    OpticalReadCheck {
        /// The files are as long as the title needs.
        Extent => "extent",
        /// Each sector is a pack and not filled in.
        Packs => "packs",
        /// Each sector is where its own numbers say.
        Position => "position",
        /// The disc's navigation leads through every cell to its end.
        Chain => "chain",
        /// No sector says it is scrambled.
        ScramblingControl => "scrambling_control",
        /// What was scrambled reads as the streams it should be.
        Descrambled => "descrambled",
    }
);

optical_codes!(
    /// How a check ended.
    OpticalCheckOutcome {
        Passed => "passed",
        Failed => "failed",
        /// It could not tell for too much of the title.
        Undecided => "undecided",
    }
);

optical_codes!(
    /// Why the checks cannot tell.
    OpticalUndecided {
        /// The disc's navigation could not be read.
        NavigationUnread => "navigation_unread",
        /// The navigation does not say which cells the title plays.
        CellsUnknown => "cells_unknown",
        /// The title's set plays more cells than are looked at.
        TooManyCells => "too_many_cells",
        /// A file it plays was not part of the read.
        FileNotListed => "file_not_listed",
        /// A file it plays was no longer there to look at, or is not the one
        /// that was looked at.
        FileGone => "file_gone",
        /// Too much of it holds nothing that can be tested.
        TooLittleTested => "too_little_tested",
        /// The reader missed bytes that the checks did not find.
        ReaderMissedBytes => "reader_missed_bytes",
        /// The checks ran out of time.
        OutOfTime => "out_of_time",
        /// The worker is set to vouch only for what it also decoded.
        NeedsDecode => "needs_decode",
        /// The worker gave a reason this build does not know, or none.
        Unknown => "unknown",
    }
);

optical_codes!(
    /// What is wrong with a sector.
    OpticalSectorFault {
        /// The files end before it.
        Missing => "missing",
        /// It holds zeros only.
        ZeroFilled => "zero_filled",
        /// It does not start with a pack.
        NotAPack => "not_a_pack",
        /// Its own numbers place it elsewhere on the disc.
        Misplaced => "misplaced",
        /// It says it is still scrambled.
        StillScrambled => "still_scrambled",
        /// It says it is clear, and holds no stream it should.
        DescrambleFailed => "descramble_failed",
        /// The disc's navigation does not account for it.
        ChainBroken => "chain_broken",
        /// The worker named a fault this build does not know.
        Unknown => "unknown",
    }
);

optical_codes!(
    /// What came of reading the disc once more after a check failed.
    OpticalReread {
        /// The bad files came out the same.
        Same => "same",
        /// At least one came out otherwise and took the first one's place.
        Replaced => "replaced",
        /// The worker's scratch folder had no room for it.
        NoRoom => "no_room",
        /// The reader did not finish it.
        ReaderFailed => "reader_failed",
        /// The worker keeps nothing to compare a second read with.
        NotKept => "not_kept",
        /// The worker named an outcome this build does not know.
        Unknown => "unknown",
    }
);

/// A check that ran on a title, and how it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpticalCheckRan {
    pub check: OpticalReadCheck,
    pub outcome: OpticalCheckOutcome,
}

/// The sectors of a title with one fault, and where the first is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalTitleFault {
    pub kind: OpticalSectorFault,
    pub sectors: u64,
    /// The first one's file, by its path in the navigation listing; `None`
    /// when the worker named none of the read's files.
    pub first_path: Option<String>,
    /// The first one, counted in sectors of 2,048 bytes from its file's start.
    pub first_sector: u64,
}

/// A title's sectors by what they show of the descrambling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpticalDescrambleCounts {
    pub passed: u64,
    pub failed: u64,
    /// They hold nothing that can be tested.
    pub untested: u64,
    /// Sectors in stretches with too few that pass to speak for the rest.
    pub unproven: u64,
}

/// What the checks found of one title of the disc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalTitleEvidence {
    /// Its number in the disc's title table, from 1.
    pub title: u32,
    pub verdict: OpticalTitleVerdict,
    /// Why the checks cannot tell, with [`OpticalTitleVerdict::Inconclusive`].
    pub undecided: Option<OpticalUndecided>,
    /// Each check once.
    pub checks: Vec<OpticalCheckRan>,
    /// Sectors of 2,048 bytes it plays, each counted once.
    pub expected_sectors: u64,
    /// Those that were there to look at.
    pub walked_sectors: u64,
    pub bad_sectors: u64,
    /// Each kind of fault once.
    pub faults: Vec<OpticalTitleFault>,
    pub descramble: OpticalDescrambleCounts,
}

impl OpticalTitleEvidence {
    /// The evidence of a title that was not looked at.
    pub fn undecided(title: u32, why: OpticalUndecided) -> Self {
        Self {
            title,
            verdict: OpticalTitleVerdict::Inconclusive,
            undecided: Some(why),
            checks: Vec::new(),
            expected_sectors: 0,
            walked_sectors: 0,
            bad_sectors: 0,
            faults: Vec::new(),
            descramble: OpticalDescrambleCounts::default(),
        }
    }

    /// The fault to name first: of the worst kind the verdict is about, or
    /// any there is.
    pub fn first_fault(&self) -> Option<&OpticalTitleFault> {
        let is_why = |fault: &&OpticalTitleFault| match self.verdict {
            OpticalTitleVerdict::Incomplete => fault.kind == OpticalSectorFault::Missing,
            OpticalTitleVerdict::NotDescrambled => matches!(
                fault.kind,
                OpticalSectorFault::StillScrambled | OpticalSectorFault::DescrambleFailed
            ),
            OpticalTitleVerdict::Vouched
            | OpticalTitleVerdict::Damaged
            | OpticalTitleVerdict::Inconclusive => true,
        };
        self.faults.iter().find(is_why).or(self.faults.first())
    }
}

/// What a worker's look at a whole-disc read found. At most one entry for
/// each title of a DVD, of which there are at most 99.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpticalReadEvidence {
    /// Why nothing at all could be looked at.
    pub undecided: Option<OpticalUndecided>,
    /// Set when a check failed on the first read.
    pub reread: Option<OpticalReread>,
    /// Each title once, under each number it has.
    pub titles: Vec<OpticalTitleEvidence>,
}

impl OpticalReadEvidence {
    /// Name each of the disc's titles: one that `disc_title_ids` has and the
    /// evidence leaves out is inconclusive. Evidence of no title at all, which
    /// already vouches for none, stays as it is. Adds at most one entry for
    /// each id.
    pub fn name_every<'a>(&mut self, disc_title_ids: impl IntoIterator<Item = &'a str>) {
        if self.titles.is_empty() {
            return;
        }
        let mut named: BTreeSet<u32> = self.titles.iter().map(|title| title.title).collect();
        let why = self.undecided.unwrap_or(OpticalUndecided::Unknown);
        for number in disc_title_ids.into_iter().filter_map(title_number) {
            if named.insert(number) {
                self.titles
                    .push(OpticalTitleEvidence::undecided(number, why));
            }
        }
    }

    /// What was found of the title `disc_title_id` names, a run of a title's
    /// chapters having its whole title's. One nothing was found of is
    /// inconclusive: silence vouches for nothing.
    pub fn of(&self, disc_title_id: &str) -> OpticalTitleEvidence {
        let number = title_number(disc_title_id);
        number
            .and_then(|number| self.titles.iter().find(|title| title.title == number))
            .cloned()
            .unwrap_or_else(|| {
                OpticalTitleEvidence::undecided(
                    number.unwrap_or_default(),
                    self.undecided.unwrap_or(OpticalUndecided::Unknown),
                )
            })
    }
}

/// The number of the title `disc_title_id` names, or is a part of, as a DVD's
/// are named; `None` for one that is none.
fn title_number(disc_title_id: &str) -> Option<u32> {
    let whole = match DiscTitleId::parse(disc_title_id) {
        DiscTitleId::Whole(id) => id,
        DiscTitleId::PlayItem { parent, .. } | DiscTitleId::Chapters { parent, .. } => parent,
    };
    // Only as a number is written: `00001` is a Blu-ray playlist.
    whole
        .parse::<u32>()
        .ok()
        .filter(|number| *number > 0 && number.to_string() == whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_or_a_run_of_its_chapters_has_its_own_evidence_and_no_other() {
        let evidence = OpticalReadEvidence {
            titles: vec![OpticalTitleEvidence {
                verdict: OpticalTitleVerdict::Vouched,
                undecided: None,
                ..OpticalTitleEvidence::undecided(1, OpticalUndecided::Unknown)
            }],
            ..Default::default()
        };
        for id in ["1", "1.6-10"] {
            assert_eq!(evidence.of(id).verdict, OpticalTitleVerdict::Vouched);
        }
        for id in ["2", "00001", "01", "11.1-2", ""] {
            let of = evidence.of(id);
            assert_eq!(of.verdict, OpticalTitleVerdict::Inconclusive, "{id}");
            assert_eq!(of.undecided, Some(OpticalUndecided::Unknown), "{id}");
        }
        let nothing = OpticalReadEvidence {
            undecided: Some(OpticalUndecided::NavigationUnread),
            ..Default::default()
        };
        assert_eq!(
            nothing.of("1").undecided,
            Some(OpticalUndecided::NavigationUnread)
        );
    }

    #[test]
    fn a_title_the_evidence_leaves_out_is_named_as_not_known() {
        let vouched = OpticalTitleEvidence {
            verdict: OpticalTitleVerdict::Vouched,
            undecided: None,
            ..OpticalTitleEvidence::undecided(2, OpticalUndecided::Unknown)
        };
        let mut evidence = OpticalReadEvidence {
            titles: vec![vouched.clone()],
            ..Default::default()
        };
        evidence.name_every(["1", "2", "2.1-3", "00001", "1"]);
        assert_eq!(
            evidence.titles,
            [
                vouched,
                OpticalTitleEvidence::undecided(1, OpticalUndecided::Unknown)
            ]
        );
        let mut nothing = OpticalReadEvidence::default();
        nothing.name_every(["1"]);
        assert_eq!(nothing, OpticalReadEvidence::default());
    }

    #[test]
    fn every_verdict_reads_back_from_its_code() {
        for verdict in OpticalTitleVerdict::ALL {
            assert_eq!(OpticalTitleVerdict::parse(verdict.as_str()), Some(verdict));
        }
        assert_eq!(OpticalTitleVerdict::parse("blessed"), None);
    }
}
