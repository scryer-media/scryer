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
//! A writer failure is [`JsonErrorKind::Io`](super::JsonErrorKind::Io) and
//! keeps the writer's own `io::Error`: see [`JsonError::io_error`] and the
//! `From<JsonError> for io::Error` conversion.

use std::io;

use serde::Serialize;
use sonic_rs::writer::BufferedWriter;

use super::JsonError;

/// Serialize `value` to JSON bytes.
pub fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, JsonError> {
    sonic_rs::to_vec(value).map_err(JsonError::from_sonic)
}

/// Serialize `value` to a JSON string.
pub fn to_string<T: Serialize + ?Sized>(value: &T) -> Result<String, JsonError> {
    sonic_rs::to_string(value).map_err(JsonError::from_sonic)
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
    let result = sonic_rs::to_writer(BufferedWriter::new(&mut capture), value);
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
