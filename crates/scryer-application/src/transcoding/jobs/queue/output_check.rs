//! Refuses a joined file whose tracks do not match the source's timing,
//! before its digest is stored and it is placed: the source stays as it is.

use super::super::output_check::OutputCheck;
use super::super::{AssembledFile, TranscodeJob, refusal};
use crate::RefusalFact;

/// The facts of the first track of `file` that does not match `job`'s
/// source, or `None` when every track does or nothing can be checked.
pub(super) fn output_mismatch(
    job: &TranscodeJob,
    file: &AssembledFile,
) -> Option<Vec<RefusalFact>> {
    let tracks = file.tracks.as_deref()?;
    let timing = job.plan.source_timing.clone()?;
    let check = OutputCheck {
        timing,
        video: job.plan.video.as_ref().map(|video| video.stream),
        side: job.plan.tracks.iter().map(|track| track.stream()).collect(),
    };
    let mismatch = check.verify(tracks).err()?;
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
