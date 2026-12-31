//! Shifting every cue of a text subtitle by a fixed offset.
//!
//! Works on the file's bytes line by line: only the ASCII timestamps of cue
//! lines are rewritten, so text in any ASCII-compatible encoding is kept
//! byte for byte. SRT and WebVTT cue timing lines (`start --> end`) and
//! ASS/SSA `Dialogue:` and `Comment:` lines are shifted; a time that would
//! fall before zero is held at zero. UTF-16 files are not shifted.

/// The largest shift accepted either way: ten hours.
pub const MAX_SUBTITLE_SHIFT_MS: i64 = 10 * 60 * 60 * 1000;

/// The timing syntax a subtitle file uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueTiming {
    /// SRT and WebVTT: `00:01:02,345 --> 00:01:04,000`.
    Arrow,
    /// ASS and SSA: `Dialogue: 0,0:01:02.34,0:01:04.00,...`.
    Ass,
}

impl CueTiming {
    /// The timing syntax of a file with this extension and content, or
    /// `None` for one that cannot be shifted.
    pub fn detect(extension: Option<&str>, content: &[u8]) -> Option<Self> {
        if content.starts_with(&[0xFF, 0xFE]) || content.starts_with(&[0xFE, 0xFF]) {
            return None;
        }
        match extension.map(str::to_ascii_lowercase).as_deref() {
            Some("srt" | "vtt") => return Some(Self::Arrow),
            Some("ass" | "ssa") => return Some(Self::Ass),
            _ => {}
        }
        if content.windows(3).any(|window| window == b"-->") {
            return Some(Self::Arrow);
        }
        if content
            .split(|byte| *byte == b'\n')
            .any(|line| trim_start(line).starts_with(b"Dialogue:"))
        {
            return Some(Self::Ass);
        }
        None
    }
}

/// The result of a shift: the new bytes and how many cues moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShiftedSubtitle {
    pub content: Vec<u8>,
    pub cues: usize,
}

/// `content` with every cue moved by `offset_ms` (later when positive).
pub fn shift_subtitle(content: &[u8], timing: CueTiming, offset_ms: i64) -> ShiftedSubtitle {
    let mut out = Vec::with_capacity(content.len() + 16);
    let mut cues = 0;
    let mut lines = content.split(|byte| *byte == b'\n').peekable();
    while let Some(line) = lines.next() {
        let shifted = match timing {
            CueTiming::Arrow => shift_arrow_line(line, offset_ms),
            CueTiming::Ass => shift_ass_line(line, offset_ms),
        };
        match shifted {
            Some(shifted) => {
                cues += 1;
                out.extend_from_slice(&shifted);
            }
            None => out.extend_from_slice(line),
        }
        if lines.peek().is_some() {
            out.push(b'\n');
        }
    }
    ShiftedSubtitle { content: out, cues }
}

fn trim_start(line: &[u8]) -> &[u8] {
    let start = line
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .unwrap_or(line.len());
    &line[start..]
}

/// One parsed timestamp and how it was written.
#[derive(Clone, Copy, Debug)]
struct Stamp {
    ms: i64,
    hours_written: bool,
    /// `,` or `.` before the fraction.
    separator: u8,
    /// Digits of the fraction: 3 for SRT and WebVTT, 2 for ASS.
    fraction_digits: u32,
}

