//! A disc title its worker makes and encodes itself, in its own scratch,
//! from the copy of the disc it holds. Scryer never has the title's file:
//! what it needs to know of it to plan the encode, to go on after a stop and
//! to check the joined file, the worker measured when it made the file.

use scryer_transcode_link::kept_title::{
    PhaseCheck, PhaseFound, StreamGrid, TitleEdges, TitleFacts, TitleFile, TitleGrid, TitleUse,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::output_check::SourceEdges;
use super::resume::{OpusGrid, PhaseAsk, PhaseMiss, PieceReadFailure};

/// The most answers kept of where a resumed run's decoders start: more than
/// the seeks tried for one start, over the audio tracks of a title.
const MAX_PHASES: usize = 256;

/// What a job's pass is of a title made on its worker.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PassTitle {
    /// The pass makes the title's file.
    Build,
    /// The pass encodes the file, which the worker makes again when it no
    /// longer has it.
    Use(TitleUse),
}

/// The title's file as its worker made it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerTitle {
    /// What every run of the encode reads: a file made again must be this
    /// one, byte for byte.
    pub file: TitleFile,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grids: Vec<StreamGrid>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<TitleEdges>,
    /// Where the runs that went on from held pieces took their decoders to
    /// start, and what the worker found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phases: Vec<AskedPhase>,
}

/// One place a run took a decoder to start at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedPhase {
    pub check: PhaseCheck,
    /// `None` until the worker says that it does not start there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<PhaseFound>,
}

fn opus_grid(grid: &TitleGrid) -> OpusGrid {
    OpusGrid {
        sample_rate: grid.sample_rate,
        spacing: grid.spacing,
        key_offset: grid.key_offset,
        frame: grid.frame,
        first_sample: grid.first_sample,
    }
}

fn title_grid(grid: &OpusGrid) -> TitleGrid {
    TitleGrid {
        sample_rate: grid.sample_rate,
        spacing: grid.spacing,
        key_offset: grid.key_offset,
        frame: grid.frame,
        first_sample: grid.first_sample,
    }
}

/// The check of a run that takes the decoder of `stream` to start on
/// `key_offset`.
pub(crate) fn phase_check(stream: u32, ask: PhaseAsk, key_offset: i64) -> PhaseCheck {
    PhaseCheck {
        stream,
        seek_ms: ask.seek_ms,
        seam_ms: ask.seam_ms,
        grid: title_grid(&ask.grid),
        key_offset,
    }
}

/// Whether both checks are of one stream's decoder after one seek, wherever
/// each took it to start.
fn same_place(one: &PhaseCheck, other: &PhaseCheck) -> bool {
    PhaseCheck {
        key_offset: other.key_offset,
        ..*one
    } == *other
}

impl WorkerTitle {
    pub fn of(facts: &TitleFacts) -> Self {
        Self {
            file: facts.file,
            grids: facts.grids.clone(),
            edges: facts.edges.clone(),
            phases: Vec::new(),
        }
    }

    /// Where the decoder of audio stream `stream` can start.
    pub(crate) fn grid(&self, stream: u32) -> Result<OpusGrid, PieceReadFailure> {
        self.grids
            .iter()
            .find(|entry| entry.stream == stream)
            .map(|entry| opus_grid(&entry.grid))
            .ok_or_else(|| PieceReadFailure {
                code: Some(super::refusal::JobReason::ResumeOpusNoGrid.into()),
                detail: "the title's worker found no grid in the stream".to_string(),
            })
    }

    /// Where the decoder of `stream` starts after `ask`'s seek: as the
    /// worker found when it was asked, else as the stream's grid says, which
    /// the worker checks before it encodes.
    pub(crate) fn phase(&self, stream: u32, ask: PhaseAsk) -> Result<i64, PhaseMiss> {
        let asked = phase_check(stream, ask, ask.grid.key_offset);
        let found = self
            .phases
            .iter()
            .rev()
            .filter(|kept| same_place(&kept.check, &asked))
            .find_map(|kept| kept.found);
        let over = |reason: super::refusal::JobReason, detail: &str| {
            Err(PhaseMiss::StartOver(PieceReadFailure {
                code: Some(reason.into()),
                detail: detail.to_string(),
            }))
        };
        match found {
            None => Ok(ask.grid.key_offset),
            Some(PhaseFound::At { key_offset }) => Ok(key_offset),
            Some(PhaseFound::SeekBefore { ms }) => Err(PhaseMiss::SeekBefore(ms)),
            Some(PhaseFound::NoCues) => over(
                super::refusal::JobReason::ResumeOpusNoCues,
                "the title's file names no place to seek to",
            ),
            Some(PhaseFound::Broken | PhaseFound::Unreadable | PhaseFound::Unknown) => over(
                super::refusal::JobReason::ResumeOpusPhaseBreak,
                "the title's worker found no one phase near the seek",
            ),
        }
    }

    /// A run starts that takes its decoders to start as `checks` say.
    pub(crate) fn ask(&mut self, checks: &[PhaseCheck]) {
        self.phases.retain(|kept| kept.found.is_some());
        self.phases.extend(checks.iter().map(|check| AskedPhase {
            check: *check,
            found: None,
        }));
        let over = self.phases.len().saturating_sub(MAX_PHASES);
        self.phases.drain(..over);
    }

