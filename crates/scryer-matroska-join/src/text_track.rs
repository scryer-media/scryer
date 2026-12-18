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
use crate::reader::{Budget, MkvReader, RawErr, Taken};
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

/// What reading a text track may take from the input.
#[derive(Clone, Copy, Debug)]
pub struct TextTrackBudget {
    /// Bytes consumed: element headers, the header elements and the text
    /// track's own blocks. Bytes passed over with a seek are not counted.
    pub bytes: u64,
    /// Elements walked, every track's blocks included.
    pub elements: u64,
}

/// What reading a text track found, and what it cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextTrackRead {
    /// The cues, or `None` when the track is missing, not a text track, or
    /// compressed.
    pub cues: Option<Vec<TextCue>>,
    /// Bytes consumed, as counted against [`TextTrackBudget::bytes`].
    pub consumed: u64,
    /// Elements walked, as counted against [`TextTrackBudget::elements`].
    pub elements: u64,
    /// Bytes read from the input, read-buffer refills included. For the
    /// log only; the budget does not count them.
    pub bytes_read: u64,
    /// Seeks that reached the input; a seek inside the read buffer is not
    /// counted. For the log only.
    pub seeks: u64,
}

/// Why a text track could not be read.
#[derive(Debug)]
pub enum TextTrackError {
    /// Reading on would consume more than the budget's bytes.
    ReadLimit {
        limit: u64,
    },
    /// Reading on would walk more than the budget's elements.
    ElementLimit {
        limit: u64,
    },
    Join(JoinError),
}

/// What has been read from the input so far, for the log.
#[derive(Default)]
struct Io {
    read: Cell<u64>,
    seeks: Cell<u64>,
}

/// The input, counting what is read from it and the seeks that reach it.
struct Counted<R> {
    inner: R,
    io: Rc<Io>,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.io.read.set(self.io.read.get() + n as u64);
        Ok(n)
    }
}

impl<R: Seek> Seek for Counted<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.io.seeks.set(self.io.seeks.get() + 1);
        self.inner.seek(pos)
    }
}

fn seek_by<R: Read + Seek>(r: &mut BufReader<Counted<R>>, by: i64) -> io::Result<()> {
    r.seek_relative(by)
}

/// The cues of the input's subtitle track number `ordinal` (counting only
/// subtitle tracks, from 0, in the order the Tracks element lists them),
/// read from where the input stands. A track that would take more than
/// `budget` is refused with [`TextTrackError::ReadLimit`] or
/// [`TextTrackError::ElementLimit`].
pub fn text_track_cues<R: Read + Seek>(
    mut r: R,
    limits: &JoinLimits,
    ordinal: usize,
    max_cues: usize,
    budget: TextTrackBudget,
) -> Result<TextTrackRead, TextTrackError> {
    let unreadable = |error: io::Error| {
        TextTrackError::Join(JoinError::InputUnreadable {
            input: crate::error::InputRef::Output,
            kind: error.kind(),
        })
    };
    // The length, once, on the open input: a block that runs past it is a
    // truncated input, as reading it would find.
    let start = r.stream_position().map_err(unreadable)?;
    let end = r.seek(SeekFrom::End(0)).map_err(unreadable)?;
    r.seek(SeekFrom::Start(start)).map_err(unreadable)?;
    let io = Rc::new(Io::default());
    let source = BufReader::with_capacity(
        READ_BUFFER,
        Counted {
            inner: r,
            io: Rc::clone(&io),
        },
    );
    let budget_ = Budget {
        bytes: budget.bytes,
        elements: budget.elements,
    };
    let (cues, taken) = match read_cues(
        source,
        limits,
        ordinal,
        max_cues,
        end.saturating_sub(start),
        budget_,
    ) {
        Err(RawErr::OverBudget(taken)) if taken.bytes > budget.bytes => {
            return Err(TextTrackError::ReadLimit {
                limit: budget.bytes,
            });
        }
        Err(RawErr::OverBudget(_)) => {
            return Err(TextTrackError::ElementLimit {
                limit: budget.elements,
            });
        }
        Err(error) => {
            return Err(TextTrackError::Join(
                error.with(crate::error::InputRef::Output),
            ));
        }
        Ok(read) => read,
    };
    Ok(TextTrackRead {
        cues,
        consumed: taken.bytes,
        elements: taken.elements,
        bytes_read: io.read.get(),
        seeks: io.seeks.get(),
    })
}

/// The cues, and what the reader consumed to find them.
fn read_cues<R: Read + Seek>(
    source: BufReader<Counted<R>>,
    limits: &JoinLimits,
    ordinal: usize,
    max_cues: usize,
    len: u64,
    budget: Budget,
) -> Result<(Option<Vec<TextCue>>, Taken), RawErr> {
    let mut reader = MkvReader::open_seeking(source, limits, seek_by::<R>, len, budget)?;
    let cues = cues_of_track(&mut reader, ordinal, max_cues)?;
    Ok((cues, reader.taken()))
}

