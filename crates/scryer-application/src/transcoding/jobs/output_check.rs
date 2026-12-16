//! The joined file's tracks against the source's own, before the file is
//! verified and placed. A track fails only on evidence that it differs from
//! its source; where the evidence is not at hand, it passes.
//!
//! The first test needs no read of the source: it uses the analysis the
//! plan was composed from (the container's duration, and each stream's own
//! duration where the container states one). When that test would fail on a
//! fact the source does not state for the stream itself (a video ending
//! before the container's duration, which is its longest track; a track
//! starting apart from the others), the start and end of each track are
//! read from a Matroska source's head and tail ([`SourceEdges`]) and the
//! check is made again against those. Without them, nothing fails.
//!
//! Times are compared from each file's own earliest track start, so a pass
//! that moves the whole timeline (as FFmpeg does to start it at zero) still
//! matches. The tolerance is the larger of half a second and two frames: a
//! frame of video, or one audio frame (at most about 43 ms), is the timing a
//! pass may round or trim at either end, while a missing segment or a
//! cut-short pass loses whole seconds.

use std::collections::{BTreeMap, BTreeSet};

use scryer_media_types::{AnalysisDetails, StreamIdSource, StreamKind};
use serde::{Deserialize, Serialize};

/// The least difference, in ns, the check refuses.
const TOLERANCE_NS: f64 = 500_000_000.0;
/// Frames of video the check allows at either end.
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
    /// The main video's frame duration, in ns, from its declared rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_ns: Option<u64>,
    /// The source's video streams, by index.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub video_streams: BTreeSet<u32>,
    /// The source's subtitle streams, by index: sparse, so a cheap test
    /// never judges where they start or end.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub subtitle_streams: BTreeSet<u32>,
    /// Each stream's Matroska track number, for a Matroska source: what
    /// the source's head and tail are read by. Empty for other sources.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub track_numbers: BTreeMap<u32, u64>,
}

impl SourceTiming {
    /// The timing of `source`, whose stream `video` is its main video.
    pub fn of(source: &AnalysisDetails, video: Option<u32>) -> Self {
        let ns = |seconds: f64| {
            (seconds.is_finite() && seconds > 0.0).then(|| (seconds * 1e9).round() as u64)
        };
        let frame_ns = video
            .and_then(|index| source.streams.get(index as usize))
            .and_then(|stream| stream.metadata.declared_frame_rate.as_ref())
            .filter(|rate| rate.numerator > 0 && rate.denominator > 0)
            .map(|rate| (1e9 * rate.denominator as f64 / rate.numerator as f64).round() as u64);
        let matroska = source.container_format.as_deref().is_some_and(|format| {
            format.eq_ignore_ascii_case("matroska") || format.eq_ignore_ascii_case("webm")
        });
        let indexed = || {
            source
                .streams
                .iter()
                .enumerate()
                .filter_map(|(index, stream)| Some((u32::try_from(index).ok()?, stream)))
        };
        Self {
            duration_ns: source.duration_seconds.and_then(ns),
            stream_durations_ns: indexed()
                .filter_map(|(index, stream)| Some((index, ns(stream.metadata.duration_seconds?)?)))
                .collect(),
            frame_ns,
            video_streams: indexed()
                .filter(|(_, stream)| stream.kind == StreamKind::Video)
                .map(|(index, _)| index)
                .collect(),
            subtitle_streams: indexed()
                .filter(|(_, stream)| stream.kind == StreamKind::Subtitle)
                .map(|(index, _)| index)
                .collect(),
            track_numbers: indexed()
                .filter(|_| matroska)
                .filter(|(_, stream)| stream.metadata.id_source == Some(StreamIdSource::Container))
                .filter_map(|(index, stream)| {
                    Some((index, stream.metadata.id.as_deref()?.parse().ok()?))
                })
                .collect(),
        }
    }
}

/// What a joined file is checked against: the plan's source timing and the
/// source stream of each of the file's tracks, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputCheck {
    pub timing: SourceTiming,
    pub tracks: Vec<u32>,
}

/// One track of the joined file, as the join wrote it; times in ns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputTrackTiming {
    pub packets: u64,
    pub first_ns: Option<i64>,
    pub last_ns: Option<i64>,
}

/// Each source stream's first and last block timestamps, in ns, as read
/// from the source's head and tail; only the streams that read settled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceEdges {
    pub first_ns: BTreeMap<u32, i64>,
    pub last_ns: BTreeMap<u32, i64>,
}

/// A joined track that differs from its source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackMismatch {
    /// The source stream, or `None` when the track count differs.
    pub stream: Option<u32>,
    pub check: &'static str,
    pub source: String,
    pub output: String,
}

