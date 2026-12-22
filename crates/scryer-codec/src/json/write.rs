//! JSON encoding.
//!
//! Compact output ([`to_vec`], [`to_string`], [`to_writer`]) for anything a
//! program reads back: stored columns, request bodies, wire messages. Pretty
//! output ([`to_vec_pretty`], [`to_string_pretty`], [`to_writer_pretty`])
//! for files and text a person reads: exported settings, sidecar files,
//! diagnostics. Pretty output is two-space indented with `": "` between a
//! key and its value, byte for byte the same as `serde_json`'s pretty
//! printer, so files written before the move to the codec compare equal.
//!
//! Every function serializes from the caller's type directly; never build a
//! `Value` to serialize it.
//!
//! Compact output reserves for the text it writes, not for the worst case.
//! `sonic-rs` reserves six bytes for every byte of a string before it writes
//! it, the size it would have if every byte needed a `\u` escape: 240 MB for
//! 40 MB of base64. [`PiecewiseStrings`] writes a long string in pieces, so
//! that the worst case is reserved for one piece at a time.
//!
//! A writer failure is [`JsonErrorKind::Io`](super::JsonErrorKind::Io) and
//! keeps the writer's own `io::Error`: see [`JsonError::io_error`] and the
//! `From<JsonError> for io::Error` conversion.

use std::io;

use serde::Serialize;
use sonic_rs::format::{CompactFormatter, Formatter};
use sonic_rs::writer::{BufferedWriter, WriteExt};

use super::JsonError;

/// The longest piece of a string written at once, in bytes.
const PIECE: usize = 4096;

/// What `sonic-rs` reserves to write one piece.
const PIECE_RESERVE: usize = PIECE * 6 + 35;

/// Serialize `value` to JSON bytes.
pub fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, JsonError> {
    let mut encoded = Vec::with_capacity(128);
    value
        .serialize(&mut sonic_rs::Serializer::with_formatter(
            &mut encoded,
            PiecewiseStrings { keeps_output: true },
        ))
        .map_err(JsonError::from_sonic)?;
    Ok(encoded)
}

/// Serialize `value` to a JSON string.
pub fn to_string<T: Serialize + ?Sized>(value: &T) -> Result<String, JsonError> {
    String::from_utf8(to_vec(value)?).map_err(|error| {
        JsonError::io(io::Error::new(
            io::ErrorKind::InvalidData,
            error.utf8_error(),
        ))
    })
}

/// Serialize `value` as JSON into `writer`.
///
/// Output is staged in a small buffer and written with `write_all`; the
/// writer is not flushed.
pub fn to_writer<W: io::Write, T: Serialize + ?Sized>(
    writer: W,
    value: &T,
) -> Result<(), JsonError> {
    let mut capture = Capture::new(writer);
    let result = value.serialize(&mut sonic_rs::Serializer::with_formatter(
        BufferedWriter::new(&mut capture),
        PiecewiseStrings {
            keeps_output: false,
        },
    ));
    capture.finish(result)
}

/// Serialize `value` to indented JSON bytes.
pub fn to_vec_pretty<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, JsonError> {
    sonic_rs::to_vec_pretty(value).map_err(JsonError::from_sonic)
}

/// Serialize `value` to an indented JSON string.
pub fn to_string_pretty<T: Serialize + ?Sized>(value: &T) -> Result<String, JsonError> {
    sonic_rs::to_string_pretty(value).map_err(JsonError::from_sonic)
}

/// Serialize `value` as indented JSON into `writer`.
///
/// Output is staged in a small buffer and written with `write_all`; the
/// writer is not flushed.
pub fn to_writer_pretty<W: io::Write, T: Serialize + ?Sized>(
    writer: W,
    value: &T,
) -> Result<(), JsonError> {
    let mut capture = Capture::new(writer);
    let result = sonic_rs::to_writer_pretty(BufferedWriter::new(&mut capture), value);
    capture.finish(result)
}

/// Compact JSON, the bytes [`CompactFormatter`] writes.
#[derive(Clone, Copy)]
struct PiecewiseStrings {
    /// The writer holds the whole output, so room for a long string is worth
    /// reserving once. A writer that passes output on needs one piece only.
    keeps_output: bool,
}

impl Formatter for PiecewiseStrings {
    fn write_string_fast<W>(
        &mut self,
        writer: &mut W,
        value: &str,
        need_quote: bool,
    ) -> io::Result<()>
    where
        W: ?Sized + WriteExt,
    {
        if value.len() <= PIECE {
            return CompactFormatter.write_string_fast(writer, value, need_quote);
        }
        if self.keeps_output {
            // Room for the text as it is, its quotes and the last piece, so
            // that a text without escapes never grows the buffer again.
            writer.reserve_with(value.len() + 2 + PIECE_RESERVE)?;
        }
        if need_quote {
            writer.write_all(b"\"")?;
        }
        let mut rest = value;
        while !rest.is_empty() {
            let (piece, after) = rest.split_at(rest.floor_char_boundary(PIECE));
            CompactFormatter.write_string_fast(writer, piece, false)?;
            rest = after;
        }
        if need_quote {
            writer.write_all(b"\"")?;
        }
        Ok(())
    }
}

