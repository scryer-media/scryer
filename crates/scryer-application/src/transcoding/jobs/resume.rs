//! What a job keeps of its stopped runs, so the next run goes on from
//! there instead of starting over.
//!
//! A run's encoded video is cut into segments; each one it closed is kept.
//! Its side stream (the copied and Opus tracks) is cut wherever the run
//! stopped, and is kept up to the last place each copied track can be
//! continued from. The next run starts at the first missing segment, reads
//! the source again from a little before the earliest place it needs, and
//! its side stream is joined to the kept one at those places.

use std::collections::BTreeMap;
use std::path::PathBuf;

use async_trait::async_trait;

use serde::{Deserialize, Serialize};

use crate::reason_codes::StoredReason;

use super::plan::{
    FieldTreatment, PassOpus, PassResume, PlannedSourceFormat, PlannedTrack, TranscodePass,
};

/// How far before the earliest place a run needs it seeks the source: the
/// demuxer lands on a key frame at or before the seek, and the copied
/// tracks' first packets after it are read again and dropped.
const SEEK_MARGIN_MS: i64 = 1_000;
/// The same for an MPEG-TS source, whose seek is by bytes and less exact.
const MPEGTS_SEEK_MARGIN_MS: i64 = 5_000;
/// A video frame is not encoded again when its time is up to this many µs
/// after the last held frame's millisecond: frames are further apart than
/// that, and a held frame's time is rounded to the millisecond.
const TRIM_AFTER_LAST_US: u64 = 501;

/// Opus packets an encoder restarted for a run puts out and drops before
/// the first one it keeps: one second of warm-up at 20 ms a packet.
pub const OPUS_PREROLL_PACKETS: u32 = 50;

/// Where a decoder can start in the source audio stream an Opus track is
/// made from, measured from the stream's own packets once per job and
/// given to every run, the first included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpusGrid {
    pub sample_rate: i64,
    /// Key packets lie at `spacing * k + key_offset` source samples.
    pub spacing: i64,
    pub key_offset: i64,
    /// Source samples per packet.
    pub frame: i64,
    /// The source sample the Opus track's first sample is.
    pub first_sample: i64,
}

impl OpusGrid {
    /// Source samples per 20 ms Opus packet.
    pub fn per_packet(&self) -> i64 {
        self.sample_rate / 50
    }

    /// How many of the track's Opus packets lie before the one at `ts` ms.
    fn packets_before(&self, ts: i64) -> i64 {
        let at = ts as i128 * self.sample_rate as i128 / 1_000 - self.first_sample as i128;
        let per = self.per_packet().max(1) as i128;
        ((at + per / 2).div_euclid(per)).max(0) as i64
    }
}

/// Where a resumed run's decoder of an Opus track's source stream is read
/// for its phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseAsk {
    /// Where the run seeks, in ms on the source's timeline.
    pub seek_ms: i64,
    /// Where the kept part of the Opus track ends, in ms.
    pub seam_ms: i64,
    pub grid: OpusGrid,
}

/// Why no phase was given for a resumed run's decoder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhaseMiss {
    /// A seek before this time, in ms, starts the decoder before a break.
    SeekBefore(i64),
    /// The track is made again from the source's start in this run.
    StartOver(PieceReadFailure),
}

/// A place in one track of a side stream, in the stream's ticks of 1 ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum TrackMark {
    /// The first key packet with this timestamp.
    KeyAt { ts: i64 },
    /// The first packet with this timestamp or a later one.
    From { ts: i64 },
}

impl TrackMark {
    pub fn ts(self) -> i64 {
        match self {
            Self::KeyAt { ts } | Self::From { ts } => ts,
        }
    }
}

/// The side stream of a run that stopped, as far as it is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutSide {
    pub run: u32,
    /// Per side track, in the plan's order: where the run started it;
    /// `None` from the start.
    pub starts: Vec<Option<TrackMark>>,
    /// Per side track: the piece keeps the track's packets before this
    /// place, and the next run starts the track there. `None`: the piece
    /// keeps nothing of the track.
    pub ends: Vec<Option<TrackMark>>,
    /// The earliest packet time in its first cluster: about where the
    /// source starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_ts: Option<i64>,
}