fn cues_of_track<R: Read + Seek>(
    reader: &mut MkvReader<BufReader<Counted<R>>>,
    ordinal: usize,
    max_cues: usize,
) -> Result<Option<Vec<TextCue>>, RawErr> {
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
    while let Some(block) = reader.next_block()? {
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
    use crate::ebml;
    use crate::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    fn cue(track: u64, ts: i64, duration: u64, text: &str) -> SynthPacket {
        let mut packet = SynthPacket::simple(track, ts, true, text.as_bytes().to_vec());
        packet.group_duration = Some(duration);
        packet
    }

    const UNBOUNDED: TextTrackBudget = TextTrackBudget {
        bytes: u64::MAX,
        elements: u64::MAX,
    };

    fn read(
        bytes: &[u8],
        max_cues: usize,
        budget: TextTrackBudget,
    ) -> Result<TextTrackRead, TextTrackError> {
        text_track_cues(
            std::io::Cursor::new(bytes),
            &JoinLimits::default(),
            0,
            max_cues,
            budget,
        )
    }

    fn cues_of(bytes: &[u8], ordinal: usize, max_cues: usize) -> Option<Vec<TextCue>> {
        text_track_cues(
            std::io::Cursor::new(bytes),
            &JoinLimits::default(),
            ordinal,
            max_cues,
            UNBOUNDED,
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
        let read = read(&bytes, 100, UNBOUNDED).unwrap();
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
        // Consumed: element headers, the header elements and the cues.
        assert!(read.consumed < 8 << 10, "consumed {} bytes", read.consumed);
    }

    #[test]
    fn a_read_past_the_budget_is_refused() {
        let bytes = large_file();
        let needed = read(&bytes, 100, UNBOUNDED).unwrap();
        let exact = TextTrackBudget {
            bytes: needed.consumed,
            elements: needed.elements,
        };
        assert!(read(&bytes, 100, exact).unwrap().cues.is_some());
        let half = needed.consumed / 2;
        assert!(matches!(
            read(&bytes, 100, TextTrackBudget { bytes: half, ..exact }),
            Err(TextTrackError::ReadLimit { limit }) if limit == half
        ));
        let fewer = needed.elements - 1;
        assert!(matches!(
            read(&bytes, 100, TextTrackBudget { elements: fewer, ..exact }),
            Err(TextTrackError::ElementLimit { limit }) if limit == fewer
        ));
    }

    /// Many small audio blocks before the one cue: each is passed over
    /// inside the read buffer, so the input is read almost whole, but only
    /// their headers are consumed.
    #[test]
    fn small_blocks_of_other_tracks_cost_only_their_headers() {
        let synth = file(vec![SynthTrack::ac3(1, 10), SynthTrack::subtitles(2, 20)]);
        let mut packets: Vec<SynthPacket> = (0..20_000i64)
            .map(|i| SynthPacket::simple(1, i * 10, true, packet_bytes(1, i as u64, 96)))
            .collect();
        packets.push(cue(2, 200_000, 500, "the last line"));
        let bytes = synth.to_bytes(&packets);
        let budget = TextTrackBudget {
            bytes: bytes.len() as u64 / 4,
            elements: 1 << 20,
        };
        let read = read(&bytes, 100, budget).unwrap();
        eprintln!(
            "file {} bytes, consumed {} bytes, {} elements, read {} bytes, {} seeks",
            bytes.len(),
            read.consumed,
            read.elements,
            read.bytes_read,
            read.seeks
        );
        assert_eq!(read.cues.unwrap()[0].text, "the last line");
        // Counting what was read from the input would refuse this file.
        assert!(read.bytes_read > budget.bytes, "read {}", read.bytes_read);
        assert!(read.consumed <= budget.bytes);
        assert!(read.elements > 20_000);
    }

    /// The file with a last cluster of unknown size holding `blocks`, to
    /// its end.
    fn with_last_cluster(blocks: &[u8]) -> Vec<u8> {
        let synth = file(vec![SynthTrack::video(1, 10), SynthTrack::subtitles(2, 20)]);
        let mut bytes = synth.to_bytes(&[cue(2, 1_000, 500, "first line")]);
        ebml::put_id(&mut bytes, id::CLUSTER);
        bytes.extend_from_slice(&ebml::SIZE8_UNKNOWN);
        ebml::put_uint(&mut bytes, id::CLUSTER_TIMESTAMP, 2_000);
        bytes.extend_from_slice(blocks);
        bytes
    }

    #[test]
    fn a_block_too_short_for_its_track_number_is_not_passed_over() {
        // A block of one byte whose track number takes two, then another
        // block: the number is not read from the next element.
        let mut blocks = vec![];
        ebml::put_elem(&mut blocks, id::SIMPLE_BLOCK, &[0x40]);
        ebml::put_elem(&mut blocks, id::SIMPLE_BLOCK, &[0x81, 0, 0, 0x80, 1]);
        let error = read(&with_last_cluster(&blocks), 100, UNBOUNDED).unwrap_err();
        assert!(
            matches!(error, TextTrackError::Join(JoinError::Malformed { .. })),
            "{error:?}"
        );
    }

    #[test]
    fn a_file_cut_inside_a_track_number_is_truncated() {
        // A block of ten bytes whose three-byte track number is cut after
        // its second byte: the reader moves back to the block exactly and
        // finds the input truncated.
        let mut blocks = vec![];
        ebml::put_id(&mut blocks, id::SIMPLE_BLOCK);
        ebml::put_size(&mut blocks, 10);
        blocks.extend_from_slice(&[0x20, 0x00]);
        let error = read(&with_last_cluster(&blocks), 100, UNBOUNDED).unwrap_err();
        assert!(
            matches!(error, TextTrackError::Join(JoinError::Truncated { .. })),
            "{error:?}"
        );
    }

    #[test]
    fn a_file_cut_inside_a_passed_over_block_is_truncated() {
        let bytes = large_file();
        let cut = &bytes[..bytes.len() - (100 << 10)];
        let error = read(cut, 100, UNBOUNDED).unwrap_err();
        assert!(
            matches!(error, TextTrackError::Join(JoinError::Truncated { .. })),
            "{error:?}"
        );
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