/// Parses `[h+:]mm:ss[,.]f+` at the start of `text`; returns the stamp and
/// the bytes it used.
fn parse_stamp(text: &[u8]) -> Option<(Stamp, usize)> {
    let mut fields = [0i64; 3];
    let mut count = 0;
    let mut at = 0;
    loop {
        let start = at;
        while at < text.len() && text[at].is_ascii_digit() {
            at += 1;
        }
        if at == start || at - start > 9 || count == 3 {
            return None;
        }
        fields[count] = std::str::from_utf8(&text[start..at]).ok()?.parse().ok()?;
        count += 1;
        match text.get(at) {
            Some(b':') => at += 1,
            Some(&separator @ (b',' | b'.')) => {
                at += 1;
                let start = at;
                while at < text.len() && text[at].is_ascii_digit() {
                    at += 1;
                }
                let digits = (at - start) as u32;
                if !(1..=3).contains(&digits) || count < 2 {
                    return None;
                }
                let fraction: i64 = std::str::from_utf8(&text[start..at]).ok()?.parse().ok()?;
                let fraction_ms = fraction * 10i64.pow(3 - digits);
                let (hours, minutes, seconds) = if count == 3 {
                    (fields[0], fields[1], fields[2])
                } else {
                    (0, fields[0], fields[1])
                };
                if minutes > 59 || seconds > 59 {
                    return None;
                }
                let ms = ((hours * 60 + minutes) * 60 + seconds) * 1000 + fraction_ms;
                return Some((
                    Stamp {
                        ms,
                        hours_written: count == 3,
                        separator,
                        fraction_digits: digits,
                    },
                    at,
                ));
            }
            _ => return None,
        }
    }
}

fn format_stamp(stamp: Stamp, ms: i64, pad_hours: bool) -> Vec<u8> {
    let ms = ms.max(0);
    let hours = ms / 3_600_000;
    let minutes = ms / 60_000 % 60;
    let seconds = ms / 1000 % 60;
    let fraction = (ms % 1000) / 10i64.pow(3 - stamp.fraction_digits);
    let width = stamp.fraction_digits as usize;
    let sep = stamp.separator as char;
    let text = if stamp.hours_written || hours > 0 {
        if pad_hours {
            format!("{hours:02}:{minutes:02}:{seconds:02}{sep}{fraction:0width$}")
        } else {
            format!("{hours}:{minutes:02}:{seconds:02}{sep}{fraction:0width$}")
        }
    } else {
        format!("{minutes:02}:{seconds:02}{sep}{fraction:0width$}")
    };
    text.into_bytes()
}

fn shift_arrow_line(line: &[u8], offset_ms: i64) -> Option<Vec<u8>> {
    let arrow = line.windows(3).position(|window| window == b"-->")?;
    let lead = line.len() - trim_start(line).len();
    let (start, start_len) = parse_stamp(&line[lead..])?;
    if !line[lead + start_len..arrow]
        .iter()
        .all(u8::is_ascii_whitespace)
    {
        return None;
    }
    let after_arrow = arrow + 3;
    let gap = line[after_arrow..]
        .iter()
        .take_while(|byte| byte.is_ascii_whitespace())
        .count();
    let end_at = after_arrow + gap;
    let (end, end_len) = parse_stamp(&line[end_at..])?;
    let mut out = Vec::with_capacity(line.len() + 4);
    out.extend_from_slice(&line[..lead]);
    out.extend_from_slice(&format_stamp(start, start.ms + offset_ms, true));
    out.extend_from_slice(&line[lead + start_len..end_at]);
    out.extend_from_slice(&format_stamp(end, end.ms + offset_ms, true));
    out.extend_from_slice(&line[end_at + end_len..]);
    Some(out)
}

