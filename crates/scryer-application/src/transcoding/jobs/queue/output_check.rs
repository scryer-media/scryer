//! Refuses a joined file whose tracks differ from the source's, before its
//! digest is stored and it is placed: the source stays as it is.

use std::path::PathBuf;

use super::super::output_check::{OutputCheck, Verdict, missing_segment};
use super::super::{AssembledFile, AssemblyCheck, TranscodeJob, refusal};
use crate::RefusalFact;

/// What the joined file of `job`'s run is checked against.
pub(super) fn assembly_check(job: &TranscodeJob) -> Option<AssemblyCheck> {
    let timing = job.plan.source_timing.clone()?;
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
        },
        source: PathBuf::from(&job.source_path),
    })
}

/// The facts of the first way `file` differs from `job`'s source, or
/// `None` when it matches or nothing shows it differs.
pub(super) fn output_mismatch(
    job: &TranscodeJob,
    file: &AssembledFile,
) -> Option<Vec<RefusalFact>> {
    let segments: Vec<u32> = job
        .ledger
        .video_segments(job.run)
        .iter()
        .filter_map(|piece| piece.segment)
        .collect();
    if let Some((missing, count)) = missing_segment(&segments) {
        return Some(vec![
            RefusalFact::new(
                refusal::CHECK_FACT,
                super::super::output_check::CHECK_SEGMENTS,
            ),
            RefusalFact::new(refusal::SOURCE_VALUE_FACT, missing.to_string()),
            RefusalFact::new(refusal::OUTPUT_VALUE_FACT, count.to_string()),
        ]);
    }
    let tracks = file.tracks.as_deref()?;
    let check = assembly_check(job)?.check;
    let Verdict::Differs(mismatch) = check.verify(tracks, file.source_edges.as_ref()) else {
        return None;
    };
    let mut facts = Vec::with_capacity(4);
    if let Some(stream) = mismatch.stream {
        facts.push(RefusalFact::new(refusal::STREAM_FACT, stream.to_string()));
    }
    facts.push(RefusalFact::new(refusal::CHECK_FACT, mismatch.check));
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
