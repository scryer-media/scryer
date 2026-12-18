//! Reading the cue times and text of one embedded text subtitle track.
//!
//! Only uncompressed text tracks are read: `S_TEXT/UTF8`, `S_TEXT/ASS`,
//! `S_TEXT/SSA` and `S_TEXT/WEBVTT`, without ContentEncodings. A block needs
//! a BlockDuration (or the track's DefaultDuration) to give a cue an end,
//! and laced blocks are skipped. The input is walked front to back once:
//! element headers and the chosen track's blocks are read, and every other
//! block's payload is passed over with a seek. One block is held at a time,
//! and at most `max_cues` cues are kept.

use std::cell::Cell;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::rc::Rc;

use crate::ebml::id;
use crate::reader::MkvReader;
use crate::{JoinError, JoinLimits};

/// The Matroska TrackType of subtitle tracks.
const SUBTITLE_TRACK: u64 = 17;

/// The read buffer. Small, so that the read after a seek past a video
/// frame fetches little more than the next element header.
const READ_BUFFER: usize = 2 << 10;

/// One cue of a text track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextCue {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

#[derive(Clone, Copy)]
enum TextCodec {
    Plain,
    Ass,
}

fn text_codec(codec_id: &[u8]) -> Option<TextCodec> {
    match codec_id {
        b"S_TEXT/UTF8" | b"S_TEXT/WEBVTT" => Some(TextCodec::Plain),
        b"S_TEXT/ASS" | b"S_TEXT/SSA" => Some(TextCodec::Ass),
        _ => None,
    }
}

/// What reading a text track found, and what it cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextTrackRead {
    /// The cues, or `None` when the track is missing, not a text track, or
    /// compressed.
    pub cues: Option<Vec<TextCue>>,
    /// Bytes read from the input, read-buffer refills included.
    pub bytes_read: u64,
    /// Seeks that reached the input; a seek inside the read buffer is not
    /// counted.
    pub seeks: u64,
}

/// Why a text track could not be read.
#[derive(Debug)]
pub enum TextTrackError {
    /// Reading on would take more than the allowed bytes from the input.
    ReadLimit {
        limit: u64,
    },
    Join(JoinError),
}

/// What has been taken from the input so far.
#[derive(Default)]
struct Taken {
    read: Cell<u64>,
    seeks: Cell<u64>,
    over: Cell<bool>,
}

/// The input, counting what is read from it and refusing to read past
/// `limit` bytes.
struct Counted<R> {
    inner: R,
    taken: Rc<Taken>,
    limit: u64,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.taken.read.get();
        let room = self.limit.saturating_sub(read);
        if room == 0 && !buf.is_empty() {
            // At the limit, one byte tells the end of the input, which is
            // no overrun, from more input, which is.
            if self.inner.read(&mut [0u8; 1])? == 0 {
                return Ok(0);
            }
            self.taken.over.set(true);
            return Err(io::Error::other("text track read limit"));
        }
        let take = buf.len().min(usize::try_from(room).unwrap_or(usize::MAX));
        let n = self.inner.read(&mut buf[..take])?;
        self.taken.read.set(read + n as u64);
        Ok(n)
    }
}

impl<R: Seek> Seek for Counted<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.taken.seeks.set(self.taken.seeks.get() + 1);
        self.inner.seek(pos)
    }
}

fn seek_by<R: Read + Seek>(r: &mut BufReader<Counted<R>>, by: i64) -> io::Result<()> {
    r.seek_relative(by)
}

/// The cues of the input's subtitle track number `ordinal` (counting only
/// subtitle tracks, from 0, in the order the Tracks element lists them).
/// Reads at most `max_read` bytes of the input; a track that goes on past
/// that is refused with [`TextTrackError::ReadLimit`].
pub fn text_track_cues<R: Read + Seek>(
    r: R,
    limits: &JoinLimits,
    ordinal: usize,
    max_cues: usize,
    max_read: u64,
) -> Result<TextTrackRead, TextTrackError> {
    let taken = Rc::new(Taken::default());
    let source = BufReader::with_capacity(
        READ_BUFFER,
        Counted {
            inner: r,
            taken: Rc::clone(&taken),
            limit: max_read,
        },
    );
    let result = read_cues(source, limits, ordinal, max_cues);
    // Checked first: a read cut off at the limit also fails to parse.
    if taken.over.get() {
        return Err(TextTrackError::ReadLimit { limit: max_read });
    }
    Ok(TextTrackRead {
        cues: result.map_err(TextTrackError::Join)?,
        bytes_read: taken.read.get(),
        seeks: taken.seeks.get(),
    })
}