/// Passes writes through and keeps the first error the writer returns, so
/// the caller gets that error back rather than the serializer's wrapping of
/// it.
struct Capture<W> {
    inner: W,
    error: Option<io::Error>,
}

impl<W> Capture<W> {
    fn new(inner: W) -> Self {
        Self { inner, error: None }
    }

    fn finish(self, result: sonic_rs::Result<()>) -> Result<(), JsonError> {
        match (result, self.error) {
            (Ok(()), _) => Ok(()),
            (Err(_), Some(error)) => Err(JsonError::io(error)),
            (Err(error), None) => Err(JsonError::from_sonic(error)),
        }
    }

    /// Keep `error` and hand the serializer a stand-in of the same kind.
    fn keep(&mut self, error: io::Error) -> io::Error {
        let kind = error.kind();
        self.error.get_or_insert(error);
        io::Error::from(kind)
    }
}

impl<W: io::Write> io::Write for Capture<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.inner.write(buf) {
            // `write_all` callers retry an interrupted write; it is no failure.
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Err(error),
            result => result.map_err(|error| self.keep(error)),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.inner.write_all(buf).map_err(|error| self.keep(error))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush().map_err(|error| self.keep(error))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// `text` encodes to `expected` through every compact function, and to
    /// what `sonic-rs` writes on its own.
    fn assert_encodes(text: &str, expected: &str) {
        assert!(to_vec(text).unwrap() == expected.as_bytes(), "to_vec");
        assert!(to_string(text).unwrap() == expected, "to_string");
        let mut written = Vec::new();
        to_writer(&mut written, text).unwrap();
        assert!(written == expected.as_bytes(), "to_writer");
        assert!(
            sonic_rs::to_vec(text).unwrap() == expected.as_bytes(),
            "sonic-rs"
        );
    }

    #[test]
    fn a_long_string_reserves_its_own_length() {
        let text = "A".repeat(8 * 1024 * 1024);
        let encoded = to_vec(&text).unwrap();
        assert_eq!(encoded.len(), text.len() + 2);
        assert!(encoded.capacity() <= text.len() + 128 + 2 + PIECE_RESERVE);
        assert_encodes(&text, &format!("\"{text}\""));
    }

    #[test]
    fn short_strings_keep_their_escapes() {
        assert_encodes("", r#""""#);
        assert_encodes("a\"b\\c/d", r#""a\"b\\c/d""#);
        assert_encodes(
            "\u{0}\u{1}\u{8}\t\n\u{b}\u{c}\r\u{1f}\u{7f}",
            "\"\\u0000\\u0001\\b\\t\\n\\u000b\\f\\r\\u001f\u{7f}\"",
        );
        assert_encodes("é漢😀", "\"é漢😀\"");
    }

    /// Escapes, control characters and characters of every width, across many
    /// pieces and at every offset from a boundary.
    #[test]
    fn pieces_join_into_the_whole_string() {
        for lead in 0..16 {
            let mut text = "x".repeat(PIECE - 8 + lead);
            let mut expected = format!("\"{text}");
            for _ in 0..PIECE {
                text.push_str("é漢😀\"\\\n\u{1}");
                expected.push_str("é漢😀\\\"\\\\\\n\\u0001");
            }
            expected.push('"');
            assert!(text.len() > PIECE * 8);
            assert_encodes(&text, &expected);
        }
    }

    #[test]
    fn an_escape_on_a_boundary_is_written_once() {
        for (raw, escaped) in [("\"", "\\\""), ("\\", "\\\\"), ("\u{1}", "\\u0001")] {
            // The last byte of the first piece, then the first of the second.
            for before in [PIECE - 1, PIECE] {
                let head = "x".repeat(before);
                assert_encodes(
                    &format!("{head}{raw}tail"),
                    &format!("\"{head}{escaped}tail\""),
                );
            }
        }
        // Exactly one piece, and one of nothing but escapes.
        let whole = "x".repeat(PIECE);
        assert_encodes(&whole, &format!("\"{whole}\""));
        assert_encodes(
            &"\u{1}".repeat(PIECE * 2 + 1),
            &format!("\"{}\"", "\\u0001".repeat(PIECE * 2 + 1)),
        );
    }

    #[test]
    fn a_long_key_and_a_displayed_value_are_quoted_once() {
        struct Shown<'a>(&'a str);
        impl Serialize for Shown<'_> {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self.0)
            }
        }

        let long = "k".repeat(PIECE * 2);
        let map = BTreeMap::from([(long.as_str(), long.as_str())]);
        assert!(to_string(&map).unwrap() == format!("{{\"{long}\":\"{long}\"}}"));
        assert!(to_string(&Shown(&long)).unwrap() == format!("\"{long}\""));
    }
}
