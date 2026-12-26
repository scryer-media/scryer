//! JSON through `sonic-rs`: typed, one pass, borrowing, bounded.
//!
//! Decode straight into the type the caller uses. `T` may borrow (`&'a str`,
//! `Cow<'a, str>` with `#[serde(borrow)]`) from the input; borrow whenever the
//! result does not outlive the body.
//!
//! Every decode applies [`Limits`]: the input size is checked before parsing,
//! and nesting depth and item counts are bounded during the same pass (see
//! [`Limits::max_depth`], [`Limits::max_items`], [`Limits::max_nodes`]).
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
//! 3. the decode, with the depth and item guard;
//! 4. trailing characters after the value are [`JsonErrorKind::Syntax`].
//!
//! # Which function
//!
//! - A body to decode whole into a type: [`from_slice`] / [`from_str`], or
//!   the `_bounded` forms with the caller's [`Limits`].
//! - A body whose top-level array (or an array under a fixed path of object
//!   keys, such as `{"result": [...]}`) is too large to hold decoded:
//!   [`array_items`] / [`array_items_at`], one element at a time.
//! - Third-party JSON whose fields change type, arrive as numbers in
//!   strings, or repeat keys: decode into the field types of [`lenient`].
//! - A reply from a legacy WASM plugin, or a library API that requires
//!   `serde_json` itself: [`legacy`], for those two exceptions only.
//! - Encoding: [`to_vec`], [`to_string`], [`to_writer`]; human-readable
//!   files and logs: [`to_vec_pretty`], [`to_string_pretty`],
//!   [`to_writer_pretty`]. Serialize from the caller's type directly; never
//!   build a `Value` to serialize it.
//!
//! A type that checks what it read refuses it with [`refuse`] and a fixed
//! reason, which the error then carries. Text built at run time is dropped:
//! it may quote the input.
//!
//! # Telling broken JSON from the wrong shape
//!
//! Neither `sonic-rs` nor `serde_json` reports this reliably on its own: a
//! struct handed too long an array, an enum handed a number, or a map key
//! that is not a number comes back as a syntax error, and a document that
//! is broken after the first type mismatch comes back as a data error. So
//! when a decode fails for any reason other than a bound, the codec checks
//! the whole input once with the parser's validating skipper (no values
//! built, no allocation beyond the skipper's own stack):
//!
//! - input not well-formed: [`JsonErrorKind::Syntax`] or
//!   [`JsonErrorKind::UnexpectedEnd`], with the position of the first fault
//!   in the document;
//! - input well-formed: [`JsonErrorKind::Data`], with the position the
//!   decode stopped at.
//!
//! The check runs only on the failure path, never after a successful decode;
//! it costs one more pass over the input when a decode fails. A number
//! written correctly but out of range for its target (`256` for a `u8`,
//! `1e400`) is well-formed, so it is `Data`. Bounds win: past
//! [`Limits::max_bytes`], [`Limits::max_depth`], [`Limits::max_items`] or
//! [`Limits::max_nodes`] the error is `TooLarge`, `TooDeep` or `TooMany`
//! whatever else is wrong.

mod cause;
mod depth;
mod error;
mod fault;
pub mod legacy;
pub mod lenient;
mod stream;
mod write;

use serde::Deserialize;
use serde::de::{DeserializeSeed, IgnoredAny};

pub use cause::{DeclaredName, ExpectedValue, FoundValue, JsonCause};
pub use error::{CountLimit, JsonError, JsonErrorKind, StreamShape};
pub use fault::refuse;
pub use stream::{ArrayItems, array_items, array_items_at};
pub use write::{to_string, to_string_pretty, to_vec, to_vec_pretty, to_writer, to_writer_pretty};

use depth::{Budget, Guarded};

/// Bounds applied to one JSON decode.
///
/// All are ceilings, not reservations: nothing is allocated up front from
/// them. Build one from [`Limits::DEFAULT`] with the `with_` methods, or with
/// `..Limits::DEFAULT`, so a bound added later keeps its default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Largest accepted input in bytes, checked before any parsing.
    /// Values above `u32::MAX` are treated as `u32::MAX`, the parser's own
    /// ceiling.
    pub max_bytes: usize,
    /// Deepest accepted nesting of arrays and objects, counting the outermost
    /// container as level 1. Values above the parser's own cap are treated as
    /// one level below that parser's own cap: 253 for `sonic-rs`, 126 where
    /// the [`legacy`] module decodes with `serde_json`. The parser checks its
    /// cap before the codec's guard sees the container, so staying below it
    /// keeps every refusal [`JsonErrorKind::TooDeep`].
    pub max_depth: usize,
    /// Most elements in any one array and members in any one object. Every
    /// element and member the decode reads counts, a member a struct does
    /// not know included; what sits inside a skipped value does not (see
    /// [`Limits::max_nodes`]).
    pub max_items: usize,
    /// Most elements and members, added up over every array and object the
    /// decode reads in the whole document. The contents of values the
    /// target type skips (`IgnoredAny`, unknown fields) are not counted:
    /// nothing is built from them, and [`Limits::max_bytes`] bounds the work
    /// of skipping them.
    pub max_nodes: usize,
}