/// Why a job's held pieces were dropped and its next run started over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartedOver {
    /// The run that started over.
    pub run: u32,
    /// A `TRANSCODE_JOB_RESUME_*` code.
    pub reason: crate::reason_codes::StoredReason<super::refusal::JobReason>,
}

/// What a job holds for its runs to go on from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeResume {
    /// BLAKE3 of what every held piece must have been made with: the pass
    /// without where it starts, the executor's ffmpeg, and the source.
    pub basis: String,
    /// The run [`Self::starts`] are of.
    pub run: u32,
    /// Per side track: where run [`Self::run`] starts it; `None` from the
    /// start.
    pub starts: Vec<Option<TrackMark>>,
    /// The cut side streams kept, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<CutSide>,
    /// The last time held pieces were dropped instead of continued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_over: Option<StartedOver>,
}

/// Where each track of a stopped run's side stream ends, as read from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutSideEnds {
    /// Per side track, numbered from 1 in the plan's order; see
    /// [`CutSide::ends`].
    pub ends: Vec<Option<TrackMark>>,
    /// The earliest packet time in the stream's first cluster.
    pub first_ts: Option<i64>,
}

/// The first and latest frame time of a held video segment, in ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentTimes {
    pub first_ts: i64,
    pub last_ts: i64,
}

/// Why a held piece could not be read for where it ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceReadFailure {
    /// The reason, when there is one.
    pub code: Option<StoredReason<super::refusal::PieceReason>>,
    pub detail: String,
}

/// The video segments a job holds, numbered from 0 with none missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldVideo {
    pub segments: u32,
    /// The first frame time of segment 0, in ms.
    pub first_ts: i64,
    /// The latest frame time of the last segment, in ms.
    pub last_ts: i64,
}

/// Where a run starts that goes on from held pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResumePoint {
    /// `None`: nothing is held, and the run reads from the source's start.
    pub resume: Option<PassResume>,
    /// Per side track, in the plan's order: where the run starts it;
    /// `None` from its start.
    pub starts: Vec<Option<TrackMark>>,
    /// The pass's Opus tracks by side track index: each one's grid, and
    /// where its encoder restarts when the run goes on.
    pub opus: BTreeMap<usize, PassOpus>,
    /// The time, in ms on the source's timeline, that a seek of 0 lands
    /// on, when the run seeks.
    pub origin_ms: Option<i64>,
}

/// Whether side track `index` of `pass` is made again from the source's
/// start in every run, instead of going on from a held piece: an Opus
/// track whose source stream has no measured grid, and a track an Expert
/// profile's audio arguments encode, whose encoder is not known to start
/// again on any grid.
pub fn starts_over(pass: &TranscodePass, index: usize) -> bool {
    match pass.tracks.get(index) {
        Some(PlannedTrack::Opus { .. }) => !pass.opus.contains_key(&index),
        Some(PlannedTrack::Audio { .. }) => true,
        _ => false,
    }
}

