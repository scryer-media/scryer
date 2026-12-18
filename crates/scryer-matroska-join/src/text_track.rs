//! Reading the cue times and text of one embedded text subtitle track.
//!
//! Only uncompressed text tracks are read: `S_TEXT/UTF8`, `S_TEXT/ASS`,
//! `S_TEXT/SSA` and `S_TEXT/WEBVTT`, without ContentEncodings. A block needs
//! a BlockDuration (or the track's DefaultDuration) to give a cue an end,
//! and laced blocks are skipped. The input is read front to back once; one
//! block is held at a time, and at most `max_cues` cues are kept.

use std::io::Read;

use crate::ebml::id;
use crate::reader::MkvReader;
use crate::{JoinError, JoinLimits};

/// The Matroska TrackType of subtitle tracks.
const SUBTITLE_TRACK: u64 = 17;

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

/// The cues of the input's subtitle track number `ordinal` (counting only
/// subtitle tracks, from 0, in the order the Tracks element lists them),
/// or `None` when that track is missing, not a text track, or compressed.
pub fn text_track_cues<R: Read>(
    r: R,
    limits: &JoinLimits,
    ordinal: usize,
    max_cues: usize,
) -> Result<Option<Vec<TextCue>>, JoinError> {
    let input = crate::error::InputRef::Output;
    let mut reader = MkvReader::open(r, limits).map_err(|e| e.with(input))?;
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
    let scale = i128::from(reader.header.timestamp_scale.max(1));
    let to_ms = |ticks: i128| (ticks * scale / 1_000_000) as i64;

    let mut cues = Vec::new();
    while let Some(block) = reader.next_block().map_err(|e| e.with(input))? {
        if block.track != number || block.flags & 0x06 != 0 {
            continue;
        }
        let duration_ticks = match (block.duration, default_duration_ns) {
            (Some(ticks), _) => i128::from(ticks),
            (None, Some(ns)) => i128::from(ns) / scale,
            (None, None) => continue,
        };
        let text = cue_text(block.data(), codec);
        if text.is_empty() {
            continue;
        }
        let start = i128::from(block.ts);
        cues.push(TextCue {
            start_ms: to_ms(start).max(0),
            end_ms: to_ms(start + duration_ticks).max(0),
            text,
        });
        if cues.len() >= max_cues {
            break;
        }
    }
    cues.sort_by_key(|cue| cue.start_ms);
    Ok(Some(cues))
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
        let limits = JoinLimits::default();

        let first = text_track_cues(&bytes[..], &limits, 0, 100)
            .unwrap()
            .unwrap();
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
        let second = text_track_cues(&bytes[..], &limits, 1, 100)
            .unwrap()
            .unwrap();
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
        let limits = JoinLimits::default();
        assert_eq!(text_track_cues(&bytes[..], &limits, 0, 100).unwrap(), None);
        assert_eq!(text_track_cues(&bytes[..], &limits, 1, 100).unwrap(), None);
        assert_eq!(text_track_cues(&bytes[..], &limits, 2, 100).unwrap(), None);
    }

    #[test]
    fn cues_stop_at_the_limit() {
        let synth = file(vec![SynthTrack::video(1, 10), SynthTrack::subtitles(2, 20)]);
        let packets: Vec<_> = (0..10)
            .map(|i| cue(2, i * 1_000, 500, &format!("line {i}")))
            .collect();
        let bytes = synth.to_bytes(&packets);
        let cues = text_track_cues(&bytes[..], &JoinLimits::default(), 0, 3)
            .unwrap()
            .unwrap();
        assert_eq!(cues.len(), 3);
    }
}
