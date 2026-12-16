//! Where each track of a Matroska source starts and ends, from a bounded
//! read of its head and its tail, without reading the file in between.
//!
//! The head is read from the start up to [`EdgeLimits::head_bytes`]: a
//! track's first block is near the start of the file, where muxers
//! interleave every track. The tail is read from a cluster found in the last
//! [`EdgeLimits::tail_first`] bytes to the end, and the window doubles up to
//! [`EdgeLimits::tail_max`] until every wanted track has a block in it. A
//! track not settled within the limits is left out: unknown, not a fact.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};

use crate::ebml::id;
use crate::job::JoinLimits;
use crate::reader::{MkvReader, ReaderState};

/// A source that can be read from any offset.
pub trait RangeSource {
    /// The source's length in bytes.
    fn length(&self) -> u64;
    /// Reads the source from `offset` to its end.
    fn open_at(&self, offset: u64) -> io::Result<Box<dyn Read + '_>>;
}

impl RangeSource for [u8] {
    fn length(&self) -> u64 {
        self.len() as u64
    }
    fn open_at(&self, offset: u64) -> io::Result<Box<dyn Read + '_>> {
        let start = usize::try_from(offset)
            .unwrap_or(usize::MAX)
            .min(self.len());
        Ok(Box::new(&self[start..]))
    }
}

impl RangeSource for Vec<u8> {
    fn length(&self) -> u64 {
        self.as_slice().length()
    }
    fn open_at(&self, offset: u64) -> io::Result<Box<dyn Read + '_>> {
        self.as_slice().open_at(offset)
    }
}

/// How much of a source [`track_edges`] reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeLimits {
    /// Bytes read from the start for the tracks' first blocks; 32 MiB.
    pub head_bytes: u64,
    /// The first tail window; 4 MiB.
    pub tail_first: u64,
    /// The largest tail window; 64 MiB.
    pub tail_max: u64,
}

impl Default for EdgeLimits {
    fn default() -> Self {
        Self {
            head_bytes: 32 << 20,
            tail_first: 4 << 20,
            tail_max: 64 << 20,
        }
    }
}

/// The tracks' first and last block timestamps, in ticks of
/// [`Self::timestamp_scale`] ns, by track number; only the tracks settled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackEdges {
    pub timestamp_scale: u64,
    /// The lowest timestamp among a track's blocks in the head.
    pub first: BTreeMap<u64, i64>,
    /// The timestamp of a track's first key block in the head: where a
    /// source that opens mid-GOP can first be decoded.
    pub first_key: BTreeMap<u64, i64>,
    /// The highest timestamp among a track's blocks from the last cluster
    /// read on.
    pub last: BTreeMap<u64, i64>,
    /// Bytes read.
    pub read: u64,
}

/// Reads where each of `tracks` starts and ends in `source`. An unreadable
/// source is an error; a source this cannot settle leaves its tracks out.
pub fn track_edges<S: RangeSource + ?Sized>(
    source: &S,
    tracks: &[u64],
    limits: &JoinLimits,
    edge: &EdgeLimits,
) -> io::Result<TrackEdges> {
    let wanted: BTreeSet<u64> = tracks.iter().copied().collect();
    let mut edges = TrackEdges::default();
    let Ok(mut head) = MkvReader::open(source.open_at(0)?, limits) else {
        return Ok(edges);
    };
    edges.timestamp_scale = head.header.timestamp_scale;
    let mut state = head.state();
    state.track_numbers = head.header.tracks.iter().map(|t| t.number).collect();
    // A track's earliest block can follow its first in decode order, so the
    // head is read a cluster past the one where the last track first shows.
    let mut settled_in: Option<i64> = None;
    while let Ok(Some(block)) = head.next_block() {
        if head.state().pos > edge.head_bytes {
            break;
        }
        if wanted.contains(&block.track) {
            let first = edges.first.entry(block.track).or_insert(block.ts);
            *first = (*first).min(block.ts);
            if block.key {
                edges.first_key.entry(block.track).or_insert(block.ts);
            }
        }
        let cluster = head.state().cluster_ts.unwrap_or(0);
        match settled_in {
            Some(at) if cluster > at => break,
            None if edges.first.len() == wanted.len() && edges.first_key.len() == wanted.len() => {
                settled_in = Some(cluster)
            }
            _ => {}
        }
    }
    edges.read = head.state().pos.min(edge.head_bytes);
    drop(head);

    let length = source.length();
    let mut window = edge.tail_first.max(1);
    loop {
        let from = length.saturating_sub(window);
        let (last, read) = tail(source, from, &state, limits)?;
        edges.read += read;
        let done = wanted.iter().all(|t| last.contains_key(t));
        edges.last = last
            .into_iter()
            .filter(|(track, _)| wanted.contains(track))
            .collect();
        if done || from == 0 || window >= edge.tail_max {
            break;
        }
        window = (window * 2).min(edge.tail_max);
    }
    Ok(edges)
}

