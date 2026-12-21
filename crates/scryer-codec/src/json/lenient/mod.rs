//! Readers for JSON from other programs that is looser than its
//! documentation: numbers sent as strings, flags as `0`/`1` or `"yes"`,
//! fields that change type between versions, repeated keys.
//!
//! Use these field types inside a record decoded with the parent module's
//! functions, so the record is still read in one pass with the codec's
//! limits. Use them only for third-party or hand-written input. Scryer's own
//! stored and wire JSON decodes into strict types.
//!
//! Which reader:
//! - A field read by rules the caller picks: [`Scalar`] (borrowed; strings
//!   borrow from the input), then [`Scalar::integer`], [`Scalar::unsigned`],
//!   [`Scalar::float`], [`Scalar::flag`] or [`Scalar::text`] with an
//!   [`IntegerRule`], [`FloatRule`], [`FlagRule`] or [`TextRule`].
//!   [`OwnedScalar`] and [`owned_scalar`] for owned records.
//! - A field read by one fixed rule, owned, absent on any other shape:
//!   [`Text`], [`Id`], [`Signed`], [`Unsigned`], [`Float`], [`Flag`],
//!   [`IntegerOrString`], [`UnsignedOrString`], [`StringOrNumber`].
//! - A nested object or array that may arrive in another shape:
//!   [`Object`] (default on another shape), [`OptionalObject`] (absent),
//!   [`Shaped`] (kept as sent), [`Array`] (absent, items, or another shape),
//!   [`List`] (empty), [`Entries`] (an object's entries in order).
//! - A small settings document read member by member: [`Fields`].
//! - A value kept exactly as sent: [`Sent`], [`SentField`], and
//!   [`Leftovers`] for the keys a record does not read.
//! - A record whose keys may repeat or vary in case:
//!   [`lenient_object!`](crate::lenient_object) (owned fields, optional
//!   ASCII case folding) or [`lenient_record!`](crate::lenient_record)
//!   (borrowed fields, kept leftovers); [`only_key`] for a one-key wrapper.
//!
//! Rules shared by every reader here:
//! - A repeated key keeps its last value, as a JSON tree did.
//! - Arrays and objects a reader does not take are skipped, never built.
//! - A value of a shape the reader does not take reads as absent (or as the
//!   reader's "other" variant); it never fails the record. Broken JSON and
//!   the codec's limits still fail the decode.
//! - An integer that fits `i64` reads the same however the parser handed it
//!   over.

mod fields;
mod record;
mod scalar;
mod shape;

pub use fields::{
    Flag, Float, Id, IntegerOrString, Signed, StringOrNumber, Text, Unsigned, UnsignedOrString,
};
pub use record::{KeyMatch, KeySeed, Keyed, only_key, present, present_entry};
pub use scalar::{
    FlagRule, FloatRule, Fraction, IntegerRule, NonFinite, NumberText, NumericText, OwnedScalar,
    Scalar, Str, TextRule, drain_map, drain_seq, owned_scalar,
};
pub use shape::{
    Array, Entries, Fields, Leftovers, List, Object, OptionalObject, Sent, SentField, Shaped,
    sent_owned, sent_scalar,
};

#[doc(hidden)]
pub use serde as __serde;
