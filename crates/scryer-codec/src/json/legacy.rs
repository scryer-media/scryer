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
//! Item counts and the broken-or-wrong-shape check apply as in the parent
//! module, the check using `serde_json`'s own skipper.

use serde::Deserialize;
use serde::de::IgnoredAny;

use super::depth::Guarded;
use super::{JsonError, JsonErrorKind, Limits, check_size};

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
    decode(serde_json::Deserializer::from_slice(bytes), limits).map_err(|error| {
        match std::str::from_utf8(bytes) {
            Ok(text) => classified(error, serde_json::from_str::<IgnoredAny>(text)),
            // `serde_json` does not check UTF-8 in values it skips, so the
            // check cannot vouch for these bytes: the decode's own report
            // stands.
            Err(_) => error.into_error(),
        }
    })
}

/// Decode `T` from JSON text with `serde_json` within `limits`.
pub fn from_str_bounded<'a, T: Deserialize<'a>>(
    text: &'a str,
    limits: Limits,
) -> Result<T, JsonError> {
    check_size(text.len(), limits)?;
    decode(serde_json::Deserializer::from_str(text), limits)
        .map_err(|error| classified(error, serde_json::from_str::<IgnoredAny>(text)))
}

/// The failed decode's error, or the first fault in the input when the
/// input is not well-formed. Bounds are kept as they are.
fn classified(error: Failure, check: Result<IgnoredAny, serde_json::Error>) -> JsonError {
    match error {
        Failure::Settled(error) => error,
        Failure::Decode(error) => match check {
            Ok(IgnoredAny) => error.reclassified(JsonErrorKind::Data),
            Err(broken) => JsonError::from_serde_json(broken),
        },
    }
}

impl Failure {
    fn into_error(self) -> JsonError {
        match self {
            Failure::Settled(error) | Failure::Decode(error) => error,
        }
    }
}

enum Failure {
    /// A codec bound was passed, or trailing characters follow the value;
    /// reported as it is.
    Settled(JsonError),
    /// The decode itself failed; still to be checked against the input.
    Decode(JsonError),
}

fn decode<'a, R: serde_json::de::Read<'a>, T: Deserialize<'a>>(
    mut de: serde_json::Deserializer<R>,
    limits: Limits,
) -> Result<T, Failure> {
    let budget = limits.budget(SERDE_JSON_MAX_DEPTH, 0);
    let value = match T::deserialize(Guarded::new(&mut de, &budget)) {
        Ok(value) => value,
        Err(error) => {
            let error = JsonError::from_fault(error, JsonError::from_serde_json);
            return Err(match budget.refusal(error.line(), error.column(), None) {
                Some(refusal) => Failure::Settled(refusal),
                None => Failure::Decode(error),
            });
        }
    };
    // Trailing characters are broken input whatever the check would say.
    de.end()
        .map_err(|error| Failure::Settled(JsonError::from_serde_json(error)))?;
    Ok(value)
}
