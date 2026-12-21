//! One `graphql-transport-ws` frame from Weaver, decoded typed in one pass.
//!
//! A `next` frame's `payload.data` is keyed by the subscription's root field
//! (`queueSnapshots`, `queueEvents`, `torrentRowUpdates`), so the data decodes
//! into its typed payload without first knowing the frame's `id` and without
//! depending on the order of the frame's keys. Any other payload (an `error`
//! frame's list of GraphQL errors) is kept as JSON for the log line only.

use std::fmt;

use serde::Deserialize;
use serde::de::{
    Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor, value::SeqAccessDeserializer,
};
use serde_json::{Map, Value};

use super::super::json_scalar::{RawKey, Scalar};
use super::{QueueEventPayload, QueueSnapshotPayload, TORRENT_ROWS_SUBSCRIPTION_ID, TorrentRowUpdatePayload};

/// The frame's `type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WsFrameType {
    ConnectionAck,
    Next,
    Ping,
    Error,
    Complete,
    /// Missing, not a string, or a type this client does not act on.
    Other,
}

impl WsFrameType {
    fn from_wire(raw: Option<&str>) -> Self {
        match raw {
            Some("connection_ack") => Self::ConnectionAck,
            Some("next") => Self::Next,
            Some("ping") => Self::Ping,
            Some("error") => Self::Error,
            Some("complete") => Self::Complete,
            Some(_) | None => Self::Other,
        }
    }
}

/// The subscriptions this client opens, by the `id` it gives each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SubscriptionId {
    Snapshot,
    Events,
    TorrentRows,
    /// Missing, not a string, or an id this client never opened.
    Other,
}

impl SubscriptionId {
    pub(super) const SNAPSHOT: &'static str = "snapshot";
    pub(super) const EVENTS: &'static str = "events";

    fn from_wire(raw: Option<&str>) -> Self {
        match raw {
            Some(Self::SNAPSHOT) => Self::Snapshot,
            Some(Self::EVENTS) => Self::Events,
            Some(TORRENT_ROWS_SUBSCRIPTION_ID) => Self::TorrentRows,
            Some(_) | None => Self::Other,
        }
    }
}

/// `payload.data` of a `next` frame. Each field is present when the data
/// carried that root field.
#[derive(Debug, Default)]
pub(super) struct FrameData {
    pub(super) queue_snapshots: Option<QueueSnapshotPayload>,
    pub(super) queue_events: Option<QueueEventPayload>,
    pub(super) torrent_row_updates: Option<TorrentRowUpdatePayload>,
}

impl<'de> Deserialize<'de> for FrameData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct DataVisitor;

        impl<'de> Visitor<'de> for DataVisitor {
            type Value = FrameData;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("subscription data")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut data = FrameData::default();
                while let Some(key) = map.next_key::<RawKey<'de>>()? {
                    match key.0.as_ref() {
                        "queueSnapshots" => data.queue_snapshots = Some(map.next_value()?),
                        "queueEvents" => data.queue_events = Some(map.next_value()?),
                        "torrentRowUpdates" => data.torrent_row_updates = Some(map.next_value()?),
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(data)
            }
        }

        deserializer.deserialize_map(DataVisitor)
    }
}

/// A frame's `payload`.
#[derive(Debug, Default)]
#[expect(
    dead_code,
    reason = "`rest` and the list are read only through Debug, when an error frame is logged"
)]
pub(super) enum FramePayload {
    /// No payload, or one this client never reads.
    #[default]
    Absent,
    /// An object: its `data` when that is not null, and its other members
    /// as JSON for logging.
    Object {
        data: Option<FrameData>,
        rest: Map<String, Value>,
    },
    /// An array, such as an `error` frame's GraphQL errors.
    List(Value),
}

impl FramePayload {
    pub(super) fn into_data(self) -> Option<FrameData> {
        match self {
            Self::Object { data, .. } => data,
            Self::Absent | Self::List(_) => None,
        }
    }
}

impl<'de> Deserialize<'de> for FramePayload {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PayloadVisitor;

        impl<'de> Visitor<'de> for PayloadVisitor {
            type Value = FramePayload;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a frame payload")
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(FramePayload::Absent)
            }
            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(FramePayload::Absent)
            }
            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(FramePayload::Absent)
            }
            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(FramePayload::Absent)
            }
            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(FramePayload::Absent)
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(FramePayload::Absent)
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(FramePayload::Absent)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                Value::deserialize(SeqAccessDeserializer::new(seq)).map(FramePayload::List)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut data = None;
                let mut rest = Map::new();
                while let Some(key) = map.next_key::<RawKey<'de>>()? {
                    if key.0 == "data" {
                        data = map.next_value::<Option<FrameData>>()?;
                    } else {
                        rest.insert(key.0.into_owned(), map.next_value::<Value>()?);
                    }
                }
                Ok(FramePayload::Object { data, rest })
            }
        }

        deserializer.deserialize_any(PayloadVisitor)
    }
}

/// One frame: its type, its subscription id and its payload.
#[derive(Debug)]
pub(super) struct WsFrame {
    pub(super) kind: WsFrameType,
    pub(super) id: SubscriptionId,
    pub(super) payload: FramePayload,
}

impl<'de> Deserialize<'de> for WsFrame {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FrameVisitor;

