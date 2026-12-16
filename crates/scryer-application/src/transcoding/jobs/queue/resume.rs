//! What a starting run keeps of its job's stopped runs, and where it
//! starts. See [`super::super::resume`] for the shape of what is kept.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use tracing::{info, warn};

use super::super::plan::{PassOpus, PassResume, PlannedSourceFormat, PlannedTrack, TranscodePass};
use super::super::resume::{
    CutSide, HeldVideo, OpusGrid, StartedOver, TrackMark, TranscodeResume, resume_point,
    starts_over,
};
use super::super::{
    AssemblySide, AssemblySideEnd, AssemblySideTrack, TranscodeAssembler, TranscodeJob,
    TranscodePiece, refusal,
};
use super::{discard_pieces, remove_scratch_file};
use crate::disk::{Disk, Open};
use crate::transcoding::workers::check_in::WorkerFfmpeg;

/// What a starting run keeps, and where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunStart {
    /// Video segments kept, numbered from 0; the run starts at the next.
    pub kept_segments: u32,
    /// Stopped runs' side streams kept.
    pub kept_sides: usize,
    /// Where the run starts; `None` from the source's start.
    pub resume: Option<PassResume>,
    /// Why what the job held was dropped instead, when it was.
    pub started_over: Option<&'static str>,
}