/// Where a run of `pass` starts, given the video segments held and the
/// stopped runs' side streams kept, oldest first.
///
/// Each copied track goes on from the end of the last kept side stream that
/// holds any of it. An Opus track with a grid goes on there too: its
/// encoder restarts [`OPUS_PREROLL_PACKETS`] before that packet, on the
/// source sample that packet's place in the track names, and drops what it
/// makes before it. The video goes on at the next segment, from the first
/// frame after the last held one. The source is read from a little before
/// the earliest of those places, counted from the source's start, which is
/// taken as the earliest packet time held; it is read from the start when a
/// track starts over, or when the video is encoded and no segment is held.
pub fn resume_point(
    pass: &TranscodePass,
    video: Option<HeldVideo>,
    cuts: &[CutSide],
) -> ResumePoint {
    let mut starts: Vec<Option<TrackMark>> = vec![None; pass.tracks.len()];
    for cut in cuts {
        for (slot, end) in starts.iter_mut().zip(&cut.ends) {
            if end.is_some() {
                *slot = *end;
            }
        }
    }
    for (index, slot) in starts.iter_mut().enumerate() {
        if starts_over(pass, index) {
            *slot = None;
        }
    }
    // Every run is given each Opus track's grid; a run that goes on is
    // also given where its encoder restarts.
    let mut opus: BTreeMap<usize, PassOpus> = pass
        .opus
        .iter()
        .map(|(index, entry)| {
            (
                *index,
                PassOpus {
                    grid: entry.grid,
                    trim_samples: None,
                    preroll_packets: 0,
                },
            )
        })
        .collect();
    let mut needs: Vec<Option<i64>> = starts.iter().map(|mark| mark.map(TrackMark::ts)).collect();
    for (index, entry) in opus.iter_mut() {
        let Some(mark) = starts.get(*index).copied().flatten() else {
            continue;
        };
        let grid = entry.grid;
        let kept = grid.packets_before(mark.ts());
        let preroll = i64::from(OPUS_PREROLL_PACKETS).min(kept);
        let trim = grid.first_sample + (kept - preroll) * grid.per_packet();
        entry.trim_samples = Some(trim);
        entry.preroll_packets = preroll as u32;
        if let Some(need) = needs.get_mut(*index) {
            *need = Some((trim as i128 * 1_000 / grid.sample_rate.max(1) as i128) as i64);
        }
    }
    let video = video.filter(|held| held.segments > 0);
    let encodes = pass.video.is_some();
    if video.is_none() && starts.iter().all(Option::is_none) {
        return ResumePoint {
            resume: None,
            starts,
            opus,
            origin_ms: None,
        };
    }
    if encodes {
        needs.push(video.map(|held| held.last_ts));
    }
    let origin = video
        .map(|held| held.first_ts)
        .into_iter()
        .chain(cuts.iter().filter_map(|cut| cut.first_ts))
        .min();
    let margin = if pass.source_format == PlannedSourceFormat::Mpegts {
        MPEGTS_SEEK_MARGIN_MS
    } else {
        SEEK_MARGIN_MS
    };
    let seek_ms = match (needs.into_iter().collect::<Option<Vec<i64>>>(), origin) {
        (Some(needs), Some(origin)) => needs
            .into_iter()
            .min()
            .map_or(0, |earliest| (earliest - margin - origin).max(0)),
        _ => 0,
    };
    let held_video = video.filter(|_| encodes);
    let trim_us = held_video
        .and_then(|held| u64::try_from(held.last_ts).ok())
        .map(|last| last * 1_000 + TRIM_AFTER_LAST_US);
    // Film's rate moves a frame, so its source is read from before the trim
    // by as much, counted from the picture's first frame. The margin covers
    // that unless the picture starts well after the source does.
    let film_rate = pass
        .video
        .as_ref()
        .and_then(|video| video.fields)
        .and_then(|fields| fields.known());
    let seek_ms = match (film_rate, trim_us) {
        (Some(FieldTreatment::FilmRate { first_frame_us }), Some(trim)) => {
            let latest = trim
                .saturating_sub(first_frame_us)
                .saturating_sub(scryer_transcode_command::FILM_RATE_REACH_US);
            seek_ms.min(i64::try_from(latest / 1_000).unwrap_or(i64::MAX))
        }
        _ => seek_ms,
    };
    ResumePoint {
        resume: Some(PassResume {
            seek_cs: u32::try_from(seek_ms / 10).unwrap_or(u32::MAX),
            first_segment: held_video.map_or(0, |held| held.segments),
            trim_us,
        }),
        starts,
        opus,
        origin_ms: origin,
    }
}

/// How many times a run's seek is moved earlier for its Opus tracks'
/// decoders before the tracks that still ask are made again instead.
const PHASE_ROUNDS: usize = 8;
/// How far a run's seek is moved earlier at most for its Opus tracks'
/// decoders, in ms.
const MAX_SEEK_BACK_MS: i64 = 30_000;

/// What reads the phase of a resumed run's Opus decoder from the source.
#[async_trait]
pub trait PhaseReader: Send + Sync {
    async fn phase(&self, source: PathBuf, stream: u32, ask: PhaseAsk) -> Result<i64, PhaseMiss>;
}

