//! The joined file's tracks against the source's own timing, before the
//! file is verified and placed.
//!
//! The source side comes from the analysis the plan was composed from, so
//! nothing reads the source again: the container's duration, each stream's
//! own duration where the container states one, and the video's constant
//! frame rate where the analysis measured it as constant. The output side is
//! what the join wrote: each track's packets and its first and last
//! timestamps.
//!
//! The tolerance is the larger of half a second and two frames: a frame of
//! video, or one audio frame (at most about 43 ms), is the timing a pass may
//! legitimately round or trim at either end, while a missing segment or a
//! cut-short pass loses whole seconds.

use std::collections::BTreeMap;

use scryer_media_types::{AnalysisDetails, StreamDetail};
use serde::{Deserialize, Serialize};

/// The least difference, in ns, the check refuses.
const TOLERANCE_NS: f64 = 500_000_000.0;
/// Frames of video the check allows at either end, and in the count.
const TOLERANCE_FRAMES: f64 = 2.0;

/// The source's timing, kept in the plan for the joined file's check.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceTiming {
    /// The source's duration, in ns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ns: Option<u64>,
    /// Each source stream's own duration, in ns, by its index; only those
    /// the container states.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stream_durations_ns: BTreeMap<u32, u64>,
    /// The encoded video's frame duration, in ns, from its declared rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_ns: Option<u64>,
    /// Whether the analysis measured the video's frame timing as constant:
    /// only then are its frames counted against its span.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub constant_frame_rate: bool,
}

impl SourceTiming {
    /// The timing of `source`, whose stream `video` is encoded.
    pub fn of(source: &AnalysisDetails, video: Option<u32>) -> Self {
        let ns = |seconds: f64| {
            (seconds.is_finite() && seconds > 0.0).then(|| (seconds * 1e9).round() as u64)
        };
        let video_stream: Option<&StreamDetail> =
            video.and_then(|index| source.streams.get(index as usize));
        let frame_ns = video_stream
            .and_then(|stream| stream.metadata.declared_frame_rate.as_ref())
            .filter(|rate| rate.numerator > 0 && rate.denominator > 0)
            .map(|rate| (1e9 * rate.denominator as f64 / rate.numerator as f64).round() as u64);
        Self {
            duration_ns: source.duration_seconds.and_then(ns),
            stream_durations_ns: source
                .streams
                .iter()
                .enumerate()
                .filter_map(|(index, stream)| {
                    Some((
                        u32::try_from(index).ok()?,
                        ns(stream.metadata.duration_seconds?)?,
                    ))
                })
                .collect(),
            frame_ns,
            constant_frame_rate: frame_ns.is_some()
                && video_stream.and_then(|stream| stream.metadata.variable_frame_rate)
                    == Some(false),
        }
    }
}

/// What a joined file is checked against: the plan's source timing and the
/// source streams of its tracks, in the join's order.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputCheck {
    pub timing: SourceTiming,
    /// The encoded video's source stream: the joined file's first track.
    pub video: Option<u32>,
    /// The side stream's tracks' source streams, in order after the video.
    pub side: Vec<u32>,
}

/// One track of the joined file, as the join wrote it; times in ns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputTrackTiming {
    pub packets: u64,
    pub first_ns: Option<i64>,
    pub last_ns: Option<i64>,
}

/// A joined track that does not match its source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackMismatch {
    /// The source stream, or `None` when the track count differs.
    pub stream: Option<u32>,
    pub check: &'static str,
    pub source: String,
    pub output: String,
}

/// The joined file holds another number of tracks than the plan.
pub const CHECK_TRACKS: &str = "tracks";
/// The video starts later or earlier than the tracks beside it.
pub const CHECK_START: &str = "start";
/// A track ends earlier or later than its source.
pub const CHECK_END: &str = "end";
/// The video holds more or fewer frames than its span at its constant rate.
pub const CHECK_FRAMES: &str = "frames";

/// Milliseconds, for the facts.
fn ms(ns: f64) -> String {
    format!("{}", (ns / 1e6).round() as i64)
}

