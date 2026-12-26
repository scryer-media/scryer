//! Whether a read is good enough for one title: by what the worker's look at
//! its bytes found, or, where nobody looked, by what its reader said.

use scryer_domain::{OpticalReadEvidence, OpticalTitleEvidence, OpticalTitleVerdict};
use scryer_media_types::DiscMetadata;

use super::refusal::{FILES_FACT, OpticalFactKey, OpticalReason};
use super::titles::UnreadableFiles;

/// Bytes in a sector of a DVD.
const SECTOR_BYTES: u64 = 2048;

/// Why a title is held for its read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadHold {
    /// One of [`FILE_HOLD_REASONS`](super::refusal::FILE_HOLD_REASONS).
    pub reason: OpticalReason,
    /// The files it plays that the reason is about; never empty for a title
    /// that plays any.
    pub files: Vec<String>,
    /// What the look at the bytes found, when that is the reason.
    pub found: Option<OpticalTitleEvidence>,
}

impl ReadHold {
    /// The facts kept beside the reason: the files, and how much is bad and
    /// where the first of it is, as far as that is known.
    pub fn facts_json(&self) -> String {
        let mut facts = serde_json::Map::new();
        facts.insert(FILES_FACT.to_owned(), self.files.clone().into());
        let mut put = |key: OpticalFactKey, value: String| {
            facts.insert(key.code().to_owned(), value.into());
        };
        if let Some(found) = &self.found
            && found.bad_sectors > 0
        {
            put(
                OpticalFactKey::Bytes,
                found.bad_sectors.saturating_mul(SECTOR_BYTES).to_string(),
            );
            put(OpticalFactKey::BadSectors, found.bad_sectors.to_string());
            if let Some(fault) = found.first_fault()
                && let Some(path) = &fault.first_path
            {
                put(OpticalFactKey::FirstBadFile, path.clone());
                put(
                    OpticalFactKey::FirstBadSector,
                    fault.first_sector.to_string(),
                );
            }
        }
        serde_json::Value::Object(facts).to_string()
    }
}

/// How the titles of one read are judged.
pub struct ReadJudge<'a> {
    pub disc: &'a DiscMetadata,
    pub files: UnreadableFiles<'a>,
    /// What the worker's look at the bytes found; `None` when nobody looked.
    pub evidence: Option<OpticalReadEvidence>,
    /// With no evidence, whether the reader vouches for no file at all.
    pub every: bool,
    /// Whether the operator accepted ahead what nobody vouches for.
    pub accepted_ahead: bool,
}

impl ReadJudge<'_> {
    /// Why `disc_title_id` is held for its read; `None` when nothing keeps it,
    /// or the disc has no such title. Only this title's own evidence counts.
    ///
    /// What the evidence vouches for is good whoever read it, unless two
    /// attempts at a file it plays differ: only one of those was looked at.
    /// What it found bad nobody can have accepted ahead. Where it cannot
    /// tell, the title's files are as those of a reader that vouches for
    /// none.
    pub fn hold(&self, disc_title_id: &str) -> Option<ReadHold> {
        let Some(evidence) = &self.evidence else {
            return self.by_reader(disc_title_id, self.every);
        };
        let found = evidence.of(disc_title_id);
        let reason = match found.verdict {
            OpticalTitleVerdict::Vouched => {
                let differing = self
                    .files
                    .played_by(self.disc, disc_title_id, false)
                    .differing;
                return (!differing.is_empty()).then_some(ReadHold {
                    reason: OpticalReason::ReadsDisagree,
                    files: differing,
                    found: None,
                });
            }
            OpticalTitleVerdict::Inconclusive => return self.by_reader(disc_title_id, true),
            OpticalTitleVerdict::Damaged => OpticalReason::DiscUnreadable,
            OpticalTitleVerdict::NotDescrambled => OpticalReason::ReadNotDescrambled,
            OpticalTitleVerdict::Incomplete => OpticalReason::ReadIncompleteTitle,
        };
        let doubts = self.files.played_by(self.disc, disc_title_id, true);
        let named = found
            .faults
            .iter()
            .filter_map(|fault| fault.first_path.clone());
        let mut files: Vec<String> = Vec::new();
        for file in named.chain(doubts.reported).chain(doubts.differing) {
            if !files.contains(&file) {
                files.push(file);
            }
        }
        // It is not known which: it is among those the title plays.
        if files.is_empty() {
            files = doubts.unvouched;
        }
        Some(ReadHold {
            reason,
            files,
            found: Some(found),
        })
    }

    /// Why the title is held by what its reader said of the files it plays.
    fn by_reader(&self, disc_title_id: &str, every: bool) -> Option<ReadHold> {
        self.files
            .played_by(self.disc, disc_title_id, every)
            .hold(self.accepted_ahead)
            .map(|(reason, files)| ReadHold {
                reason,
                files,
                found: None,
            })
    }
}