/// BLAKE3 of what every held piece must have been made with: the pass
/// without where it starts and without its thread count, the executor's
/// ffmpeg, and the source.
pub(crate) fn resume_basis(
    job: &TranscodeJob,
    pass: &TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> String {
    let mut plain = pass.clone();
    plain.resume = None;
    plain.threads = None;
    // Each Opus track's grid is the source's, and where it restarts is the
    // run's own.
    plain.opus.clear();
    let mut hasher = blake3::Hasher::new();
    hasher.update(&serde_json::to_vec(&plain).unwrap_or_default());
    hasher.update(b"\0");
    if let Some(ffmpeg) = ffmpeg {
        hasher.update(
            format!(
                "{:?}/{:?}/{:?}",
                ffmpeg.release, ffmpeg.fork_level, ffmpeg.source
            )
            .as_bytes(),
        );
    }
    hasher.update(b"\0");
    hasher.update(job.source_path.as_bytes());
    hasher.update(&job.source_size.to_le_bytes());
    hasher.finalize().to_hex().to_string()
}

/// The path of a run's side stream upload, as every executor names it.
fn side_part(scratch: &Path, job_id: &str, run: u32) -> PathBuf {
    scratch.join(job_id).join(format!("r{run}-side.part"))
}

/// The name a stopped run's side stream is kept under.
fn cut_side_path(scratch: &Path, job_id: &str, run: u32) -> PathBuf {
    scratch.join(job_id).join(format!("r{run}-cut.mkv"))
}

/// Decide what run `job.run` (already counted) keeps of the job's stopped
/// runs and where it starts, and give `pass` that start.
///
/// Kept: the video segments numbered from 0 with none missing, each from
/// the newest run that made it, and the side stream each stopped run left,
/// up to where every copied track in it can be continued. Everything else
/// the job held is deleted by its recorded path. All of it is dropped, and
/// the run starts over, when it was made with another pass, ffmpeg or
/// source than this run's. A disc job's copy pass keeps nothing.
pub(crate) async fn resume_run(
    assembler: &dyn TranscodeAssembler,
    scratch: Option<&Path>,
    job: &mut TranscodeJob,
    pass: &mut TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> RunStart {
    let run = job.run;
    let prev = run.saturating_sub(1);
    let mut start = RunStart {
        kept_segments: 0,
        kept_sides: 0,
        resume: None,
        started_over: None,
    };
    pass.resume = None;
    pass.opus.clear();
    let basis = resume_basis(job, pass, ffmpeg);
    if job
        .ledger
        .resume
        .as_ref()
        .is_some_and(|prior| prior.basis != basis)
    {
        // Another source, perhaps: its streams are measured again.
        job.ledger.opus_grids = None;
    }
    if pass.remux.is_none() {
        let grids = opus_grids(assembler, job, pass).await;
        pass.opus = grids
            .into_iter()
            .map(|(index, grid)| {
                (
                    index,
                    PassOpus {
                        grid,
                        trim_samples: None,
                        preroll_packets: 0,
                    },
                )
            })
            .collect();
    }
    if pass.remux.is_some() {
        discard_pieces(scratch, job, None).await;
        if let Some(root) = scratch {
            remove_scratch_file(
                Some(root),
                &job.id,
                &side_part(root, &job.id, prev).to_string_lossy(),
            )
            .await;
        }
        job.ledger.resume = None;
        return start;
    }
    let tracks = pass.tracks.len();
    let prior = job.ledger.resume.take();
    let fresh = |started_over| TranscodeResume {
        basis: basis.clone(),
        run,
        starts: vec![None; tracks],
        cuts: Vec::new(),
        started_over,
    };
    let Some(root) = scratch else {
        discard_pieces(scratch, job, None).await;
        job.ledger.resume = Some(fresh(None));
        return start;
    };
    let part = side_part(root, &job.id, prev);
    let same = prior
        .as_ref()
        .is_some_and(|prior| prior.basis == basis && prior.starts.len() == tracks);
    if !same {
        let held = !job.ledger.pieces.is_empty();
        discard_pieces(scratch, job, None).await;
        remove_scratch_file(scratch, &job.id, &part.to_string_lossy()).await;
        let started_over = (held && prior.is_some()).then(|| {
            start.started_over = Some(refusal::RESUME_SETTINGS_CHANGED);
            info!(job_id = %job.id, run, reason = refusal::RESUME_SETTINGS_CHANGED, "a transcode run starts over: what the job held was made with other settings, another ffmpeg or another source");
            StartedOver {
                run,
                reason: refusal::RESUME_SETTINGS_CHANGED.to_string(),
            }
        });
        job.ledger.resume = Some(fresh(started_over.or(prior.and_then(|p| p.started_over))));
        return start;
    }
    let Some(mut held) = prior else {
        return start;
    };

    // The side stream the previous run left, when it stopped before its end.
    if held.run == prev && prev > 0 {
        if let Some(cut) =
            adopt_cut_side(assembler, root, job, pass, &held.starts, prev, &part).await
        {
            held.cuts.push(cut);
        }
    } else {
        remove_scratch_file(scratch, &job.id, &part.to_string_lossy()).await;
    }

    // Video segments from 0 with none missing; any other is deleted.
    let mut chain: Vec<TranscodePiece> = Vec::new();
    for piece in job.ledger.held_segments() {
        if piece.segment != Some(chain.len() as u32) {
            break;
        }
        chain.push(piece.clone());
    }
    let mut times = None;
    while let Some(last) = chain.last() {
        match assembler.segment_times(PathBuf::from(&last.path)).await {
            Ok(span) => {
                times = Some(span);
                break;
            }
            Err(failure) => {
                warn!(job_id = %job.id, path = %last.path, reason = failure.code.as_deref().unwrap_or_default(), detail = %failure.detail, "a held transcode segment could not be read; it is made again");
                chain.pop();
            }
        }
    }
    let first_video_ts = match chain.first() {
        Some(_) if chain.len() == 1 => times.map(|span| span.first_ts),
        Some(first) => assembler
            .segment_times(PathBuf::from(&first.path))
            .await
            .ok()
            .map(|span| span.first_ts),
        None => None,
    };

    // Pieces outside what is kept leave the ledger and the scratch.
    let kept_paths: HashSet<String> = chain
        .iter()
        .map(|piece| piece.path.clone())
        .chain(held.cuts.iter().filter_map(|cut| {
            job.ledger
                .pieces
                .iter()
                .find(|piece| piece.run == cut.run && piece.segment.is_none())
                .map(|piece| piece.path.clone())
        }))
        .collect();
    let (keep, drop): (Vec<TranscodePiece>, Vec<TranscodePiece>) =
        std::mem::take(&mut job.ledger.pieces)
            .into_iter()
            .partition(|piece| kept_paths.contains(&piece.path));
    for piece in drop {
        remove_scratch_file(scratch, &job.id, &piece.path).await;
    }
    job.ledger.pieces = keep;
    held.cuts.retain(|cut| {
        job.ledger
            .pieces
            .iter()
            .any(|piece| piece.run == cut.run && piece.segment.is_none())
    });

    let kept_segments = chain.len() as u32;
    let held_video = times.map(|span| HeldVideo {
        segments: kept_segments,
        first_ts: first_video_ts.unwrap_or(span.first_ts),
        last_ts: span.last_ts,
    });
    let point = resume_point(pass, held_video, &held.cuts);
    for index in 0..pass.tracks.len() {
        if starts_over(pass, index) && point.resume.is_some() {
            info!(job_id = %job.id, run, track = index, "an Opus track of a transcode run is made again from the source's start: its source stream has no measured grid");
        }
    }
    pass.opus = point.opus;
    let starts = point.starts;
    let held_any = point.resume.is_some();
    pass.resume = point.resume;
    start.resume = point.resume;
    start.kept_segments = kept_segments;
    start.kept_sides = held.cuts.len();
    job.confirmed_segments = kept_segments;
    job.ledger.resume = Some(TranscodeResume {
        basis,
        run,
        starts,
        cuts: held.cuts,
        started_over: held.started_over,
    });
    if held_any {
        info!(job_id = %job.id, run, kept_segments, kept_sides = start.kept_sides, seek_cs = start.resume.map_or(0, |r| r.seek_cs), "a transcode run goes on from what earlier runs finished");
    }
    start
}

/// Keep the side stream run `prev` left at `part`, as far as it can be
/// continued, under its kept name; `None` when it holds nothing to keep.
async fn adopt_cut_side(
    assembler: &dyn TranscodeAssembler,
    root: &Path,
    job: &mut TranscodeJob,
    pass: &TranscodePass,
    starts: &[Option<TrackMark>],
    prev: u32,
    part: &Path,
) -> Option<CutSide> {
    let cut = cut_side_path(root, &job.id, prev);
    let cut_text = cut.to_string_lossy().into_owned();
    // A process still writing the part keeps writing the file it opened,
    // under this name; the part's own name is free again.
    if let Err(error) = Disk::process().move_replacing(part, &cut).await {
        if std::io::Error::from(error).kind() != std::io::ErrorKind::NotFound {
            warn!(job_id = %job.id, run = prev, "could not keep a stopped transcode run's side stream");
            remove_scratch_file(Some(root), &job.id, &part.to_string_lossy()).await;
        }
        return None;
    }
    let ends = match assembler.cut_side_ends(cut.clone(), starts.to_vec()).await {
        Ok(ends) => ends,
        Err(failure) => {
            warn!(job_id = %job.id, run = prev, reason = failure.code.as_deref().unwrap_or_default(), detail = %failure.detail, "a stopped transcode run's side stream could not be read; its tracks are made again");
            remove_scratch_file(Some(root), &job.id, &cut_text).await;
            return None;
        }
    };
    let mut track_ends = ends.ends;
    track_ends.resize(pass.tracks.len(), None);
    for (track, end) in track_ends.iter_mut().enumerate() {
        if starts_over(pass, track) {
            *end = None;
        }
    }
    let size = match Disk::process().open(&cut, Open::read()).await {
        Ok(file) => file.metadata().await.map(|meta| meta.len()).ok(),
        Err(_) => None,
    };
    if track_ends.iter().all(Option::is_none) || size.is_none() {
        remove_scratch_file(Some(root), &job.id, &cut_text).await;
        return None;
    }
    job.ledger.pieces.retain(|piece| piece.path != cut_text);
    job.ledger.pieces.push(TranscodePiece {
        run: prev,
        segment: None,
        path: cut_text,
        size: size.unwrap_or_default(),
        crc: None,
        item: None,
    });
    Some(CutSide {
        run: prev,
        starts: starts.to_vec(),
        ends: track_ends,
        first_ts: ends.first_ts,
    })
}

/// The grid of the source stream of each Opus track of `pass`, measured
/// the first time a run of the job starts and kept on its ledger, so every
/// run is placed on the same one. A track whose grid cannot be measured is
/// left out, and is made again from the start in every run.
async fn opus_grids(
    assembler: &dyn TranscodeAssembler,
    job: &mut TranscodeJob,
    pass: &TranscodePass,
) -> BTreeMap<usize, OpusGrid> {
    if let Some(grids) = &job.ledger.opus_grids {
        return grids.clone();
    }
    let opus: Vec<(usize, u32)> = pass
        .tracks
        .iter()
        .enumerate()
        .filter_map(|(index, track)| match track {
            PlannedTrack::Opus { stream, .. } => Some((index, *stream)),
            _ => None,
        })
        .collect();
    let mut grids = BTreeMap::new();
    if opus.is_empty() {
        job.ledger.opus_grids = Some(grids.clone());
        return grids;
    }
    if pass.source_format != PlannedSourceFormat::Matroska {
        info!(job_id = %job.id, tracks = ?opus.iter().map(|(index, _)| *index).collect::<Vec<_>>(), "the Opus tracks of a transcode job are made again from the start after a stop: only a Matroska source's audio packets are read for where a decoder can start");
        job.ledger.opus_grids = Some(grids.clone());
        return grids;
    }
    for (index, stream) in opus {
        match assembler
            .audio_grid(PathBuf::from(&job.source_path), stream)
            .await
        {
            Ok(grid) => {
                grids.insert(index, grid);
            }
            Err(failure) => {
                info!(job_id = %job.id, track = index, stream, reason = failure.code.as_deref().unwrap_or_default(), detail = %failure.detail, "an Opus track of a transcode job is made again from the start after a stop: its source stream's packets give no place a decoder can start");
            }
        }
    }
    job.ledger.opus_grids = Some(grids.clone());
    grids
}

/// The side streams a finished job joins, in order: each kept stopped
/// run's, then the finished run's.
pub(crate) fn assembly_sides(job: &TranscodeJob) -> Vec<AssemblySide> {
    let tracks = job.plan.tracks.len();
    let side_of = |run: u32| {
        job.ledger
            .pieces
            .iter()
            .find(|piece| piece.run == run && piece.segment.is_none())
            .map(|piece| PathBuf::from(&piece.path))
    };
    let Some(resume) = job
        .ledger
        .resume
        .as_ref()
        .filter(|resume| resume.run == job.run)
    else {
        return side_of(job.run)
            .map(|path| AssemblySide::whole(path, tracks as u32))
            .into_iter()
            .collect();
    };
    let mut sides: Vec<AssemblySide> = resume
        .cuts
        .iter()
        .filter_map(|cut| {
            Some(AssemblySide {
                path: side_of(cut.run)?,
                tracks: (0..tracks)
                    .map(|track| AssemblySideTrack {
                        start: cut.starts.get(track).copied().flatten(),
                        end: match cut.ends.get(track).copied().flatten() {
                            Some(end) => AssemblySideEnd::Before(end),
                            None => AssemblySideEnd::Nothing,
                        },
                    })
                    .collect(),
            })
        })
        .collect();
    if let Some(path) = side_of(job.run) {
        sides.push(AssemblySide {
            path,
            tracks: (0..tracks)
                .map(|track| AssemblySideTrack {
                    start: resume.starts.get(track).copied().flatten(),
                    end: AssemblySideEnd::All,
                })
                .collect(),
        });
    }
    sides
}
