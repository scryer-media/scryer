//! JSON through `sonic-rs`: typed, one pass, borrowing, bounded.
//!
//! Decode straight into the type the caller uses. `T` may borrow (`&'a str`,
//! `Cow<'a, str>` with `#[serde(borrow)]`) from the input; borrow whenever the
//! result does not outlive the body.
//!
//! Every decode applies [`Limits`]: the input size is checked before parsing,
//! and nesting depth is bounded during the same pass (see [`Limits::max_depth`]).
//! The unbounded-looking [`from_slice`] and [`from_str`] apply
//! [`Limits::DEFAULT`].
//!
//! Input order:
//! 1. size against [`Limits::max_bytes`];
//! 2. for byte input, one UTF-8 check over the whole input (the standard
//!    library's validator), so invalid UTF-8 anywhere is
//!    [`JsonErrorKind::InvalidUtf8`] with its byte offset, the same as
//!    `sonic_rs::from_slice` would reject it, and the parser is then given
//!    a `&str` so it does not validate a second time;
//! 3. the decode, with the depth guard;
//! 4. trailing characters after the value are [`JsonErrorKind::Syntax`].
//!
//! Encoding ([`to_vec`], [`to_string`], [`to_writer`]) serializes from the
//! caller's type directly; never build a `Value` to serialize it.

mod depth;
mod error;
pub mod legacy;

use std::io;

use serde::{Deserialize, Serialize};

pub use error::{JsonError, JsonErrorKind};

use depth::{Depth, Guarded};

/// Bounds applied to one JSON decode.
///
/// Both are ceilings, not reservations: nothing is allocated up front from
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Largest accepted input in bytes, checked before any parsing.
    /// Values above `u32::MAX` are treated as `u32::MAX`, the parser's own
    /// ceiling.
    pub max_bytes: usize,
    /// Deepest accepted nesting of arrays and objects, counting the outermost
    /// container as level 1. Values above the parser's own cap are treated as
    /// one level below that parser's own cap: 253 for `sonic-rs`, 126 for the
    /// [`legacy`] path. The parser checks its cap before the codec's guard
    /// sees the container, so staying below it keeps every refusal
    /// [`JsonErrorKind::TooDeep`].
    pub max_depth: usize,
}

impl Limits {
    /// The bounds [`from_slice`] and [`from_str`] apply: 256 MiB and 128
    /// levels.
    ///
    /// Both sit far above any legitimate payload Scryer reads (the largest
    /// known bodies, download-client histories and discovery pages, are tens
    /// of MB and shallow). They exist so a hostile or broken peer
    /// cannot make the decoder parse without end or recurse without end. A
    /// caller that knows its payload passes tighter bounds to
    /// [`from_slice_bounded`].
    pub const DEFAULT: Self = Self {
        max_bytes: 256 * 1024 * 1024,
        max_depth: 128,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// `sonic-rs` refuses a 255th nested level itself, before any visitor runs;
/// one below its 254 keeps the refusal in the codec's guard.
const SONIC_MAX_DEPTH: usize = 253;

fn check_size(len: usize, limits: Limits) -> Result<(), JsonError> {
    let max = limits.max_bytes.min(u32::MAX as usize);
    if len > max {
        return Err(JsonError::too_large(len, max));
    }
    Ok(())
}

/// Decode `T` from JSON bytes with [`Limits::DEFAULT`].
pub fn from_slice<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, JsonError> {
    from_slice_bounded(bytes, Limits::DEFAULT)
}

/// Decode `T` from JSON text with [`Limits::DEFAULT`].
pub fn from_str<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, JsonError> {
    from_str_bounded(text, Limits::DEFAULT)
}

/// Decode `T` from JSON bytes within `limits`.
pub fn from_slice_bounded<'a, T: Deserialize<'a>>(
    bytes: &'a [u8],
    limits: Limits,
) -> Result<T, JsonError> {
    check_size(bytes.len(), limits)?;
    let text = std::str::from_utf8(bytes).map_err(JsonError::invalid_utf8)?;
    decode(text, limits)
}

/// Decode `T` from JSON text within `limits`.
pub fn from_str_bounded<'a, T: Deserialize<'a>>(
    text: &'a str,
    limits: Limits,
) -> Result<T, JsonError> {
    check_size(text.len(), limits)?;
    decode(text, limits)
}

fn decode<'a, T: Deserialize<'a>>(text: &'a str, limits: Limits) -> Result<T, JsonError> {
    let depth = Depth::new(limits.max_depth.min(SONIC_MAX_DEPTH));
    let mut de = sonic_rs::Deserializer::from_str(text);
    let value = match T::deserialize(Guarded::new(&mut de, &depth)) {
        Ok(value) => value,
        Err(error) if depth.exceeded() => {
            let line = (error.line() != 0).then_some(error.line());
            let column = line.and((error.column() != 0).then_some(error.column()));
            return Err(JsonError::too_deep(depth.limit(), line, column));
        }
        Err(error) => return Err(JsonError::from_sonic(error)),
    };
    de.end().map_err(JsonError::from_sonic)?;
    Ok(value)
}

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
    sonic_rs::to_writer(sonic_rs::writer::BufferedWriter::new(writer), value)
        .map_err(JsonError::from_sonic)
}
