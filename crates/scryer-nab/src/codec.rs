//! The engine's JSON decoders and XML reader constructors, all through the
//! workspace codec.
//!
//! Every response body, capability document and stored state value is
//! decoded through these functions, so the decoder and reader configuration
//! are chosen in one place.

use scryer_codec::json::{JsonError, Limits};
use serde::Deserialize;
use serde::de::DeserializeSeed;

/// Largest feed body the engine reads, in either format: the figure the
/// host caps one indexer response at, so a caller that did not cap the
/// transfer is bounded the same.
pub(crate) const FEED_MAX_BYTES: usize = 50 * 1024 * 1024;

/// The JSON bounds of one feed body.
pub(crate) const FEED_JSON_LIMITS: Limits = Limits::DEFAULT.with_max_bytes(FEED_MAX_BYTES);

/// The XML bounds of one feed body.
pub(crate) const FEED_XML_LIMITS: scryer_codec::xml::Limits = scryer_codec::xml::Limits {
    max_bytes: FEED_MAX_BYTES,
    ..scryer_codec::xml::Limits::DEFAULT
};

/// Decode one JSON feed held as text through `seed`, which may borrow from
/// it and may consume parts of it (a feed's items) as they are read.
pub(crate) fn decode_json_str_seed<'a, S: DeserializeSeed<'a>>(
    body: &'a str,
    seed: S,
) -> Result<S::Value, JsonError> {
    scryer_codec::json::from_str_seed_bounded(body, seed, FEED_JSON_LIMITS)
}

/// Decode one JSON document held as bytes, borrowing from it where `T` does.
pub(crate) fn decode_json_slice<'a, T: Deserialize<'a>>(body: &'a [u8]) -> Result<T, JsonError> {
    scryer_codec::json::from_slice(body)
}

/// Encode one stored state value.
pub(crate) fn encode_json<T: serde::Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, JsonError> {
    scryer_codec::json::to_vec(value)
}

/// A namespace-aware reader over a feed body. Text is not trimmed per event:
/// an element's content arrives in several events split at every entity.
/// The caller checks the body against [`FEED_XML_LIMITS`] first.
pub(crate) fn feed_reader(body: &str) -> quick_xml::NsReader<&[u8]> {
    scryer_codec::xml::ns_reader(body.as_bytes())
}

/// A reader over a capabilities document, with text trimmed per event.
pub(crate) fn caps_reader(body: &[u8]) -> quick_xml::Reader<&[u8]> {
    let mut reader = scryer_codec::xml::reader(body);
    reader.config_mut().trim_text(true);
    reader
}
