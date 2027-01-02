//! Why the disc reader could not follow a DVD title's navigation, typed.
//!
//! mediaprobe reports each cause as a warning code, a string constant, and
//! analyses store that code. [`DvdNavigationWarning`] is the one conversion
//! from it and back; nothing else compares a DVD code.

use mediaprobe::{DiscTitle, warning};

/// What about a DVD title's navigation the disc reader could not follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DvdNavigationWarning {
    /// The disc's commands choose what the title plays.
    DynamicNavigation,
    /// The title's program chains are not linked in the order its parts list
    /// them.
    ProgramChainsNotLinked,
    /// The title returns to a program chain it has left.
    ProgramChainRevisited,
    /// The title's last program chain links back into the title.
    ProgramChainLoop,
    /// The title has several program chains and camera angles.
    ProgramChainAngles,
    /// The title's program chains differ in streams or subtitle palette.
    ProgramChainStreamsDiffer,
    /// A program chain holds on a still or does not play in order.
    InteractiveProgramChain,
    /// A program chain's commands can change what the title plays.
    ProgramChainCommands,
    /// The title's camera angles are interleaved.
    InterleavedAngles,
    /// A cell holds on a still or runs a command.
    CellNavigation,
}

impl DvdNavigationWarning {
    /// Every warning.
    pub const ALL: [Self; 10] = [
        Self::DynamicNavigation,
        Self::ProgramChainsNotLinked,
        Self::ProgramChainRevisited,
        Self::ProgramChainLoop,
        Self::ProgramChainAngles,
        Self::ProgramChainStreamsDiffer,
        Self::InteractiveProgramChain,
        Self::ProgramChainCommands,
        Self::InterleavedAngles,
        Self::CellNavigation,
    ];

    /// The code mediaprobe reports and a stored analysis holds.
    pub const fn code(self) -> &'static str {
        match self {
            Self::DynamicNavigation => warning::DVD_DYNAMIC_NAVIGATION,
            Self::ProgramChainsNotLinked => warning::DVD_MULTIPLE_PGCS,
            Self::ProgramChainRevisited => warning::DVD_PGC_REVISITED,
            Self::ProgramChainLoop => warning::DVD_PGC_LOOP,
            Self::ProgramChainAngles => warning::DVD_PGC_CHAIN_ANGLES,
            Self::ProgramChainStreamsDiffer => warning::DVD_PGC_STREAMS_DIFFER,
            Self::InteractiveProgramChain => warning::DVD_INTERACTIVE_PGC,
            Self::ProgramChainCommands => warning::DVD_PGC_COMMANDS,
            Self::InterleavedAngles => warning::DVD_INTERLEAVED_ANGLE,
            Self::CellNavigation => warning::DVD_CELL_NAVIGATION,
        }
    }

    /// The warning `code` names; `None` for any other code, one a later
    /// version stored included.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.code() == code)
    }

    /// Whether the title may be the disc's film though nothing is known of
    /// it: its program chains hold content whose play order, and so whose
    /// length, the disc does not give. No other title is then the film for
    /// certain.
    pub const fn blocks_automatic_choice(self) -> bool {
        match self {
            Self::ProgramChainsNotLinked
            | Self::ProgramChainRevisited
            | Self::ProgramChainLoop
            | Self::ProgramChainAngles
            | Self::ProgramChainStreamsDiffer => true,
            Self::DynamicNavigation
            | Self::InteractiveProgramChain
            | Self::ProgramChainCommands
            | Self::InterleavedAngles
            | Self::CellNavigation => false,
        }
    }

    /// The DVD navigation warnings of a disc title, in the order reported.
    pub fn of(title: &DiscTitle) -> impl Iterator<Item = Self> + '_ {
        title
            .report
            .warnings
            .iter()
            .filter_map(|found| Self::from_code(&found.code))
    }
}

/// Whether `code` is one of mediaprobe's DVD codes, by its prefix.
const fn is_dvd_code(code: &str) -> bool {
    matches!(code.as_bytes(), [b'd', b'v', b'd', b'_', ..])
}

const fn same_code(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut at = 0;
    while at < left.len() {
        if left[at] != right[at] {
            return false;
        }
        at += 1;
    }
    true
}

// mediaprobe's codes are string constants, so no `match` can be exhaustive
// over them. This fails the build when mediaprobe lists a DVD code that has
// no variant here.
const _: () = {
    let mut at = 0;
    while at < warning::ALL.len() {
        let code = warning::ALL[at];
        if is_dvd_code(code) {
            let mut known = false;
            let mut nth = 0;
            while nth < DvdNavigationWarning::ALL.len() {
                known |= same_code(code, DvdNavigationWarning::ALL[nth].code());
                nth += 1;
            }
            assert!(known, "a mediaprobe DVD warning code has no variant");
        }
        at += 1;
    }
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dvd_code_of_the_disc_reader_converts_both_ways() {
        let codes: Vec<&str> = warning::ALL
            .iter()
            .copied()
            .filter(|code| code.starts_with("dvd_"))
            .collect();
        assert_eq!(codes.len(), DvdNavigationWarning::ALL.len());
        for code in codes {
            let known = DvdNavigationWarning::from_code(code).expect(code);
            assert_eq!(known.code(), code);
        }
    }

    #[test]
    fn stored_codes_are_spelled_as_released() {
        let codes = DvdNavigationWarning::ALL.map(DvdNavigationWarning::code);
        assert_eq!(
            codes,
            [
                "dvd_dynamic_navigation",
                "dvd_multiple_pgcs",
                "dvd_pgc_revisited",
                "dvd_pgc_loop",
                "dvd_pgc_chain_angles",
                "dvd_pgc_streams_differ",
                "dvd_interactive_pgc",
                "dvd_pgc_commands",
                "dvd_interleaved_angle",
                "dvd_cell_navigation",
            ]
        );
    }

    #[test]
    fn an_unknown_stored_code_is_no_dvd_warning() {
        for code in [
            "",
            "dvd_",
            "dvd_something_later",
            "DVD_PGC_LOOP",
            "bluray_still",
        ] {
            assert_eq!(DvdNavigationWarning::from_code(code), None, "{code}");
        }
    }
}