fn read_cues<R: Read + Seek>(
    source: BufReader<Counted<R>>,
    limits: &JoinLimits,
    ordinal: usize,
    max_cues: usize,
) -> Result<Option<Vec<TextCue>>, JoinError> {
    let input = crate::error::InputRef::Output;
    let mut reader =
        MkvReader::open_seeking(source, limits, seek_by::<R>).map_err(|e| e.with(input))?;
    let Some(track) = reader
        .header
        .tracks
        .iter()
        .filter(|track| track.kind == SUBTITLE_TRACK)
        .nth(ordinal)
    else {
        return Ok(None);
    };
    let Some(codec) = text_codec(&track.codec_id) else {
        return Ok(None);
    };
    if track
        .children
        .iter()
        .any(|(eid, _)| *eid == id::CONTENT_ENCODINGS)
    {
        return Ok(None);
    }
    let number = track.number;
    let default_duration_ns = track.default_duration_ns;
    let scale = reader.header.timestamp_scale.max(1);
    reader.read_only_track(number);

    let mut cues = Vec::new();
    while let Some(block) = reader.next_block().map_err(|e| e.with(input))? {
        if block.track != number || block.flags & 0x06 != 0 {
            continue;
        }
        let duration_ticks = match (block.duration, default_duration_ns) {
            (Some(ticks), _) => ticks,
            (None, Some(ns)) => ns / scale,
            (None, None) => continue,
        };
        let Some((start_ms, end_ms)) = cue_span(block.ts, duration_ticks, scale) else {
            continue;
        };
        let text = cue_text(block.data(), codec);
        if text.is_empty() {
            continue;
        }
        cues.push(TextCue {
            start_ms,
            end_ms,
            text,
        });
        if cues.len() >= max_cues {
            break;
        }
    }
    cues.sort_by_key(|cue| cue.start_ms);
    Ok(Some(cues))
}

/// A cue's start and end in milliseconds, from its block timestamp and
/// duration in ticks of `scale` nanoseconds. `None` when a value overflows
/// or the cue would not end after it starts.
fn cue_span(ts: i64, duration_ticks: u64, scale: u64) -> Option<(i64, i64)> {
    let to_ms = |ticks: i128| -> Option<i64> {
        let ns = ticks.checked_mul(i128::from(scale))?;
        i64::try_from(ns / 1_000_000).ok()
    };
    let start = i128::from(ts);
    let end = start.checked_add(i128::from(duration_ticks))?;
    let start_ms = to_ms(start)?.max(0);
    let end_ms = to_ms(end)?.max(0);
    (end_ms > start_ms).then_some((start_ms, end_ms))
}

/// The displayable text of one block: an ASS block's Text field with its
/// override tags removed, or the whole block for the other codecs.
fn cue_text(data: &[u8], codec: TextCodec) -> String {
    let text = String::from_utf8_lossy(data);
    let text = match codec {
        TextCodec::Plain => text.into_owned(),
        // ReadOrder, Layer, Style, Name, MarginL, MarginR, MarginV, Effect, Text
        TextCodec::Ass => {
            let body = text.splitn(9, ',').nth(8).unwrap_or_default();
            let mut out = String::with_capacity(body.len());
            let mut in_tag = false;
            for ch in body.chars() {
                match ch {
                    '{' => in_tag = true,
                    '}' if in_tag => in_tag = false,
                    _ if !in_tag => out.push(ch),
                    _ => {}
                }
            }
            out.replace("\\N", "\n").replace("\\n", "\n")
        }
    };
    text.trim().replace('\r', "")
}