    /// Keep what the worker `found` of the checks of the run that ended, in
    /// their order. `false` when it says nothing a next run could start by:
    /// what the run was told, or another answer for a place already answered,
    /// which would have the run planned again without end.
    pub(crate) fn answer(&mut self, found: &[PhaseFound]) -> bool {
        let (answered, mut asked): (Vec<_>, Vec<_>) = std::mem::take(&mut self.phases)
            .into_iter()
            .partition(|kept| kept.found.is_some());
        if asked.len() != found.len() {
            self.phases = answered;
            self.phases.append(&mut asked);
            return false;
        }
        let mut news = false;
        for (kept, &found) in asked.iter_mut().zip(found) {
            let told = PhaseFound::At {
                key_offset: kept.check.key_offset,
            };
            news |= found != told
                && !answered
                    .iter()
                    .any(|before| same_place(&before.check, &kept.check));
            kept.found = Some(found);
        }
        self.phases = answered;
        self.phases.append(&mut asked);
        news
    }

    /// The edges of the file's tracks by stream, whose container numbers
    /// are `track_numbers`.
    pub(crate) fn source_edges(&self, track_numbers: &BTreeMap<u32, u64>) -> SourceEdges {
        let mut edges = SourceEdges::default();
        for (&stream, number) in track_numbers {
            let Some(track) = self.edges.iter().find(|edges| edges.track == *number) else {
                continue;
            };
            let keep = |into: &mut BTreeMap<u32, i64>, at: Option<i64>| {
                if let Some(at) = at {
                    into.insert(stream, at);
                }
            };
            keep(&mut edges.first_ns, track.first_ns);
            keep(&mut edges.first_key_ns, track.first_key_ns);
            keep(&mut edges.last_ns, track.last_ns);
        }
        edges
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    const GRID: OpusGrid = OpusGrid {
        sample_rate: 48_000,
        spacing: 1_536,
        key_offset: 0,
        frame: 1_536,
        first_sample: 0,
    };

    fn title() -> WorkerTitle {
        WorkerTitle {
            file: TitleFile {
                size: 7,
                blake3: [1; 32],
            },
            grids: vec![StreamGrid {
                stream: 1,
                grid: title_grid(&GRID),
            }],
            edges: vec![TitleEdges {
                track: 2,
                first_ns: Some(5),
                first_key_ns: None,
                last_ns: Some(9),
            }],
            phases: Vec::new(),
        }
    }

    fn ask(seek_ms: i64) -> PhaseAsk {
        PhaseAsk {
            seek_ms,
            seam_ms: 9_000,
            grid: GRID,
        }
    }

    /// A phase is taken from the grid until the worker says otherwise, and
    /// its answer holds for that seek alone.
    #[test]
    fn a_phase_is_the_grids_until_the_worker_answers() {
        let mut title = title();
        assert_eq!(title.grid(1), Ok(GRID));
        assert!(title.grid(2).is_err());
        assert_eq!(title.phase(1, ask(8_000)), Ok(0));
        title.ask(&[phase_check(1, ask(8_000), 0)]);
        assert!(!title.answer(&[]), "an answer per check");
        assert!(title.answer(&[PhaseFound::At { key_offset: 512 }]));
        assert_eq!(title.phase(1, ask(8_000)), Ok(512));
        assert_eq!(title.phase(1, ask(7_000)), Ok(0));
        // The worker finding what it was told is no news: a next run would
        // start the same way.
        title.ask(&[phase_check(1, ask(8_000), 512)]);
        assert!(!title.answer(&[PhaseFound::At { key_offset: 512 }]));
        // Nor is another answer for a place it answered already.
        title.ask(&[phase_check(1, ask(8_000), 512)]);
        assert!(!title.answer(&[PhaseFound::At { key_offset: 0 }]));
        title.ask(&[phase_check(1, ask(6_000), 0)]);
        assert!(title.answer(&[PhaseFound::SeekBefore { ms: 5_500 }]));
        assert_eq!(
            title.phase(1, ask(6_000)),
            Err(PhaseMiss::SeekBefore(5_500))
        );
        title.ask(&[phase_check(1, ask(5_000), 0)]);
        assert!(title.answer(&[PhaseFound::Broken]));
        assert!(matches!(
            title.phase(1, ask(5_000)),
            Err(PhaseMiss::StartOver(_))
        ));
    }

    /// The kept answers are bounded, the newest kept.
    #[test]
    fn answers_are_bounded() {
        let mut title = title();
        for seek in 0..(MAX_PHASES as i64 + 10) {
            title.ask(&[phase_check(1, ask(seek), 0)]);
            assert!(title.answer(&[PhaseFound::NoCues]));
        }
        assert_eq!(title.phases.len(), MAX_PHASES);
        assert_eq!(title.phase(1, ask(0)), Ok(0));
        assert!(title.phase(1, ask(MAX_PHASES as i64)).is_err());
    }

    #[test]
    fn edges_go_by_the_container_numbers() {
        let edges = title().source_edges(&BTreeMap::from([(0, 1), (1, 2)]));
        assert_eq!(edges.first_ns, BTreeMap::from([(1, 5)]));
        assert!(edges.first_key_ns.is_empty());
        assert_eq!(edges.last_ns, BTreeMap::from([(1, 9)]));
    }
}