fn shift_ass_line(line: &[u8], offset_ms: i64) -> Option<Vec<u8>> {
    let lead = line.len() - trim_start(line).len();
    let body = &line[lead..];
    let prefix = if body.starts_with(b"Dialogue:") {
        b"Dialogue:".len()
    } else if body.starts_with(b"Comment:") {
        b"Comment:".len()
    } else {
        return None;
    };
    // Layer (or Marked), Start, End: the times are the second and third
    // fields in every ASS and SSA event format.
    let fields_at = lead + prefix;
    let first_comma = fields_at + line[fields_at..].iter().position(|b| *b == b',')?;
    let start_at = first_comma + 1;
    let (start, start_len) = parse_stamp(&line[start_at..])?;
    if line.get(start_at + start_len) != Some(&b',') {
        return None;
    }
    let end_at = start_at + start_len + 1;
    let (end, end_len) = parse_stamp(&line[end_at..])?;
    if line.get(end_at + end_len) != Some(&b',') {
        return None;
    }
    let mut out = Vec::with_capacity(line.len() + 4);
    out.extend_from_slice(&line[..start_at]);
    out.extend_from_slice(&format_stamp(start, start.ms + offset_ms, false));
    out.push(b',');
    out.extend_from_slice(&format_stamp(end, end.ms + offset_ms, false));
    out.extend_from_slice(&line[end_at + end_len..]);
    Some(out)
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn srt_cues_move_and_text_is_kept_byte_for_byte() {
        let srt = b"1\r\n00:00:01,000 --> 00:00:02,500\r\nCaf\xe9 line\r\n\r\n2\r\n00:59:59,900 --> 01:00:00,100\r\nNext\r\n";
        let shifted = shift_subtitle(srt, CueTiming::Arrow, 250);
        assert_eq!(shifted.cues, 2);
        assert_eq!(
            shifted.content,
            b"1\r\n00:00:01,250 --> 00:00:02,750\r\nCaf\xe9 line\r\n\r\n2\r\n01:00:00,150 --> 01:00:00,350\r\nNext\r\n".to_vec()
        );
    }

    #[test]
    fn times_before_zero_are_held_at_zero() {
        let srt = b"1\n00:00:01,000 --> 00:00:03,000\nLine\n";
        let shifted = shift_subtitle(srt, CueTiming::Arrow, -2000);
        assert_eq!(
            shifted.content,
            b"1\n00:00:00,000 --> 00:00:01,000\nLine\n".to_vec()
        );
    }

    #[test]
    fn webvtt_keeps_short_stamps_and_cue_settings() {
        let vtt = b"WEBVTT\n\n00:01.000 --> 00:02.000 align:start\nLine\n";
        let shifted = shift_subtitle(vtt, CueTiming::Arrow, 61_000);
        assert_eq!(
            shifted.content,
            b"WEBVTT\n\n01:02.000 --> 01:03.000 align:start\nLine\n".to_vec()
        );
    }

    #[test]
    fn ass_dialogue_and_comment_lines_move_and_text_commas_stay() {
        let ass = b"[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:01.00,0:00:02.50,Default,,0,0,0,,Hello, world\nComment: 0,0:00:03.00,0:00:04.00,Default,,0,0,0,,Note\n";
        let shifted = shift_subtitle(ass, CueTiming::Ass, 1_005);
        assert_eq!(shifted.cues, 2);
        assert_eq!(
            shifted.content,
            b"[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:02.00,0:00:03.50,Default,,0,0,0,,Hello, world\nComment: 0,0:00:04.00,0:00:05.00,Default,,0,0,0,,Note\n".to_vec()
        );
    }

    #[test]
    fn lines_that_only_look_like_timing_are_left_alone() {
        let srt = b"1\n00:00:01,000 --> 00:00:02,000\nShe said --> go\n";
        let shifted = shift_subtitle(srt, CueTiming::Arrow, 1000);
        assert_eq!(shifted.cues, 1);
        assert!(shifted.content.ends_with(b"She said --> go\n"));
    }

    #[test]
    fn detection_reads_extension_then_content_and_refuses_utf16() {
        assert_eq!(CueTiming::detect(Some("SRT"), b""), Some(CueTiming::Arrow));
        assert_eq!(CueTiming::detect(Some("ssa"), b""), Some(CueTiming::Ass));
        assert_eq!(
            CueTiming::detect(None, b"Dialogue: 0,0:00:01.00,0:00:02.00,,"),
            Some(CueTiming::Ass)
        );
        assert_eq!(CueTiming::detect(Some("srt"), &[0xFF, 0xFE, b'1']), None);
        assert_eq!(CueTiming::detect(Some("sub"), b"{1}{2}text"), None);
    }
}