/// The highest timestamp of each track from the first cluster that starts
/// at or after `from` and reads cleanly to the end, and the bytes read.
fn tail<S: RangeSource + ?Sized>(
    source: &S,
    from: u64,
    header: &ReaderState,
    limits: &JoinLimits,
) -> io::Result<(BTreeMap<u64, i64>, u64)> {
    let mut bytes = Vec::new();
    source.open_at(from)?.read_to_end(&mut bytes)?;
    let read = bytes.len() as u64;
    let cluster = id::CLUSTER.to_be_bytes();
    let starts = bytes
        .windows(4)
        .enumerate()
        .filter(|(_, w)| *w == cluster)
        .map(|(at, _)| at);
    for at in starts {
        let state = ReaderState {
            pos: from + at as u64,
            cluster_end: None,
            in_cluster: false,
            cluster_ts: None,
            ..header.clone()
        };
        let mut reader = MkvReader::resume(&bytes[at..], limits, &state);
        let mut last = BTreeMap::new();
        let clean = loop {
            match reader.next_block() {
                Ok(Some(block)) => {
                    let ts = last.entry(block.track).or_insert(block.ts);
                    *ts = (*ts).max(block.ts);
                }
                Ok(None) => break true,
                Err(_) => break false,
            }
        };
        if clean && !last.is_empty() {
            return Ok((last, read));
        }
    }
    Ok((BTreeMap::new(), read))
}

/// [`track_edges`] for an MP4 source, from its sample tables and edit lists
/// alone: the movie box is read, the media is not. Timestamps are in ns
/// ([`TrackEdges::timestamp_scale`] is 1), with a single edit's start taken
/// off as FFmpeg does. A fragmented movie, or a track whose edit list is
/// more than one plain edit, is left out: unknown, not a fact.
pub fn mp4_edges<R: Read + io::Seek>(
    source: R,
    tracks: &[u64],
    limits: &JoinLimits,
) -> io::Result<TrackEdges> {
    let mut edges = TrackEdges {
        timestamp_scale: 1,
        ..TrackEdges::default()
    };
    let Ok(mut packets) = mediaprobe::packets(source, "mp4", &crate::tap::packet_options(limits))
    else {
        return Ok(edges);
    };
    // (timescale, shift) of each wanted, settleable track.
    let settled: BTreeMap<u64, (i128, i128)> = packets
        .streams()
        .iter()
        .filter(|stream| tracks.contains(&u64::from(stream.id)))
        .filter(|stream| stream.packets.is_some() && stream.timescale > 0)
        .filter_map(|stream| {
            let shift = crate::tap::edit_shift(stream)?;
            Some((
                u64::from(stream.id),
                (i128::from(stream.timescale), i128::from(shift)),
            ))
        })
        .collect();
    while let Some(packet) = packets.next() {
        let Ok(packet) = packet else {
            return Ok(TrackEdges {
                timestamp_scale: 1,
                ..TrackEdges::default()
            });
        };
        let track = u64::from(packet.stream_id);
        let Some(&(timescale, shift)) = settled.get(&track) else {
            continue;
        };
        let Some(ns) =
            crate::tap::rescale(i128::from(packet.pts) + shift, 1_000_000_000, timescale)
        else {
            continue;
        };
        let first = edges.first.entry(track).or_insert(ns);
        *first = (*first).min(ns);
        let last = edges.last.entry(track).or_insert(ns);
        *last = (*last).max(ns);
        if packet.key {
            edges.first_key.entry(track).or_insert(ns);
        }
    }
    Ok(edges)
}