        impl<'de> Visitor<'de> for FrameVisitor {
            type Value = WsFrame;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a graphql-transport-ws frame")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut kind = None;
                let mut id = None;
                let mut payload = FramePayload::Absent;
                while let Some(key) = map.next_key::<RawKey<'de>>()? {
                    match key.0.as_ref() {
                        "type" => kind = Some(map.next_value::<Scalar<'de>>()?),
                        "id" => id = Some(map.next_value::<Scalar<'de>>()?),
                        "payload" => payload = map.next_value()?,
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(WsFrame {
                    kind: WsFrameType::from_wire(kind.as_ref().and_then(Scalar::as_str)),
                    id: SubscriptionId::from_wire(id.as_ref().and_then(Scalar::as_str)),
                    payload,
                })
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(WsFrame::not_a_frame())
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(WsFrame::not_a_frame())
            }
            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(WsFrame::not_a_frame())
            }
            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(WsFrame::not_a_frame())
            }
            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(WsFrame::not_a_frame())
            }
            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(WsFrame::not_a_frame())
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(WsFrame::not_a_frame())
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(WsFrame::not_a_frame())
            }
        }

        deserializer.deserialize_any(FrameVisitor)
    }
}

impl WsFrame {
    /// Valid JSON that is not an object: every field reads as absent.
    fn not_a_frame() -> Self {
        Self {
            kind: WsFrameType::Other,
            id: SubscriptionId::Other,
            payload: FramePayload::Absent,
        }
    }
}

/// Decodes a frame; the error text names what was wrong.
pub(super) fn decode_frame(text: &str) -> Result<WsFrame, String> {
    scryer_codec::json::from_str(text).map_err(|error| error.to_string())
}

/// The error a subscription's payload gives when its data lacks the root
/// field the subscription answers with, in serde's wording.
pub(super) fn missing_root(field: &'static str) -> String {
    format!("missing field `{field}`")
}

#[cfg(test)]
mod tests {
    use super::{FramePayload, SubscriptionId, WsFrameType, decode_frame};

    #[test]
    fn a_next_frame_decodes_its_data_whatever_the_key_order() {
        let frame = decode_frame(
            r#"{"payload":{"data":{"queueEvents":{"cursor":"9","kind":"REMOVED","itemId":4,"item":null}}},
                "id":"events","type":"next"}"#,
        )
        .expect("frame");
        assert_eq!(frame.kind, WsFrameType::Next);
        assert_eq!(frame.id, SubscriptionId::Events);
        let event = frame
            .payload
            .into_data()
            .and_then(|data| data.queue_events)
            .expect("queueEvents");
        assert_eq!(event.cursor, "9");
        assert_eq!(event.kind, "REMOVED");
        assert_eq!(event.item_id, Some(4));
        assert!(event.item.is_none());
    }

    #[test]
    fn data_that_is_null_or_absent_carries_nothing() {
        for text in [
            r#"{"type":"next","id":"snapshot","payload":{"data":null}}"#,
            r#"{"type":"next","id":"snapshot","payload":{}}"#,
            r#"{"type":"next","id":"snapshot","payload":7}"#,
            r#"{"type":"next","id":"snapshot"}"#,
        ] {
            let frame = decode_frame(text).expect("frame");
            assert!(frame.payload.into_data().is_none(), "{text}");
        }

        let frame = decode_frame(r#"{"type":"next","id":"snapshot","payload":{"data":{}}}"#)
            .expect("frame");
        let data = frame.payload.into_data().expect("data");
        assert!(data.queue_snapshots.is_none());
        assert!(data.queue_events.is_none());
        assert!(data.torrent_row_updates.is_none());
    }

    #[test]
    fn types_and_ids_that_are_not_known_strings_read_as_other() {
        let frame = decode_frame(r#"{"type":7,"id":["snapshot"]}"#).expect("frame");
        assert_eq!(frame.kind, WsFrameType::Other);
        assert_eq!(frame.id, SubscriptionId::Other);

        let frame = decode_frame(r#"{"type":"NEXT","id":"Snapshot"}"#).expect("frame");
        assert_eq!(frame.kind, WsFrameType::Other, "types are matched exactly");
        assert_eq!(frame.id, SubscriptionId::Other);

        let frame = decode_frame("[1]").expect("not an object");
        assert_eq!(frame.kind, WsFrameType::Other);

        assert_eq!(
            decode_frame(r#"{"type":"connection_ack","payload":{"x":1}}"#)
                .expect("ack")
                .kind,
            WsFrameType::ConnectionAck
        );
        assert_eq!(
            decode_frame(r#"{"type":"complete","id":"torrents"}"#)
                .expect("complete")
                .id,
            SubscriptionId::TorrentRows
        );
    }

    #[test]
    fn an_error_frame_keeps_its_payload_for_the_log() {
        let frame = decode_frame(
            r#"{"type":"error","id":"torrents","payload":[{"message":"refused"}]}"#,
        )
        .expect("frame");
        assert_eq!(frame.kind, WsFrameType::Error);
        match frame.payload {
            FramePayload::List(errors) => {
                assert_eq!(errors, serde_json::json!([{ "message": "refused" }]));
            }
            other => panic!("expected a list payload, got {other:?}"),
        }
    }

    #[test]
    fn malformed_data_fails_the_frame() {
        assert!(decode_frame(r#"{"type":"next","id":"snapshot","payload":{"data":5}}"#).is_err());
        assert!(
            decode_frame(
                r#"{"type":"next","id":"events","payload":{"data":{"queueEvents":{"kind":"X"}}}}"#
            )
            .is_err(),
            "an event without its cursor is refused"
        );
        assert!(decode_frame("{").is_err());
    }
}
