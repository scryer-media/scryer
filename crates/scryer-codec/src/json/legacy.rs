//! Tolerant and `serde_json` decoding, for the two documented exceptions
//! only.
//!
//! Everything else uses the `sonic-rs` functions in the parent module. Use
//! this module only for:
//!
//! 1. **Replies from legacy WASM plugins:** [`from_slice`],
//!    [`from_slice_bounded`] and [`from_slice_seed`]. `sonic-rs` rejects
//!    invalid UTF-8 anywhere in the input, including inside fields the target
//!    type skips; `serde_json` checks only the strings it decodes. Plugins
//!    built before the host moved to `sonic-rs` can return such replies. Input
//!    that is valid UTF-8 is decoded by `sonic-rs`, exactly as the parent
//!    module does it; only input that is not goes to `serde_json`.
//! 2. **A library API that requires `serde_json` itself**, for example a
//!    type whose `Deserialize` is only implemented against a
//!    `serde_json::Deserializer`: [`from_str`] and [`from_str_bounded`], which
//!    always use `serde_json`.
//!
//! Mark each call site with the reason on the same line.
//!
//! # Which parser reads a reply
//!
//! `sonic-rs` reports invalid UTF-8 as one more syntax error, so its error
//! cannot be used to tell when to fall back. The input is checked once, by
//! the standard library's validator, before either parser runs; `sonic-rs` is
//! then given a `&str` and does not check again, and no input is decoded
//! twice.
//!
//! # Differences from the parent module
//!
//! Same signatures, limits and error type. Where `serde_json` decodes:
//!
//! - a skipped field may hold invalid UTF-8, and invalid UTF-8 inside a
//!   decoded string is reported as
//!   [`JsonErrorKind::Syntax`](super::JsonErrorKind::Syntax) (`serde_json`
//!   does not tell it apart from other string errors);
//! - the depth cap is 126, one below `serde_json`'s own 127, so the codec
//!   reports nesting as `TooDeep`. A reply that is valid UTF-8 has the parent
//!   module's higher cap.
//!
//! Item counts and the broken-or-wrong-shape check apply as in the parent
//! module, the check using `serde_json`'s own skipper.
//!
//! # Differences between the two parsers
//!
//! They agree on every well-formed document and target the plugin contracts
//! use, with one exception: `sonic-rs` reads `-0` and `-0.0` as `0.0`, while
//! `serde_json` keeps the sign. `sonic-rs` also does not check the four
//! digits of a `\u` escape inside a string the target skips, so it accepts a
//! malformed one there that `serde_json` refuses.

use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{DeserializeSeed, IgnoredAny};

use super::depth::Guarded;
use super::{JsonError, JsonErrorKind, Limits, check_size};

/// `serde_json` refuses a 128th nested level itself, before any visitor
/// runs; one below its 127 keeps the refusal in the codec's guard.
const SERDE_JSON_MAX_DEPTH: usize = 126;

/// The parser for a reply, chosen by whether the whole of it is UTF-8.
#[derive(Debug, PartialEq, Eq)]
enum Reply<'a> {
    /// Valid UTF-8, for `sonic-rs`.
    Text(&'a str),
    /// Not valid UTF-8, for `serde_json`.
    Bytes(&'a [u8]),
}

impl<'a> Reply<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        match std::str::from_utf8(bytes) {
            Ok(text) => Reply::Text(text),
            Err(_) => Reply::Bytes(bytes),
        }
    }
}

/// Decode `T` from JSON bytes that may hold invalid UTF-8 in fields `T`
/// skips, with [`Limits::DEFAULT`].
pub fn from_slice<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, JsonError> {
    from_slice_bounded(bytes, Limits::DEFAULT)
}

/// Decode `T` from JSON text with `serde_json` and [`Limits::DEFAULT`].
pub fn from_str<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, JsonError> {
    from_str_bounded(text, Limits::DEFAULT)
}

/// Decode `T` from JSON bytes that may hold invalid UTF-8 in fields `T`
/// skips, within `limits`.
pub fn from_slice_bounded<'a, T: Deserialize<'a>>(
    bytes: &'a [u8],
    limits: Limits,
) -> Result<T, JsonError> {
    decode_reply(bytes, PhantomData::<T>, limits)
}

/// Decode one reply through `seed`, with the tolerance of [`from_slice`] and
/// [`Limits::DEFAULT`]. The seed may hand parts of the reply on as they are
/// read, so nothing of it is held twice.
pub fn from_slice_seed<'a, S: DeserializeSeed<'a>>(
    bytes: &'a [u8],
    seed: S,
) -> Result<S::Value, JsonError> {
    decode_reply(bytes, seed, Limits::DEFAULT)
}

fn decode_reply<'a, S: DeserializeSeed<'a>>(
    bytes: &'a [u8],
    seed: S,
    limits: Limits,
) -> Result<S::Value, JsonError> {
    check_size(bytes.len(), limits)?;
    match Reply::new(bytes) {
        Reply::Text(text) => super::from_str_seed_bounded(text, seed, limits),
        // `serde_json` does not check UTF-8 in values it skips, so a second
        // pass cannot vouch for these bytes: the decode's own report stands.
        Reply::Bytes(bytes) => decode(serde_json::Deserializer::from_slice(bytes), seed, limits)
            .map_err(Failure::into_error),
    }
}

/// Decode `T` from JSON text with `serde_json` within `limits`.
pub fn from_str_bounded<'a, T: Deserialize<'a>>(
    text: &'a str,
    limits: Limits,
) -> Result<T, JsonError> {
    check_size(text.len(), limits)?;
    decode(
        serde_json::Deserializer::from_str(text),
        PhantomData::<T>,
        limits,
    )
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

fn decode<'a, R: serde_json::de::Read<'a>, S: DeserializeSeed<'a>>(
    mut de: serde_json::Deserializer<R>,
    seed: S,
    limits: Limits,
) -> Result<S::Value, Failure> {
    let budget = limits.budget(SERDE_JSON_MAX_DEPTH, 0);
    let value = match seed.deserialize(Guarded::new(&mut de, &budget)) {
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

#[cfg(test)]
mod tests {
    use super::Reply;

    #[test]
    fn only_a_reply_that_is_not_utf8_goes_to_serde_json() {
        assert_eq!(Reply::new(br#"{"id":1}"#), Reply::Text(r#"{"id":1}"#));
        assert_eq!(
            Reply::new("{\"name\":\"\u{e9}\u{1f600}\"}".as_bytes()),
            Reply::Text("{\"name\":\"\u{e9}\u{1f600}\"}")
        );
        assert_eq!(Reply::new(b"{\"id\":"), Reply::Text("{\"id\":"));
        assert_eq!(Reply::new(b""), Reply::Text(""));
        for invalid in [
            &b"{\"name\":\"\xff\"}"[..],
            b"{\"name\":\"\xe2\x82\"}",
            b"{\"id\":1}\xff",
        ] {
            assert_eq!(Reply::new(invalid), Reply::Bytes(invalid));
        }
    }
}