/// One track of a whole file read by [`file_tracks`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FileTrack {
    pub number: u64,
    pub packets: u64,
    pub first_timestamp: Option<i64>,
    pub last_timestamp: Option<i64>,
    /// The display turn the track's entry states, as
    /// [`crate::TrackReport::turn`] gives it.
    pub turn: Option<f64>,
}

/// Every track of a Matroska file in its header's order, with its blocks
/// counted as [`crate::JoinReport`] counts them, and the TimestampScale.
/// Reads `r` to its end once; a file that is not well-formed is an error.
pub fn file_tracks<R: Read>(
    r: R,
    limits: &JoinLimits,
) -> Result<(u64, Vec<FileTrack>), crate::JoinError> {
    read_tracks(r, limits, |_| None).map(|(scale, tracks, _)| (scale, tracks))
}

/// [`file_tracks`], checking the file's copied tracks against what was
/// served of their source from the same read: one
/// [`crate::ServedOutcome`] per copy of `check`, in its order.
pub fn file_tracks_checking_copies<R: Read>(
    r: R,
    limits: &JoinLimits,
    check: &crate::CopyCheck,
) -> Result<(u64, Vec<FileTrack>, Vec<crate::ServedOutcome>), crate::JoinError> {
    let (scale, tracks, checking) = read_tracks(r, limits, |header| {
        let entries: Vec<&crate::reader::TrackEntry> = header.tracks.iter().collect();
        Some(check.bind(&entries, header.timestamp_scale, limits.max_block_bytes))
    })?;
    let by_track = checking
        .map(crate::served::Checking::finish)
        .unwrap_or_default();
    Ok((scale, tracks, check.outcomes(&by_track)))
}

