//! `serde_json` decoding, for the two documented exceptions only.
//!
//! Everything else uses the `sonic-rs` functions in the parent module. Use
//! this path only:
//!
//! 1. **Replies from legacy WASM plugins.** `sonic-rs` rejects invalid UTF-8
//!    anywhere in the input, including inside fields the target type skips;
//!    `serde_json` checks only the strings it decodes. Plugins built before
//!    the host moved to `sonic-rs` can return such replies, so they keep
//!    decoding here.
//! 2. **A library API that requires `serde_json` itself**, for example a
//!    type whose `Deserialize` is only implemented against
//!    `serde_json::Value` or a `serde_json::Deserializer`.
//!
//! Mark each call site with the reason on the same line.
//!
//! Same signatures, limits and error type as the parent module. Differences:
//! invalid UTF-8 is not checked up front, so a skipped field may hold it and
//! invalid UTF-8 inside a decoded string is reported as
//! [`JsonErrorKind::Syntax`](super::JsonErrorKind::Syntax) (`serde_json` does
//! not tell it apart from other string errors); and the depth cap is 126, one
//! below `serde_json`'s own 127, so the codec reports nesting as `TooDeep`.

use serde::Deserialize;

use super::depth::{Depth, Guarded};
use super::{JsonError, Limits, check_size};

/// `serde_json` refuses a 128th nested level itself, before any visitor
/// runs; one below its 127 keeps the refusal in the codec's guard.
const SERDE_JSON_MAX_DEPTH: usize = 126;

/// Decode `T` from JSON bytes with `serde_json` and [`Limits::DEFAULT`].
pub fn from_slice<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, JsonError> {
    from_slice_bounded(bytes, Limits::DEFAULT)
}

/// Decode `T` from JSON text with `serde_json` and [`Limits::DEFAULT`].
pub fn from_str<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, JsonError> {
    from_str_bounded(text, Limits::DEFAULT)
}

/// Decode `T` from JSON bytes with `serde_json` within `limits`.
pub fn from_slice_bounded<'a, T: Deserialize<'a>>(
    bytes: &'a [u8],
    limits: Limits,
) -> Result<T, JsonError> {
    check_size(bytes.len(), limits)?;
    decode(serde_json::Deserializer::from_slice(bytes), limits)
}

/// Decode `T` from JSON text with `serde_json` within `limits`.
pub fn from_str_bounded<'a, T: Deserialize<'a>>(
    text: &'a str,
    limits: Limits,
) -> Result<T, JsonError> {
    check_size(text.len(), limits)?;
    decode(serde_json::Deserializer::from_str(text), limits)
}

fn decode<'a, R: serde_json::de::Read<'a>, T: Deserialize<'a>>(
    mut de: serde_json::Deserializer<R>,
    limits: Limits,
) -> Result<T, JsonError> {
    let depth = Depth::new(limits.max_depth.min(SERDE_JSON_MAX_DEPTH));
    let value = match T::deserialize(Guarded::new(&mut de, &depth)) {
        Ok(value) => value,
        Err(error) if depth.exceeded() => {
            let line = (error.line() != 0).then_some(error.line());
            let column = line.and((error.column() != 0).then_some(error.column()));
            return Err(JsonError::too_deep(depth.limit(), line, column));
        }
        Err(error) => return Err(JsonError::from_serde_json(error)),
    };
    de.end().map_err(JsonError::from_serde_json)?;
    Ok(value)
}
