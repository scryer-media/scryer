//! The engine's only JSON decoder and quick-xml reader constructors.
//!
//! Every response body, capability document and stored state value is
//! decoded through these functions, so the decoder and reader configuration
//! are chosen in one place.

use serde::Deserialize;

/// Decode one JSON document held as text, borrowing from it where `T` does.
pub(crate) fn decode_json_str<'a, T: Deserialize<'a>>(body: &'a str) -> sonic_rs::Result<T> {
    sonic_rs::from_str(body)
}

/// Decode one JSON document held as bytes, borrowing from it where `T` does.
pub(crate) fn decode_json_slice<'a, T: Deserialize<'a>>(body: &'a [u8]) -> sonic_rs::Result<T> {
    sonic_rs::from_slice(body)
}

/// A namespace-aware reader over a feed body. Text is not trimmed per event:
/// an element's content arrives in several events split at every entity.
pub(crate) fn feed_reader(body: &str) -> quick_xml::NsReader<&[u8]> {
    quick_xml::NsReader::from_str(body)
}

/// A reader over a capabilities document, with text trimmed per event.
pub(crate) fn caps_reader(body: &[u8]) -> quick_xml::Reader<&[u8]> {
    let mut reader = quick_xml::Reader::from_reader(body);
    reader.config_mut().trim_text(true);
    reader
}