impl Limits {
    /// The bounds [`from_slice`] and [`from_str`] apply: 256 MiB, 128
    /// levels, 2^24 (16,777,216) items in one array or object and 2^26
    /// (67,108,864) items in the document.
    ///
    /// All sit far above any legitimate payload Scryer reads (the largest
    /// known bodies, download-client histories and discovery pages, are tens
    /// of MB, shallow, and hold rows in the hundreds of thousands). They
    /// exist so a hostile or broken peer cannot make the decoder parse
    /// without end, recurse without end, or build containers without end. A
    /// caller that knows its payload passes tighter bounds to
    /// [`from_slice_bounded`].
    pub const DEFAULT: Self = Self {
        max_bytes: 256 * 1024 * 1024,
        max_depth: 128,
        max_items: 1 << 24,
        max_nodes: 1 << 26,
    };

    /// The same bounds with [`Limits::max_bytes`] set.
    pub const fn with_max_bytes(self, max_bytes: usize) -> Self {
        Self { max_bytes, ..self }
    }

    /// The same bounds with [`Limits::max_depth`] set.
    pub const fn with_max_depth(self, max_depth: usize) -> Self {
        Self { max_depth, ..self }
    }

    /// The same bounds with [`Limits::max_items`] set.
    pub const fn with_max_items(self, max_items: usize) -> Self {
        Self { max_items, ..self }
    }

    /// The same bounds with [`Limits::max_nodes`] set.
    pub const fn with_max_nodes(self, max_nodes: usize) -> Self {
        Self { max_nodes, ..self }
    }

    /// The guard for a decode whose outermost value sits at nesting level
    /// `level`, with depth held below `parser_cap`.
    fn budget(self, parser_cap: usize, level: usize) -> Budget {
        Budget::new(
            self.max_depth.min(parser_cap),
            self.max_items,
            self.max_nodes,
            level,
        )
    }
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

/// Decode one JSON document from `text` through `seed` within `limits`. The
/// seed may borrow from `text` and may hand parts of it on (a feed's items,
/// say) as they are read, so nothing of the document is held twice.
pub fn from_str_seed_bounded<'a, S: DeserializeSeed<'a>>(
    text: &'a str,
    seed: S,
    limits: Limits,
) -> Result<S::Value, JsonError> {
    check_size(text.len(), limits)?;
    decode_seed_within(text, seed, &limits.budget(SONIC_MAX_DEPTH, 0))
}

fn decode<'a, T: Deserialize<'a>>(text: &'a str, limits: Limits) -> Result<T, JsonError> {
    decode_within(text, &limits.budget(SONIC_MAX_DEPTH, 0))
}

/// Decode `T` from the whole of `text` under a guard that may be shared
/// with other decodes of the same document.
pub(crate) fn decode_within<'a, T: Deserialize<'a>>(
    text: &'a str,
    budget: &Budget,
) -> Result<T, JsonError> {
    decode_seed_within(text, std::marker::PhantomData::<T>, budget)
}

/// [`decode_within`] through a seed.
fn decode_seed_within<'a, S: DeserializeSeed<'a>>(
    text: &'a str,
    seed: S,
    budget: &Budget,
) -> Result<S::Value, JsonError> {
    let mut de = sonic_rs::Deserializer::from_str(text);
    let value = match seed.deserialize(Guarded::new(&mut de, budget)) {
        Ok(value) => value,
        Err(error) => {
            let error = JsonError::from_fault(error, JsonError::from_sonic);
            if let Some(refusal) = budget.refusal(error.line(), error.column(), error.offset()) {
                return Err(refusal);
            }
            return Err(classified(text, error));
        }
    };
    de.end().map_err(JsonError::from_sonic)?;
    Ok(value)
}

/// A failed decode's error as [`JsonErrorKind::Data`] when `text` is
/// well-formed JSON, else the first fault in `text`. The rescan runs on the
/// failure path only and is bounded by the body size.
pub(crate) fn classified(text: &str, error: JsonError) -> JsonError {
    match sonic_rs::from_str::<IgnoredAny>(text) {
        Ok(IgnoredAny) => error.reclassified(JsonErrorKind::Data),
        Err(broken) => JsonError::from_sonic(broken),
    }
}