/// What the check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Matches,
    Differs(TrackMismatch),
    /// The first test would fail on a fact the source does not state for
    /// the stream: settle it from [`SourceEdges`].
    NeedsSource,
}

/// The joined file holds another number of tracks than the plan.
pub const CHECK_TRACKS: &str = "tracks";
/// A track starts apart from where it starts in the source.
pub const CHECK_START: &str = "start";
/// A track ends earlier or later than in the source.
pub const CHECK_END: &str = "end";
/// A video track holds no frames.
pub const CHECK_PACKETS: &str = "packets";
/// The run's video segments are not all in the join.
pub const CHECK_SEGMENTS: &str = "segments";

/// Milliseconds, for the facts.
fn ms(ns: f64) -> String {
    format!("{}", (ns / 1e6).round() as i64)
}

impl OutputCheck {
    /// Checks `tracks`, the joined file's tracks in order, with `edges`
    /// when the source's head and tail were read.
    pub fn verify(&self, tracks: &[OutputTrackTiming], edges: Option<&SourceEdges>) -> Verdict {
        if tracks.len() != self.tracks.len() {
            return Verdict::Differs(TrackMismatch {
                stream: None,
                check: CHECK_TRACKS,
                source: self.tracks.len().to_string(),
                output: tracks.len().to_string(),
            });
        }
        let timing = &self.timing;
        let frame = timing.frame_ns.map_or(0.0, |ns| ns as f64);
        let tolerance = TOLERANCE_NS.max(TOLERANCE_FRAMES * frame);
        let differs = |stream, check, source: f64, output: f64| {
            Verdict::Differs(TrackMismatch {
                stream: Some(stream),
                check,
                source: ms(source),
                output: ms(output),
            })
        };
        let Some(out_min) = tracks.iter().filter_map(|t| t.first_ns).min() else {
            return Verdict::Matches;
        };
        let out_min = out_min as f64;
        let src_min = edges.and_then(|edges| {
            self.tracks
                .iter()
                .filter_map(|stream| edges.first_ns.get(stream))
                .min()
                .map(|ns| *ns as f64)
        });
        let edge = |of: fn(&SourceEdges) -> &BTreeMap<u32, i64>, stream: u32| {
            Some(*of(edges?).get(&stream)? as f64 - src_min?)
        };
        let mut needs_source = false;
        for (track, &stream) in tracks.iter().zip(&self.tracks) {
            let video = timing.video_streams.contains(&stream);
            let sparse = timing.subtitle_streams.contains(&stream);
            let (Some(first), Some(last)) = (track.first_ns, track.last_ns) else {
                if video {
                    return Verdict::Differs(TrackMismatch {
                        stream: Some(stream),
                        check: CHECK_PACKETS,
                        source: "1".into(),
                        output: track.packets.to_string(),
                    });
                }
                continue;
            };
            let (first, last) = (first as f64 - out_min, last as f64 - out_min);
            // Start: against the track's own start in the source.
            match edge(|e| &e.first_ns, stream) {
                Some(source) if (first - source).abs() > tolerance => {
                    return differs(stream, CHECK_START, source, first);
                }
                Some(_) => {}
                None if !sparse && first > tolerance => needs_source = true,
                None => {}
            }
            // End: the stream's own duration, or its own last block in the
            // source; a video's end against the source's otherwise.
            let own = (!sparse)
                .then(|| timing.stream_durations_ns.get(&stream))
                .flatten()
                .map(|ns| *ns as f64);
            let span = last + if video { frame } else { 0.0 } - first;
            if let Some(source) = own {
                if (span - source).abs() > tolerance {
                    return differs(stream, CHECK_END, source, span);
                }
            } else if let Some(source) = edge(|e| &e.last_ns, stream) {
                if (last - source).abs() > tolerance {
                    return differs(stream, CHECK_END, source, last);
                }
            } else if video
                && let Some(source) = timing.duration_ns.map(|ns| ns as f64)
                && (last + frame - source).abs() > tolerance
            {
                needs_source = true;
            }
        }
        if needs_source && edges.is_none() && !timing.track_numbers.is_empty() {
            Verdict::NeedsSource
        } else {
            Verdict::Matches
        }
    }
}