impl OutputCheck {
    /// Checks `tracks`, the joined file's tracks in order.
    pub fn verify(&self, tracks: &[OutputTrackTiming]) -> Result<(), TrackMismatch> {
        let expected = usize::from(self.video.is_some()) + self.side.len();
        if tracks.len() != expected {
            return Err(TrackMismatch {
                stream: None,
                check: CHECK_TRACKS,
                source: expected.to_string(),
                output: tracks.len().to_string(),
            });
        }
        let timing = &self.timing;
        let frame = timing.frame_ns.map_or(0.0, |ns| ns as f64);
        let tolerance = TOLERANCE_NS.max(TOLERANCE_FRAMES * frame);
        let (video_track, side_tracks) = match self.video {
            Some(_) => (tracks.first(), &tracks[1..]),
            None => (None, tracks),
        };
        let span = |track: &OutputTrackTiming, last: f64| -> Option<(f64, f64)> {
            Some((track.first_ns? as f64, track.last_ns? as f64 + last))
        };
        // Each side track against its source stream's own duration.
        for (track, &stream) in side_tracks.iter().zip(&self.side) {
            let (Some(source), Some((first, end))) =
                (timing.stream_durations_ns.get(&stream), span(track, 0.0))
            else {
                continue;
            };
            let source = *source as f64;
            if (end - first - source).abs() > tolerance {
                return Err(TrackMismatch {
                    stream: Some(stream),
                    check: CHECK_END,
                    source: ms(source),
                    output: ms(end - first),
                });
            }
        }
        let (Some(stream), Some(track)) = (self.video, video_track) else {
            return Ok(());
        };
        let Some((first, end)) = span(track, frame) else {
            return Err(TrackMismatch {
                stream: Some(stream),
                check: CHECK_FRAMES,
                source: "1".into(),
                output: track.packets.to_string(),
            });
        };
        // The video starts with the tracks the same pass wrote beside it.
        if let Some(side_first) = side_tracks.iter().filter_map(|t| t.first_ns).min() {
            let side_first = side_first as f64;
            if (first - side_first).abs() > tolerance {
                return Err(TrackMismatch {
                    stream: Some(stream),
                    check: CHECK_START,
                    source: ms(side_first),
                    output: ms(first),
                });
            }
        }
        // The video lasts as long as its stream, or else the source.
        let source = timing
            .stream_durations_ns
            .get(&stream)
            .or(timing.duration_ns.as_ref())
            .map(|ns| *ns as f64);
        if let Some(source) = source
            && (end - first - source).abs() > tolerance
        {
            return Err(TrackMismatch {
                stream: Some(stream),
                check: CHECK_END,
                source: ms(source),
                output: ms(end - first),
            });
        }
        // At a constant rate, a frame per frame duration of its span.
        if timing.constant_frame_rate && frame > 0.0 {
            let frames = ((end - first) / frame).round();
            if (track.packets as f64 - frames).abs() > TOLERANCE_FRAMES {
                return Err(TrackMismatch {
                    stream: Some(stream),
                    check: CHECK_FRAMES,
                    source: format!("{frames}"),
                    output: track.packets.to_string(),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 41_666_667.0;

    fn video(packets: u64, first_s: f64) -> OutputTrackTiming {
        OutputTrackTiming {
            packets,
            first_ns: Some((first_s * 1e9) as i64),
            last_ns: Some((first_s * 1e9 + (packets - 1) as f64 * FRAME) as i64),
        }
    }

    fn audio(first_s: f64, last_s: f64) -> OutputTrackTiming {
        OutputTrackTiming {
            packets: 1000,
            first_ns: Some((first_s * 1e9) as i64),
            last_ns: Some((last_s * 1e9) as i64),
        }
    }

    fn check(duration_s: f64, streams: &[(u32, f64)], constant: bool) -> OutputCheck {
        OutputCheck {
            timing: SourceTiming {
                duration_ns: Some((duration_s * 1e9) as u64),
                stream_durations_ns: streams
                    .iter()
                    .map(|&(stream, s)| (stream, (s * 1e9) as u64))
                    .collect(),
                frame_ns: Some(41_666_667),
                constant_frame_rate: constant,
            },
            video: Some(0),
            side: vec![1],
        }
    }

    #[test]
    fn a_whole_output_passes() {
        // 60 s at 24 fps, audio to 60 s.
        let whole = [video(1440, 0.0), audio(0.0, 59.98)];
        assert_eq!(check(60.0, &[], true).verify(&whole), Ok(()));
        assert_eq!(
            check(60.0, &[(0, 60.0), (1, 60.0)], true).verify(&whole),
            Ok(())
        );
        // A frame rounded off either end is within the tolerance.
        assert_eq!(
            check(60.0, &[], true).verify(&[video(1439, 0.0), whole[1]]),
            Ok(())
        );
    }

    #[test]
    fn a_missing_segment_is_refused() {
        // The last 10 s of video were never joined.
        let short = [video(1200, 0.0), audio(0.0, 59.98)];
        let refused = check(60.0, &[], true).verify(&short).unwrap_err();
        assert_eq!((refused.stream, refused.check), (Some(0), CHECK_END));
        assert_eq!(
            (refused.source.as_str(), refused.output.as_str()),
            ("60000", "50000")
        );
        // The first segment missing: the video starts 10 s after its audio.
        let late = [video(1200, 10.0), audio(0.0, 59.98)];
        let refused = check(60.0, &[], true).verify(&late).unwrap_err();
        assert_eq!(
            (refused.check, refused.output.as_str()),
            (CHECK_START, "10000")
        );
        // A middle segment missing: the span is whole but frames are not.
        let mut gap = video(1200, 0.0);
        gap.last_ns = Some((60e9 - FRAME) as i64);
        let refused = check(60.0, &[], true)
            .verify(&[gap, audio(0.0, 59.98)])
            .unwrap_err();
        assert_eq!(
            (
                refused.check,
                refused.source.as_str(),
                refused.output.as_str()
            ),
            (CHECK_FRAMES, "1440", "1200")
        );
        // Without a measured constant rate the frames are not counted.
        assert_eq!(
            check(60.0, &[], false).verify(&[gap, audio(0.0, 59.98)]),
            Ok(())
        );
    }

    #[test]
    fn a_track_is_checked_against_its_own_duration() {
        let cut = [video(1440, 0.0), audio(0.0, 40.0)];
        // Without the audio stream's own duration it is not checked.
        assert_eq!(check(60.0, &[], true).verify(&cut), Ok(()));
        let refused = check(60.0, &[(1, 60.0)], true).verify(&cut).unwrap_err();
        assert_eq!((refused.stream, refused.check), (Some(1), CHECK_END));
        // The video's own duration overrules the source's.
        let longer_audio = [video(1440, 0.0), audio(0.0, 62.0)];
        assert_eq!(
            check(62.0, &[(0, 60.0)], true).verify(&longer_audio),
            Ok(())
        );
    }

    #[test]
    fn another_track_count_or_an_empty_video_is_refused() {
        let refused = check(60.0, &[], true)
            .verify(&[video(1440, 0.0)])
            .unwrap_err();
        assert_eq!(
            (
                refused.stream,
                refused.check,
                refused.source.as_str(),
                refused.output.as_str()
            ),
            (None, CHECK_TRACKS, "2", "1")
        );
        let empty = OutputTrackTiming::default();
        let refused = check(60.0, &[], true)
            .verify(&[empty, audio(0.0, 59.98)])
            .unwrap_err();
        assert_eq!(
            (refused.check, refused.output.as_str()),
            (CHECK_FRAMES, "0")
        );
    }

    #[test]
    fn the_source_timing_comes_from_the_analysis() {
        let mut source = AnalysisDetails::default();
        source.duration_seconds = Some(60.0);
        let mut picture = StreamDetail::default();
        picture.metadata.declared_frame_rate = Some(scryer_media_types::Rational {
            numerator: 24000,
            denominator: 1001,
        });
        picture.metadata.variable_frame_rate = Some(false);
        let mut sound = StreamDetail::default();
        sound.metadata.duration_seconds = Some(59.5);
        source.streams = vec![picture, sound];
        let timing = SourceTiming::of(&source, Some(0));
        assert_eq!(timing.duration_ns, Some(60_000_000_000));
        assert_eq!(
            timing.stream_durations_ns,
            BTreeMap::from([(1, 59_500_000_000)])
        );
        assert_eq!(timing.frame_ns, Some(41_708_333));
        assert!(timing.constant_frame_rate);
        // An unmeasured rate is not counted against.
        source.streams[0].metadata.variable_frame_rate = None;
        assert!(!SourceTiming::of(&source, Some(0)).constant_frame_rate);
    }
}