/// `cues` as an SRT file.
pub fn cues_to_srt(cues: &[TextCue]) -> Vec<u8> {
    fn stamp(ms: i64) -> String {
        let ms = ms.max(0);
        format!(
            "{:02}:{:02}:{:02},{:03}",
            ms / 3_600_000,
            ms / 60_000 % 60,
            ms / 1000 % 60,
            ms % 1000
        )
    }
    let mut out = String::new();
    for (index, cue) in cues.iter().enumerate() {
        let text = cue
            .text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            index + 1,
            stamp(cue.start_ms),
            stamp(cue.end_ms),
            text
        ));
    }
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    fn cue(track: u64, ts: i64, duration: u64, text: &str) -> SynthPacket {
        let mut packet = SynthPacket::simple(track, ts, true, text.as_bytes().to_vec());
        packet.group_duration = Some(duration);
        packet
    }

    fn cues_of(bytes: &[u8], ordinal: usize, max_cues: usize) -> Option<Vec<TextCue>> {
        text_track_cues(
            std::io::Cursor::new(bytes),
            &JoinLimits::default(),
            ordinal,
            max_cues,
            u64::MAX,
        )
        .unwrap()
        .cues
    }

    fn file(tracks: Vec<SynthTrack>) -> SynthFile {
        SynthFile {
            scale: 1_000_000,
            tracks,
            ..SynthFile::default()
        }
    }

    #[test]
    fn the_chosen_text_track_is_read_with_times_and_text() {
        let mut ass = SynthTrack::subtitles(3, 30);
        ass.codec_id = "S_TEXT/ASS".into();
        let synth = file(vec![
            SynthTrack::video(1, 10),
            SynthTrack::subtitles(2, 20),
            ass,
        ]);
        let packets = vec![
            SynthPacket::simple(1, 0, true, packet_bytes(1, 0, 64)),
            cue(2, 1_000, 1_500, "first line"),
            cue(3, 1_200, 800, "0,0,Default,,0,0,0,,{\\i1}styled\\Nsecond"),
            SynthPacket::simple(1, 2_000, true, packet_bytes(1, 1, 64)),
            cue(2, 4_000, 500, "second line"),
        ];
        let bytes = synth.to_bytes(&packets);

        let first = cues_of(&bytes, 0, 100).unwrap();
        assert_eq!(
            first,
            vec![
                TextCue {
                    start_ms: 1_000,
                    end_ms: 2_500,
                    text: "first line".into()
                },
                TextCue {
                    start_ms: 4_000,
                    end_ms: 4_500,
                    text: "second line".into()
                },
            ]
        );
        let second = cues_of(&bytes, 1, 100).unwrap();
        assert_eq!(second[0].text, "styled\nsecond");
        assert_eq!(
            String::from_utf8(cues_to_srt(&first)).unwrap(),
            "1\n00:00:01,000 --> 00:00:02,500\nfirst line\n\n2\n00:00:04,000 --> 00:00:04,500\nsecond line\n\n"
        );
    }

    #[test]
    fn image_compressed_and_missing_tracks_give_nothing() {
        let mut compressed = SynthTrack::subtitles(3, 30);
        compressed.content_encodings = Some(vec![0x62, 0x40, 0x80]);
        let synth = file(vec![
            SynthTrack::video(1, 10),
            SynthTrack::pgs(2, 20),
            compressed,
        ]);
        let bytes = synth.to_bytes(&[SynthPacket::simple(1, 0, true, packet_bytes(1, 0, 64))]);
        assert_eq!(cues_of(&bytes, 0, 100), None);
        assert_eq!(cues_of(&bytes, 1, 100), None);
        assert_eq!(cues_of(&bytes, 2, 100), None);
    }

    #[test]
    fn cues_stop_at_the_limit() {
        let synth = file(vec![SynthTrack::video(1, 10), SynthTrack::subtitles(2, 20)]);
        let packets: Vec<_> = (0..10)
            .map(|i| cue(2, i * 1_000, 500, &format!("line {i}")))
            .collect();
        let bytes = synth.to_bytes(&packets);
        let cues = cues_of(&bytes, 0, 3).unwrap();
        assert_eq!(cues.len(), 3);
    }

    /// Video frames of 256 KiB between the cues, as SimpleBlocks and as
    /// BlockGroups, and an audio track of small blocks.
    fn large_file() -> Vec<u8> {
        let synth = file(vec![
            SynthTrack::video(1, 10),
            SynthTrack::ac3(2, 20),
            SynthTrack::subtitles(3, 30),
        ]);
        let mut packets = Vec::new();
        for i in 0..40i64 {
            let mut frame =
                SynthPacket::simple(1, i * 40, i % 10 == 0, packet_bytes(1, i as u64, 256 << 10));
            if i % 2 == 1 {
                frame.group_duration = Some(40);
            }
            packets.push(frame);
            packets.push(SynthPacket::simple(
                2,
                i * 40,
                true,
                packet_bytes(2, i as u64, 512),
            ));
            if i % 10 == 5 {
                packets.push(cue(3, i * 40, 30, &format!("line {i}")));
            }
        }
        synth.to_bytes(&packets)
    }

    #[test]
    fn other_tracks_are_passed_over_without_reading_them() {
        let bytes = large_file();
        let read = text_track_cues(
            std::io::Cursor::new(&bytes[..]),
            &JoinLimits::default(),
            0,
            100,
            u64::MAX,
        )
        .unwrap();
        let cues = read.cues.unwrap();
        assert_eq!(
            cues.iter().map(|cue| cue.text.as_str()).collect::<Vec<_>>(),
            ["line 5", "line 15", "line 25", "line 35"]
        );
        assert_eq!(cues[0].start_ms, 200);
        assert_eq!(cues[0].end_ms, 230);
        // Of about 10 MiB: the header, then one buffer refill after each
        // video frame that is passed over.
        assert!(bytes.len() > 10 << 20);
        assert!(
            read.bytes_read < 200 << 10,
            "read {} bytes",
            read.bytes_read
        );
        assert!(read.seeks >= 40 && read.seeks < 200, "{} seeks", read.seeks);
    }

    #[test]
    fn a_read_past_the_limit_is_refused() {
        let bytes = large_file();
        let read = |limit| {
            text_track_cues(
                std::io::Cursor::new(&bytes[..]),
                &JoinLimits::default(),
                0,
                100,
                limit,
            )
        };
        let needed = read(u64::MAX).unwrap().bytes_read;
        assert!(read(needed).unwrap().cues.is_some());
        assert!(matches!(
            read(needed / 2),
            Err(TextTrackError::ReadLimit { limit }) if limit == needed / 2
        ));
    }

    #[test]
    fn hostile_times_skip_the_cue_instead_of_overflowing() {
        // An overflowing product, sum or conversion, and empty or reversed cues.
        assert_eq!(cue_span(i64::MAX, u64::MAX, u64::MAX), None);
        assert_eq!(cue_span(i64::MAX, 1, 1_000_000), None);
        assert_eq!(cue_span(1_000, u64::MAX, 1_000_000), None);
        assert_eq!(cue_span(1_000, 0, 1_000_000), None);
        assert_eq!(cue_span(-5_000, 1_000, 1_000_000), None);
        assert_eq!(cue_span(1_000, 1, 1), None);
        assert_eq!(cue_span(1_000, 500, 1_000_000), Some((1_000, 1_500)));

        let synth = file(vec![SynthTrack::video(1, 10), SynthTrack::subtitles(2, 20)]);
        let bytes = synth.to_bytes(&[
            cue(2, 1_000, u64::MAX, "endless"),
            cue(2, 2_000, 0, "empty"),
            cue(2, 3_000, 500, "kept"),
        ]);
        let cues = cues_of(&bytes, 0, 100).unwrap();
        assert_eq!(
            cues,
            vec![TextCue {
                start_ms: 3_000,
                end_ms: 3_500,
                text: "kept".into()
            }]
        );

        let huge_scale = SynthFile {
            scale: u64::MAX,
            tracks: vec![SynthTrack::video(1, 10), SynthTrack::subtitles(2, 20)],
            ..SynthFile::default()
        };
        let bytes = huge_scale.to_bytes(&[cue(2, 1_000_000, 10, "overflowing")]);
        assert_eq!(cues_of(&bytes, 0, 100), Some(vec![]));
    }
}