/// Reads every block of `r`, handing each to the checking `bind` makes
/// from the header.
fn read_tracks<'a, R: Read>(
    r: R,
    limits: &JoinLimits,
    bind: impl FnOnce(&crate::reader::Header) -> Option<crate::served::Checking<'a>>,
) -> Result<(u64, Vec<FileTrack>, Option<crate::served::Checking<'a>>), crate::JoinError> {
    let input = crate::error::InputRef::Output;
    let mut reader = MkvReader::open(r, limits).map_err(|e| e.with(input))?;
    let mut checking = bind(&reader.header);
    let mut tracks: Vec<FileTrack> = reader
        .header
        .tracks
        .iter()
        .map(|t| FileTrack {
            number: t.number,
            turn: crate::pose::turn_of(&t.children),
            ..FileTrack::default()
        })
        .collect();
    while let Some(block) = reader.next_block().map_err(|e| e.with(input))? {
        if let Some(at) = tracks.iter().position(|t| t.number == block.track) {
            let track = &mut tracks[at];
            track.packets += 1;
            track.first_timestamp =
                Some(track.first_timestamp.map_or(block.ts, |f| f.min(block.ts)));
            track.last_timestamp = Some(track.last_timestamp.map_or(block.ts, |l| l.max(block.ts)));
            if let Some(checking) = checking.as_mut() {
                checking.block(at, &block);
            }
        }
    }
    Ok((reader.header.timestamp_scale, tracks, checking))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    /// Video at 25 fps from `video_start` s for `video_s` s, audio every
    /// 20 ms from `audio_start` s for `audio_s` s, a subtitle at 1 s and one
    /// at `subtitle_last` s; in 1 ms ticks.
    fn source(video: (i64, i64), audio: (i64, i64), subtitle_last: i64) -> Vec<u8> {
        keyed_source(video, audio, subtitle_last, 0)
    }

    /// [`source`] with the video's first key frame `phase` frames in: a
    /// capture that opens mid-GOP.
    fn keyed_source(
        video: (i64, i64),
        audio: (i64, i64),
        subtitle_last: i64,
        phase: i64,
    ) -> Vec<u8> {
        let file = SynthFile {
            tracks: vec![
                SynthTrack::video(1, 11),
                SynthTrack::opus(2, 12),
                SynthTrack::subtitles(3, 13),
            ],
            sized_segment: true,
            ..SynthFile::default()
        };
        let mut packets = Vec::new();
        for i in 0..video.1 * 25 {
            packets.push((1, video.0 * 1000 + i * 40, i % 25 == phase));
        }
        for i in 0..audio.1 * 50 {
            packets.push((2, audio.0 * 1000 + i * 20, true));
        }
        packets.push((3, 1000, true));
        packets.push((3, subtitle_last * 1000, true));
        packets.sort_by_key(|p| (p.1, p.0));
        let packets: Vec<SynthPacket> = packets
            .into_iter()
            .enumerate()
            .map(|(i, (track, ts, key))| {
                SynthPacket::simple(track, ts, key, packet_bytes(track, i as u64, 64))
            })
            .collect();
        file.to_bytes(&packets)
    }

    #[test]
    fn the_edges_come_from_the_head_and_the_tail_only() {
        // Video from 1 s to 61 s, audio from 0 s to 62 s, a subtitle at 63 s.
        let bytes = source((1, 60), (0, 62), 63);
        let small = EdgeLimits {
            head_bytes: 64 << 10,
            tail_first: 16 << 10,
            tail_max: 256 << 10,
        };
        let edges = track_edges(&bytes, &[1, 2, 3], &JoinLimits::default(), &small).unwrap();
        assert_eq!(edges.first, BTreeMap::from([(1, 1000), (2, 0), (3, 1000)]));
        assert_eq!(edges.first_key, edges.first);
        assert_eq!(
            edges.last,
            BTreeMap::from([(1, 61_000 - 40), (2, 62_000 - 20), (3, 63_000)])
        );
        assert!(
            edges.read < bytes.len() as u64 / 2,
            "{} of {}",
            edges.read,
            bytes.len()
        );
    }

    #[test]
    fn a_source_opening_mid_gop_gives_its_first_key_frame_too() {
        let bytes = keyed_source((0, 10), (0, 10), 9, 10);
        let edges = track_edges(
            &bytes,
            &[1, 2],
            &JoinLimits::default(),
            &EdgeLimits::default(),
        )
        .unwrap();
        assert_eq!(edges.first[&1], 0);
        assert_eq!(edges.first_key[&1], 400);
        assert_eq!(edges.first_key[&2], 0);
    }

    #[test]
    fn a_track_not_in_the_limits_is_left_out() {
        // The last subtitle is far from the end, beyond the tail window.
        let bytes = source((0, 60), (0, 60), 2);
        let small = EdgeLimits {
            head_bytes: 64 << 10,
            tail_first: 16 << 10,
            tail_max: 32 << 10,
        };
        let edges = track_edges(&bytes, &[1, 2, 3], &JoinLimits::default(), &small).unwrap();
        assert_eq!(edges.last.get(&1), Some(&(60_000 - 40)));
        assert_eq!(edges.last.get(&3), None);
        // Not Matroska: nothing is settled.
        let edges = track_edges(&vec![0u8; 64], &[1], &JoinLimits::default(), &small).unwrap();
        assert!(edges.first.is_empty() && edges.last.is_empty());
    }

    #[test]
    fn a_whole_file_gives_each_tracks_blocks() {
        let bytes = source((1, 2), (0, 3), 4);
        let (scale, tracks) = file_tracks(&bytes[..], &JoinLimits::default()).unwrap();
        assert_eq!(scale, 1_000_000);
        assert_eq!(
            tracks,
            vec![
                FileTrack {
                    number: 1,
                    packets: 50,
                    first_timestamp: Some(1000),
                    last_timestamp: Some(2960),
                    turn: None,
                },
                FileTrack {
                    number: 2,
                    packets: 150,
                    first_timestamp: Some(0),
                    last_timestamp: Some(2980),
                    turn: None,
                },
                FileTrack {
                    number: 3,
                    packets: 2,
                    first_timestamp: Some(1000),
                    last_timestamp: Some(4000),
                    turn: None,
                },
            ]
        );
    }
}
