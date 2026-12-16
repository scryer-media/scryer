//! What a job keeps of its stopped runs, so the next run goes on from
//! there instead of starting over.
//!
//! A run's encoded video is cut into segments; each one it closed is kept.
//! Its side stream (the copied and Opus tracks) is cut wherever the run
//! stopped, and is kept up to the last place each copied track can be
//! continued from. The next run starts at the first missing segment, reads
//! the source again from a little before the earliest place it needs, and
//! its side stream is joined to the kept one at those places.

use serde::{Deserialize, Serialize};

use super::plan::{PassResume, PlannedSourceFormat, PlannedTrack, TranscodePass};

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
    pub reason: String,
}

/// What a job holds for its runs to go on from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeResume {
    /// BLAKE3 of what every held piece must have been made with: the pass
    /// without where it starts, the executor's ffmpeg, and the source.
    #[serde(default)]
    pub basis: String,
    /// The run [`Self::starts`] are of.
    #[serde(default)]
    pub run: u32,
    /// Per side track: where run [`Self::run`] starts it; `None` from the
    /// start.
    #[serde(default)]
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
    /// The join's reason code, when it gave one.
    pub code: Option<String>,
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
}

/// Whether a side track is made again from the source's start in every
/// run, instead of going on from a held piece.
pub fn starts_over(track: &PlannedTrack) -> bool {
    matches!(track, PlannedTrack::Opus { .. })
}

/// Where a run of `pass` starts, given the video segments held and the
/// stopped runs' side streams kept, oldest first.
///
/// Each copied track goes on from the end of the last kept side stream that
/// holds any of it. The video goes on at the next segment, from the first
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
    for (slot, planned) in starts.iter_mut().zip(&pass.tracks) {
        if starts_over(planned) {
            *slot = None;
        }
    }
    let video = video.filter(|held| held.segments > 0);
    let encodes = pass.video.is_some();
    if video.is_none() && starts.iter().all(Option::is_none) {
        return ResumePoint {
            resume: None,
            starts,
        };
    }
    let mut needs: Vec<Option<i64>> = starts.iter().map(|mark| mark.map(TrackMark::ts)).collect();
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
    ResumePoint {
        resume: Some(PassResume {
            seek_cs: u32::try_from(seek_ms / 10).unwrap_or(u32::MAX),
            first_segment: held_video.map_or(0, |held| held.segments),
            trim_us: held_video
                .and_then(|held| u64::try_from(held.last_ts).ok())
                .map(|last| last * 1_000 + TRIM_AFTER_LAST_US),
        }),
        starts,
    }
}

#[cfg(test)]
#[path = "resume_tests.rs"]
mod tests;