/// Whether a run's video segments, by number, run from zero without a gap:
/// every segment ffmpeg reported is in the join. The first missing number
/// and the count come back when not.
pub fn missing_segment(segments: &[u32]) -> Option<(u32, usize)> {
    let mut sorted = segments.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted
        .iter()
        .zip(0u32..)
        .find(|(segment, expected)| **segment != *expected)
        .map(|(_, expected)| (expected, sorted.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: i64 = 40_000_000;
    const SECOND: i64 = 1_000_000_000;

    /// The source of the clips: video at 25 fps, audio, subtitles; each
    /// `(first, last)` block timestamp in seconds.
    struct Clip {
        video: (f64, f64),
        audio: (f64, f64),
        subtitle: (f64, f64),
    }

    impl Clip {
        fn check(&self) -> OutputCheck {
            let end = [
                self.video.1 + 0.04,
                self.audio.1 + 0.02,
                self.subtitle.1 + 2.0,
            ]
            .into_iter()
            .fold(0.0, f64::max);
            let start = self.video.0.min(self.audio.0).min(self.subtitle.0);
            OutputCheck {
                timing: SourceTiming {
                    duration_ns: Some(((end - start) * 1e9) as u64),
                    frame_ns: Some(FRAME as u64),
                    video_streams: BTreeSet::from([0]),
                    subtitle_streams: BTreeSet::from([2]),
                    track_numbers: BTreeMap::from([(0, 1), (1, 2), (2, 3)]),
                    ..SourceTiming::default()
                },
                tracks: vec![0, 1, 2],
            }
        }

        fn edges(&self) -> SourceEdges {
            let ns = |s: f64| (s * 1e9) as i64;
            SourceEdges {
                first_ns: BTreeMap::from([
                    (0, ns(self.video.0)),
                    (1, ns(self.audio.0)),
                    (2, ns(self.subtitle.0)),
                ]),
                last_ns: BTreeMap::from([
                    (0, ns(self.video.1)),
                    (1, ns(self.audio.1)),
                    (2, ns(self.subtitle.1)),
                ]),
            }
        }

        /// The joined file of the whole source, its timeline moved to start
        /// at zero, with the video's seconds in `cut` missing.
        fn joined(&self, cut: Option<(f64, f64)>) -> Vec<OutputTrackTiming> {
            let start = self.video.0.min(self.audio.0).min(self.subtitle.0);
            let ns = |s: f64| ((s - start) * 1e9) as i64;
            let mut video = (self.video.0, self.video.1);
            match cut {
                Some((from, _)) if from <= self.video.0 => video.0 = cut.unwrap().1,
                Some((_, to)) if to >= self.video.1 => video.1 = cut.unwrap().0 - 0.04,
                _ => {}
            }
            let frames = ((video.1 - video.0) * 25.0) as u64 + 1;
            vec![
                OutputTrackTiming {
                    packets: frames,
                    first_ns: Some(ns(video.0)),
                    last_ns: Some(ns(video.1)),
                },
                OutputTrackTiming {
                    packets: 3000,
                    first_ns: Some(ns(self.audio.0)),
                    last_ns: Some(ns(self.audio.1)),
                },
                OutputTrackTiming {
                    packets: 2,
                    first_ns: Some(ns(self.subtitle.0)),
                    last_ns: Some(ns(self.subtitle.1)),
                },
            ]
        }

        /// The verdict, reading the source's edges when asked to.
        fn verdict(&self, cut: Option<(f64, f64)>) -> Verdict {
            let check = self.check();
            let joined = self.joined(cut);
            match check.verify(&joined, None) {
                Verdict::NeedsSource => check.verify(&joined, Some(&self.edges())),
                verdict => verdict,
            }
        }
    }

    fn differs(verdict: Verdict) -> (Option<u32>, &'static str) {
        match verdict {
            Verdict::Differs(m) => (m.stream, m.check),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn real_offsets_and_longer_tracks_pass_and_missing_ends_fail() {
        let clips = [
            // Audio 2 s longer than the video.
            Clip {
                video: (0.0, 59.96),
                audio: (0.0, 61.98),
                subtitle: (5.0, 50.0),
            },
            // Subtitles ending after both.
            Clip {
                video: (0.0, 59.96),
                audio: (0.0, 59.98),
                subtitle: (5.0, 64.0),
            },
            // Video starting 1 s after the audio.
            Clip {
                video: (1.0, 60.96),
                audio: (0.0, 60.98),
                subtitle: (5.0, 50.0),
            },
            // Video starting 1 s before the audio.
            Clip {
                video: (0.0, 59.96),
                audio: (1.0, 59.98),
                subtitle: (5.0, 50.0),
            },
        ];
        for (i, clip) in clips.iter().enumerate() {
            assert_eq!(clip.verdict(None), Verdict::Matches, "clip {i} whole");
            // The first ten seconds of video missing.
            assert_eq!(
                differs(clip.verdict(Some((0.0, clip.video.0 + 10.0)))),
                (Some(0), CHECK_START),
                "clip {i} start"
            );
            // The last ten seconds of video missing.
            assert_eq!(
                differs(clip.verdict(Some((clip.video.1 - 10.0, 99.0)))),
                (Some(0), CHECK_END),
                "clip {i} end"
            );
        }
    }

    #[test]
    fn without_the_source_read_nothing_fails_on_an_unstated_fact() {
        let clip = Clip {
            video: (0.0, 59.96),
            audio: (0.0, 61.98),
            subtitle: (5.0, 50.0),
        };
        let check = clip.check();
        assert_eq!(check.verify(&clip.joined(None), None), Verdict::NeedsSource);
        // A source that is not Matroska is not read, and passes.
        let mut other = check.clone();
        other.timing.track_numbers.clear();
        assert_eq!(other.verify(&clip.joined(None), None), Verdict::Matches);
        // A read that settled no stream passes too.
        assert_eq!(
            check.verify(&clip.joined(None), Some(&SourceEdges::default())),
            Verdict::Matches
        );
    }

    #[test]
    fn a_stream_with_its_own_duration_needs_no_read() {
        let clip = Clip {
            video: (0.0, 59.96),
            audio: (0.0, 59.98),
            subtitle: (5.0, 50.0),
        };
        let mut check = clip.check();
        check.timing.stream_durations_ns =
            BTreeMap::from([(0, 60 * SECOND as u64), (1, 60 * SECOND as u64)]);
        assert_eq!(check.verify(&clip.joined(None), None), Verdict::Matches);
        let verdict = check.verify(&clip.joined(Some((50.0, 99.0))), None);
        let Verdict::Differs(m) = verdict else {
            panic!("{verdict:?}")
        };
        assert_eq!(
            (m.stream, m.check, m.source.as_str(), m.output.as_str()),
            (Some(0), CHECK_END, "60000", "50000")
        );
    }

    #[test]
    fn another_track_count_or_an_empty_video_differs() {
        let clip = Clip {
            video: (0.0, 59.96),
            audio: (0.0, 59.98),
            subtitle: (5.0, 50.0),
        };
        let check = clip.check();
        let joined = clip.joined(None);
        let Verdict::Differs(m) = check.verify(&joined[..2], None) else {
            panic!()
        };
        assert_eq!(
            (m.stream, m.check, m.source.as_str(), m.output.as_str()),
            (None, CHECK_TRACKS, "3", "2")
        );
        let mut empty = joined.clone();
        empty[0] = OutputTrackTiming::default();
        assert_eq!(
            differs(check.verify(&empty, None)),
            (Some(0), CHECK_PACKETS)
        );
    }

    #[test]
    fn a_gap_in_the_segment_numbers_is_found() {
        assert_eq!(missing_segment(&[0, 1, 2]), None);
        assert_eq!(missing_segment(&[2, 0, 1]), None);
        assert_eq!(missing_segment(&[0, 2, 3]), Some((1, 3)));
        assert_eq!(missing_segment(&[1, 2]), Some((0, 2)));
        assert_eq!(missing_segment(&[]), None);
    }

    #[test]
    fn the_source_timing_comes_from_the_analysis() {
        use scryer_media_types::StreamDetail;
        let mut source = AnalysisDetails::default();
        source.container_format = Some("matroska".into());
        source.duration_seconds = Some(60.0);
        let mut picture = StreamDetail::default();
        picture.kind = StreamKind::Video;
        picture.metadata.declared_frame_rate = Some(scryer_media_types::Rational {
            numerator: 24000,
            denominator: 1001,
        });
        picture.metadata.id = Some("1".into());
        picture.metadata.id_source = Some(StreamIdSource::Container);
        let mut sound = StreamDetail::default();
        sound.kind = StreamKind::Audio;
        sound.metadata.duration_seconds = Some(59.5);
        sound.metadata.id = Some("2".into());
        sound.metadata.id_source = Some(StreamIdSource::Container);
        source.streams = vec![picture, sound];
        let timing = SourceTiming::of(&source, Some(0));
        assert_eq!(timing.duration_ns, Some(60 * SECOND as u64));
        assert_eq!(
            timing.stream_durations_ns,
            BTreeMap::from([(1, 59_500_000_000)])
        );
        assert_eq!(timing.frame_ns, Some(41_708_333));
        assert_eq!(timing.video_streams, BTreeSet::from([0]));
        assert_eq!(timing.track_numbers, BTreeMap::from([(0, 1), (1, 2)]));
        source.container_format = Some("mp4".into());
        assert!(SourceTiming::of(&source, Some(0)).track_numbers.is_empty());
    }
}