#[async_trait]
impl<'a> PhaseReader for &'a (dyn super::TranscodeAssembler + 'a) {
    async fn phase(&self, source: PathBuf, stream: u32, ask: PhaseAsk) -> Result<i64, PhaseMiss> {
        self.audio_phase(source, stream, ask).await
    }
}

/// Where the run starts, with each resumed Opus track's decoder placed on
/// the phase its source packets have near the seek. The seek moves earlier
/// while a track's decoder could start on either side of a break; a track
/// whose packets give no one phase within reach is made again from the
/// source's start in this run, and its kept parts are left out.
///
/// Returns the point, and each track made again with why.
pub async fn place_opus_tracks(
    reader: &(dyn PhaseReader + '_),
    source: &str,
    pass: &mut TranscodePass,
    video: Option<HeldVideo>,
    cuts: &mut [CutSide],
) -> (ResumePoint, Vec<(usize, PieceReadFailure)>) {
    let streams: BTreeMap<usize, u32> = pass
        .tracks
        .iter()
        .enumerate()
        .filter_map(|(index, track)| match track {
            PlannedTrack::Opus { stream, .. } => Some((index, *stream)),
            _ => None,
        })
        .collect();
    let mut point = resume_point(pass, video, cuts);
    let first_seek = point.resume.map(|resume| resume.seek_cs);
    let mut rounds = 0;
    let mut started_over: Vec<(usize, PieceReadFailure)> = Vec::new();
    loop {
        let (Some(mut resume), Some(origin)) = (point.resume, point.origin_ms) else {
            return (point, started_over);
        };
        // From the source's first packet the decoder starts where the
        // track's own grid was measured.
        if resume.seek_cs == 0 {
            return (point, started_over);
        }
        let seek_ms = origin + i64::from(resume.seek_cs) * 10;
        let mut earlier: Option<i64> = None;
        let mut asking: Vec<usize> = Vec::new();
        let mut over: Vec<(usize, PieceReadFailure)> = Vec::new();
        for (index, entry) in point.opus.iter_mut() {
            let (Some(_), Some(mark), Some(stream)) = (
                entry.trim_samples,
                point.starts.get(*index).copied().flatten(),
                streams.get(index),
            ) else {
                continue;
            };
            let ask = PhaseAsk {
                seek_ms,
                seam_ms: mark.ts(),
                grid: entry.grid,
            };
            match reader.phase(PathBuf::from(source), *stream, ask).await {
                Ok(key_offset) => entry.grid.key_offset = key_offset,
                Err(PhaseMiss::SeekBefore(before)) => {
                    earlier = Some(earlier.map_or(before, |at| at.min(before)));
                    asking.push(*index);
                }
                Err(PhaseMiss::StartOver(failure)) => over.push((*index, failure)),
            }
        }
        rounds += 1;
        if over.is_empty()
            && let Some(before) = earlier
        {
            let target = (before - 1 - origin).div_euclid(10).max(0);
            let back = first_seek.map_or(0, |cs| (i64::from(cs) - target) * 10);
            if target < i64::from(resume.seek_cs)
                && back <= MAX_SEEK_BACK_MS
                && rounds < PHASE_ROUNDS
            {
                resume.seek_cs = u32::try_from(target).unwrap_or(0);
                point.resume = Some(resume);
                continue;
            }
            over.extend(asking.into_iter().map(|index| {
                (
                    index,
                    PieceReadFailure {
                        code: Some(super::refusal::JobReason::ResumeOpusPhaseBreak.into()),
                        detail: "no seek within reach starts the decoder on one phase".to_string(),
                    },
                )
            }));
        }
        if over.is_empty() {
            return (point, started_over);
        }
        for (index, failure) in over {
            pass.opus.remove(&index);
            for cut in cuts.iter_mut() {
                if let Some(end) = cut.ends.get_mut(index) {
                    *end = None;
                }
            }
            started_over.push((index, failure));
        }
        point = resume_point(pass, video, cuts);
    }
}

#[cfg(all(test, unit_test_group = "9"))]
#[path = "resume_tests.rs"]
mod tests;
