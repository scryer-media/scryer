//! What the operator picked in an open disc import and has not started or
//! confirmed yet, a start that waits for the disc to be scanned, and which
//! disc in a drive an import is of.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::optical::optical_codes;
use crate::{
    MediaFacet, OpticalAnswersGiven, OpticalCopyMode, OpticalImportState, OpticalReadPhase,
    OpticalTitleScan,
};

// What was picked for one title of the disc.
optical_codes!(OpticalDraftTitleState {
    // Nothing: a title taken out and put back, or named to be listed.
    Undecided => "undecided",
    // It is imported.
    Chosen => "chosen",
    // It is left out on purpose, and no suggestion chooses it.
    Cleared => "cleared",
    // It is taken out of the import: neither listed as wanted nor read.
    Removed => "removed",
});

// Who picked it.
optical_codes!(OpticalDraftOrigin {
    Operator => "operator",
    // Filled in from what the disc or TheDiscDB says it holds.
    Suggested => "suggested",
});

/// What was picked for one title of the disc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalDraftTitle {
    pub disc_title_id: String,
    pub state: OpticalDraftTitleState,
    pub origin: OpticalDraftOrigin,
    /// The operator asked for it though the disc's list leaves it out.
    pub asked_for: bool,
    /// The episodes it holds, in order; none for a film, or a title that is
    /// not chosen.
    pub episode_ids: Vec<String>,
}

/// How the operator has a title of the disc listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalDraftPieces {
    pub disc_title_id: String,
    /// The chapter each run starts at; none keeps the title whole.
    pub first_chapters: Vec<u32>,
    /// The last chapter of the last run; `None` for the title's own last.
    pub last_chapter: Option<u32>,
}

/// Everything picked in an import that is not started or confirmed yet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpticalDraft {
    pub title_id: Option<String>,
    /// The library title's name, facet and library, read with the draft.
    pub title_name: Option<String>,
    pub title_facet: Option<MediaFacet>,
    pub title_library_id: Option<String>,
    /// `None` is the title's own.
    pub quality_profile_id: Option<String>,
    /// In disc title id order.
    pub titles: Vec<OpticalDraftTitle>,
    /// In disc title id order.
    pub pieces: Vec<OpticalDraftPieces>,
}

impl OpticalDraft {
    /// The draft without its library title, for a caller who may not see
    /// that title's library.
    pub fn without_library_title(self) -> Self {
        Self {
            title_id: None,
            title_name: None,
            title_facet: None,
            title_library_id: None,
            ..self
        }
    }
}

/// The library title and quality profile picked for an import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalDraftTarget {
    pub title_id: Option<String>,
    pub quality_profile_id: Option<String>,
}

/// One change to a draft, written whole or not at all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpticalDraftChange {
    pub target: Option<OpticalDraftTarget>,
    /// The titles that change, each as it is afterwards.
    pub titles: Vec<OpticalDraftTitle>,
    /// Every split, in place of those kept.
    pub pieces: Option<Vec<OpticalDraftPieces>>,
    /// Forget what was answered about files the picked episodes have: they
    /// are another title's.
    pub forget_existing_files: bool,
}

/// A start that goes on once the disc was scanned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalStartWaiting {
    /// The user who started it, whose permissions it goes on with.
    pub by: String,
    pub at: DateTime<Utc>,
    /// What the read copies; `None` leaves it to Scryer.
    pub mode: Option<OpticalCopyMode>,
}

/// A start to keep until the disc was scanned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalStartWait {
    pub id: String,
    pub target: OpticalDraftTarget,
    /// The draft's titles that change, so that those chosen are the start's.
    pub titles: Vec<OpticalDraftTitle>,
    pub answers: Option<OpticalAnswersGiven>,
    pub waiting: OpticalStartWaiting,
}

/// A disc in a drive: `generation` counts the discs the drive's worker has
/// seen in it since `since`, when the worker's process started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalDriveDisc {
    pub worker_id: String,
    pub drive_id: String,
    pub generation: u64,
    pub since: DateTime<Utc>,
}

/// An open or finished import of a disc that is in a drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalDriveImport {
    pub id: String,
    pub worker_id: String,
    pub drive_id: String,
    pub generation: u64,
    pub state: OpticalImportState,
    pub read_phase: OpticalReadPhase,
    pub title_scan: OpticalTitleScan,
}

/// An open import on a drive, as far as it tells which disc it is of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalOpenImportDisc {
    pub worker_id: String,
    pub drive_id: String,
    pub read_phase: OpticalReadPhase,
    pub disc_label: Option<String>,
}

impl OpticalOpenImportDisc {
    /// Whether this import is of the disc its drive holds now, which has
    /// `label`: it holds the drive, or its disc has the same label, letter
    /// for letter. A disc without a label counts as the import's; one with
    /// another label went in after the import's disc left. So a disc taken
    /// out and put back in is still the import's.
    ///
    /// The web app asks the same of the lists it holds, in
    /// `opticalImportIsOfDisc`: both are tested over
    /// `optical_import_of_disc_cases.json`.
    pub fn is_of_disc(&self, label: Option<&str>) -> bool {
        self.read_phase.holds_drive()
            || match (self.disc_label.as_deref(), label) {
                (Some(own), Some(now)) => own == now,
                (None, _) | (_, None) => true,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Case {
        read_phase: String,
        import_label: Option<String>,
        drive_label: Option<String>,
        of_disc: bool,
    }

    #[test]
    fn an_open_import_is_of_the_disc_in_its_drive_as_the_web_app_tells_it() {
        let cases: Vec<Case> =
            scryer_codec::json::from_str(include_str!("optical_import_of_disc_cases.json"))
                .expect("the cases");
        let mut phases = std::collections::HashSet::new();
        for case in &cases {
            let import = OpticalOpenImportDisc {
                worker_id: "worker".into(),
                drive_id: "drive".into(),
                read_phase: OpticalReadPhase::parse(&case.read_phase.to_ascii_lowercase())
                    .expect("a phase"),
                disc_label: case.import_label.clone(),
            };
            phases.insert(import.read_phase.as_str());
            assert_eq!(
                import.is_of_disc(case.drive_label.as_deref()),
                case.of_disc,
                "{} {:?} {:?}",
                case.read_phase,
                case.import_label,
                case.drive_label
            );
        }
        // Every phase there is.
        assert_eq!(phases.len(), 10);
    }
}
