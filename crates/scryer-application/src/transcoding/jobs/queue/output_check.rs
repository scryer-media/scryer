//! Refuses a joined file whose tracks differ from the source's, before its
//! digest is stored and it is placed: the source stays as it is.

use std::path::PathBuf;

use super::super::output_check::{CopiedTrack, EdgeFormat, OutputCheck, Verdict, missing_segment};
use super::super::plan::{PlannedSubtitleAction, PlannedTrack};
use super::super::{AssembledFile, AssemblyCheck, TranscodeJob, refusal};
use crate::RefusalFact;

/// What the joined file of `job`'s run is checked against.
pub(super) fn assembly_check(job: &TranscodeJob) -> Option<AssemblyCheck> {
    let timing = job.plan.source_timing.clone()?;
    let worker_edges = job
        .disc
        .as_ref()
        .and_then(|disc| disc.worker_title.as_ref())
        .map(|title| title.source_edges(&timing.track_numbers));
    let tracks = job
        .plan
        .video
        .iter()
        .map(|video| video.stream)
        .chain(job.plan.tracks.iter().map(|track| track.stream()))
        .collect();
    Some(AssemblyCheck {
        check: OutputCheck {
            timing,
            tracks,
            encoded: job.plan.video.as_ref().map(|video| video.stream),
            turn: job.plan.video.as_ref().and_then(|video| video.turn),
        },
        source: PathBuf::from(&job.source_path),
        worker_edges,
        run: job.run,
        copies: copied_tracks(job),
    })
}

/// The joined file's tracks that copy a Matroska source's: those the
/// pass copies as they are, after the encoded video when there is one.
fn copied_tracks(job: &TranscodeJob) -> Vec<CopiedTrack> {
    let Some(timing) = job.plan.source_timing.as_ref() else {
        return Vec::new();
    };
    if timing.edge_format != Some(EdgeFormat::Matroska) {
        return Vec::new();
    }
    let first = usize::from(job.plan.video.is_some());
    job.plan
        .tracks
        .iter()
        .enumerate()
        .filter_map(|(index, track)| {
            let PlannedTrack::Copy {
                stream, subtitle, ..
            } = track
            else {
                return None;
            };
            if subtitle
                .as_ref()
                .is_some_and(|subtitle| subtitle.action != PlannedSubtitleAction::Copy)
            {
                return None;
            }
            Some(CopiedTrack {
                output_index: first + index,
                stream: *stream,
                source_track: *timing.track_numbers.get(stream)?,
            })
        })
        .collect()
}

/// The facts of the first way `file` differs from `job`'s source, or
/// `None` when it matches or nothing shows it differs.
pub(super) fn output_mismatch(
    job: &TranscodeJob,
    file: &AssembledFile,
) -> Option<Vec<RefusalFact>> {
    let segments: Vec<u32> = job
        .ledger
        .held_segments()
        .iter()
        .filter_map(|piece| piece.segment)
        .collect();
    if let Some((missing, count)) = missing_segment(&segments) {
        return Some(vec![
            RefusalFact::new(
                refusal::CHECK_FACT,
                super::super::output_check::TrackCheck::Segments.code(),
            ),
            RefusalFact::new(refusal::SOURCE_VALUE_FACT, missing.to_string()),
            RefusalFact::new(refusal::OUTPUT_VALUE_FACT, count.to_string()),
        ]);
    }
    let tracks = file.tracks.as_deref()?;
    let check = assembly_check(job)?.check;
    let mismatch = match check.verify(tracks, file.source_edges.as_ref()) {
        Verdict::Differs(mismatch) => mismatch,
        _ => file.copy_mismatch.clone()?,
    };
    let mut facts = Vec::with_capacity(4);
    if let Some(stream) = mismatch.stream {
        facts.push(RefusalFact::new(refusal::STREAM_FACT, stream.to_string()));
    }
    facts.push(RefusalFact::new(refusal::CHECK_FACT, mismatch.check.code()));
    facts.push(RefusalFact::new(
        refusal::SOURCE_VALUE_FACT,
        mismatch.source,
    ));
    facts.push(RefusalFact::new(
        refusal::OUTPUT_VALUE_FACT,
        mismatch.output,
    ));
    Some(facts)
}
