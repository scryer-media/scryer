//! One `graphql-transport-ws` frame from Weaver, decoded typed.
//!
//! Only a `next` frame for a subscription this client opened has its
//! `payload.data` decoded, into the typed payload its root field names
//! (`queueSnapshots`, `queueEvents`, `torrentRowUpdates`), and the codes of
//! its `payload.errors` read beside it. An `error` frame's payload gives its
//! codes the same way and is otherwise kept as JSON for the log line only.
//! Every other frame skips its payload unread, so a payload this client never
//! acts on cannot fail the frame. The order of the frame's keys does not
//! change the result.

use std::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use super::{
    QueueEventPayload, QueueSnapshotPayload, TORRENT_ROWS_SUBSCRIPTION_ID, TorrentRowUpdatePayload,
    WeaverErrorCode,
};
use scryer_codec::json::lenient::{List, Object, Scalar, Str, Text};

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

scryer_codec::lenient_object! {
    /// One GraphQL error in a frame, as far as this client reads it.
    #[derive(Debug)]
    struct FrameError (exact) {
        extensions: Object<FrameErrorExtensions> = "extensions",
    }
}

scryer_codec::lenient_object! {
    #[derive(Debug)]
    struct FrameErrorExtensions (exact) {
        code: Text = "code",
    }
}

/// The codes of a list of GraphQL errors, in order. An error without a code,
/// or of another shape, is read the way [`WeaverErrorCode::from_extension`]
/// reads a missing code; a value that is not a list has none.
#[derive(Debug, Default)]
pub(super) struct ErrorCodes(Vec<WeaverErrorCode>);

impl<'de> Deserialize<'de> for ErrorCodes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let errors = List::<Object<FrameError>>::deserialize(deserializer)?.into_inner();
        Ok(Self(
            errors
                .into_iter()
                .map(|Object(error)| {
                    WeaverErrorCode::from_extension(error.extensions.0.code.as_deref())
                })
                .collect(),
        ))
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
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    match key.0.as_ref() {
                        "queueSnapshots" => data.queue_snapshots = Some(map.next_value()?),
                        // Null beside `errors`; the errors say why.
                        "queueEvents" => data.queue_events = map.next_value()?,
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

/// How a frame's `payload` is read, from the frame's type and id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PayloadRole {
    /// A `next` frame for a subscription this client opened: its `data` and
    /// the codes of its `errors`.
    Data,
    /// An `error` frame: its codes, and the whole of it for the log line.
    Logged,
    /// Any other frame: skipped unread.
    Ignored,
}

impl PayloadRole {
    /// The role once the frame's type and id are known; `None` while the
    /// type, or a `next` frame's id, is still to come.
    fn of(kind: Option<WsFrameType>, id: Option<SubscriptionId>) -> Option<Self> {
        match kind? {
            WsFrameType::Next => match id? {
                SubscriptionId::Snapshot | SubscriptionId::Events | SubscriptionId::TorrentRows => {
                    Some(Self::Data)
                }
                SubscriptionId::Other => Some(Self::Ignored),
            },
            WsFrameType::Error => Some(Self::Logged),
            WsFrameType::ConnectionAck
            | WsFrameType::Ping
            | WsFrameType::Complete
            | WsFrameType::Other => Some(Self::Ignored),
        }
    }

    /// Reads the payload value `map` is positioned at.
    fn read<'de, A: MapAccess<'de>>(self, map: &mut A) -> Result<FramePayload, A::Error> {
        match self {
            Self::Data => {
                let DataPayload { data, codes } = map.next_value()?;
                Ok(FramePayload::Data {
                    data: data.map(Box::new),
                    codes,
                })
            }
            Self::Logged => {
                let payload = map.next_value::<Value>()?;
                let codes = ErrorCodes::deserialize(&payload).map_err(A::Error::custom)?;
                Ok(FramePayload::Logged { payload, codes })
            }
            Self::Ignored => {
                map.next_value::<IgnoredAny>()?;
                Ok(FramePayload::Absent)
            }
        }
    }
}

/// A frame's `payload`, as far as this client reads it.
#[derive(Debug, Default)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "a logged payload is read only through Debug, when an error frame is logged"
    )
)]
pub(super) enum FramePayload {
    /// No payload, or a payload this client does not read.
    #[default]
    Absent,
    /// A `next` frame for a subscription this client opened: its data, absent
    /// when `null`, and the codes of its errors.
    Data {
        data: Option<Box<FrameData>>,
        codes: ErrorCodes,
    },
    /// An `error` frame's payload, such as its list of GraphQL errors.
    Logged { payload: Value, codes: ErrorCodes },
}

impl FramePayload {
    pub(super) fn into_data(self) -> Option<FrameData> {
        match self {
            Self::Data { data, .. } => data.map(|data| *data),
            Self::Absent | Self::Logged { .. } => None,
        }
    }

    /// Whether the server's errors, in a `next` or an `error` frame, name `code`.
    pub(super) fn has_error(&self, code: WeaverErrorCode) -> bool {
        match self {
            Self::Data { codes, .. } | Self::Logged { codes, .. } => codes.0.contains(&code),
            Self::Absent => false,
        }
    }
}

/// The `data` of a `next` frame's payload and the codes of its `errors`. A
/// payload that is not an object carries neither; its other members are
/// skipped.
#[derive(Default)]
struct DataPayload {
    data: Option<FrameData>,
    codes: ErrorCodes,
}

impl<'de> Deserialize<'de> for DataPayload {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PayloadVisitor;

        impl<'de> Visitor<'de> for PayloadVisitor {
            type Value = DataPayload;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a frame payload")
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(DataPayload::default())
            }
            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(DataPayload::default())
            }
            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(DataPayload::default())
            }
            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(DataPayload::default())
            }
            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(DataPayload::default())
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(DataPayload::default())
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(DataPayload::default())
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(DataPayload::default())
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut payload = DataPayload::default();
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    match key.0.as_ref() {
                        "data" => payload.data = map.next_value()?,
                        "errors" => payload.codes = map.next_value()?,
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(payload)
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

/// The first read of a frame. A payload met before the type and id that say
/// how to read it is skipped, and `deferred` says it still needs reading.
struct FirstRead {
    frame: WsFrame,
    deferred: bool,
}

impl<'de> Deserialize<'de> for FirstRead {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FrameVisitor;

        impl<'de> Visitor<'de> for FrameVisitor {
            type Value = FirstRead;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a graphql-transport-ws frame")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut kind = None;
                let mut id = None;
                let mut payload = FramePayload::Absent;
                let mut read_as = None;
                let mut deferred = false;
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    match key.0.as_ref() {
                        "type" => {
                            let raw = map.next_value::<Scalar<'de>>()?;
                            kind = Some(WsFrameType::from_wire(raw.as_str()));
                        }
                        "id" => {
                            let raw = map.next_value::<Scalar<'de>>()?;
                            id = Some(SubscriptionId::from_wire(raw.as_str()));
                        }
                        "payload" => match PayloadRole::of(kind, id) {
                            Some(role) => {
                                payload = role.read(&mut map)?;
                                read_as = Some(role);
                                deferred = false;
                            }
                            None => {
                                map.next_value::<IgnoredAny>()?;
                                payload = FramePayload::Absent;
                                read_as = None;
                                deferred = true;
                            }
                        },
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                // A type or id repeated after the payload can change how it
                // is read; the payload is then read again in its final role.
                let kind = kind.unwrap_or(WsFrameType::Other);
                let id = id.unwrap_or(SubscriptionId::Other);
                if read_as.is_some() && read_as != PayloadRole::of(Some(kind), Some(id)) {
                    payload = FramePayload::Absent;
                    deferred = true;
                }
                Ok(FirstRead {
                    frame: WsFrame { kind, id, payload },
                    deferred,
                })
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(FirstRead::not_a_frame())
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(FirstRead::not_a_frame())
            }
            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(FirstRead::not_a_frame())
            }
            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(FirstRead::not_a_frame())
            }
            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(FirstRead::not_a_frame())
            }
            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(FirstRead::not_a_frame())
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(FirstRead::not_a_frame())
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(FirstRead::not_a_frame())
            }
        }

        deserializer.deserialize_any(FrameVisitor)
    }
}

impl FirstRead {
    /// Valid JSON that is not an object: every field reads as absent.
    fn not_a_frame() -> Self {
        Self {
            frame: WsFrame {
                kind: WsFrameType::Other,
                id: SubscriptionId::Other,
                payload: FramePayload::Absent,
            },
            deferred: false,
        }
    }
}

/// The payload of a frame whose type and id came after it, read in the role
/// they give. Every other member is skipped; the last payload wins, as it
/// does in the first read.
struct LateDataPayload(FramePayload);
struct LateLoggedPayload(FramePayload);

fn read_late_payload<'de, D: Deserializer<'de>>(
    deserializer: D,
    role: PayloadRole,
) -> Result<FramePayload, D::Error> {
    struct LateVisitor(PayloadRole);

    impl<'de> Visitor<'de> for LateVisitor {
        type Value = FramePayload;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a graphql-transport-ws frame")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut payload = FramePayload::Absent;
            while let Some(key) = map.next_key::<Str<'de>>()? {
                if key.0 == "payload" {
                    payload = self.0.read(&mut map)?;
                } else {
                    map.next_value::<IgnoredAny>()?;
                }
            }
            Ok(payload)
        }
    }

    deserializer.deserialize_map(LateVisitor(role))
}

impl<'de> Deserialize<'de> for LateDataPayload {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_late_payload(deserializer, PayloadRole::Data).map(Self)
    }
}

impl<'de> Deserialize<'de> for LateLoggedPayload {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_late_payload(deserializer, PayloadRole::Logged).map(Self)
    }
}

/// Decodes a frame; the error text names what was wrong.
///
/// One pass when the type and id precede the payload, as Weaver writes
/// them. A payload that comes first is skipped, then read in a second pass
/// only when the frame turns out to be a `next` frame for an opened
/// subscription or an `error` frame; every other frame ignores it.
pub(super) fn decode_frame(text: &str) -> Result<WsFrame, String> {
    let first: FirstRead = scryer_codec::json::from_str(text).map_err(|error| error.to_string())?;
    let mut frame = first.frame;
    if first.deferred {
        frame.payload = match PayloadRole::of(Some(frame.kind), Some(frame.id)) {
            Some(PayloadRole::Data) => {
                scryer_codec::json::from_str::<LateDataPayload>(text)
                    .map_err(|error| error.to_string())?
                    .0
            }
            Some(PayloadRole::Logged) => {
                scryer_codec::json::from_str::<LateLoggedPayload>(text)
                    .map_err(|error| error.to_string())?
                    .0
            }
            Some(PayloadRole::Ignored) | None => FramePayload::Absent,
        };
    }
    Ok(frame)
}

/// The error a subscription's payload gives when its data lacks the root
/// field the subscription answers with, in serde's wording.
pub(super) fn missing_root(field: &'static str) -> String {
    format!("missing field `{field}`")
}

#[cfg(test)]
mod tests {
    use super::super::WeaverQueueEventKind;
    use super::{FramePayload, SubscriptionId, WsFrameType, decode_frame};

    /// Each kind Weaver sends reads as its variant; any other reads as
    /// `Unknown`.
    #[test]
    fn queue_event_kinds_read_from_their_wire_names() {
        for (wire, kind) in [
            ("ITEM_CREATED", WeaverQueueEventKind::ItemCreated),
            ("ITEM_STATE_CHANGED", WeaverQueueEventKind::ItemStateChanged),
            ("ITEM_PROGRESS", WeaverQueueEventKind::ItemProgress),
            ("ITEM_ATTENTION", WeaverQueueEventKind::ItemAttention),
            ("ITEM_COMPLETED", WeaverQueueEventKind::ItemCompleted),
            ("ITEM_REMOVED", WeaverQueueEventKind::ItemRemoved),
            (
                "GLOBAL_STATE_CHANGED",
                WeaverQueueEventKind::GlobalStateChanged,
            ),
            ("ITEM_TELEPORTED", WeaverQueueEventKind::Unknown),
            ("item_removed", WeaverQueueEventKind::Unknown),
        ] {
            let text = format!(
                r#"{{"type":"next","id":"events","payload":{{"data":{{"queueEvents":{{"cursor":"1","kind":"{wire}","itemId":4,"item":null}}}}}}}}"#
            );
            let event = decode_frame(&text)
                .expect("frame")
                .payload
                .into_data()
                .and_then(|data| data.queue_events)
                .expect("queueEvents");
            assert_eq!(event.kind, kind, "{wire}");
        }
    }

    #[test]
    fn a_next_frame_decodes_its_data_whatever_the_key_order() {
        let frame = decode_frame(
            r#"{"payload":{"data":{"queueEvents":{"cursor":"9","kind":"ITEM_REMOVED","itemId":4,"item":null}}},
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
        assert_eq!(event.kind, WeaverQueueEventKind::ItemRemoved);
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
    fn an_error_frame_keeps_its_payload_for_the_log_whatever_the_key_order() {
        for text in [
            r#"{"type":"error","id":"torrents","payload":[{"message":"refused"}]}"#,
            r#"{"payload":[{"message":"refused"}],"id":"torrents","type":"error"}"#,
        ] {
            let frame = decode_frame(text).expect("frame");
            assert_eq!(frame.kind, WsFrameType::Error);
            match frame.payload {
                FramePayload::Logged { payload, .. } => {
                    assert_eq!(
                        payload,
                        serde_json::json!([{ "message": "refused" }]),
                        "{text}"
                    );
                }
                other => panic!("expected a logged payload, got {other:?}"),
            }
        }
    }

    #[test]
    fn frames_that_carry_no_subscription_data_ignore_their_payload() {
        for (text, kind) in [
            (r#"{"type":"ping","payload":{"data":5}}"#, WsFrameType::Ping),
            (r#"{"payload":{"data":5},"type":"ping"}"#, WsFrameType::Ping),
            (
                r#"{"type":"connection_ack","payload":{"data":[1]}}"#,
                WsFrameType::ConnectionAck,
            ),
            (
                r#"{"type":"complete","id":"events","payload":{"data":"x"}}"#,
                WsFrameType::Complete,
            ),
            (
                r#"{"type":"next","id":"unknown","payload":{"data":5}}"#,
                WsFrameType::Next,
            ),
            (
                r#"{"payload":{"data":5},"id":"unknown","type":"next"}"#,
                WsFrameType::Next,
            ),
            (r#"{"type":"next","payload":{"data":5}}"#, WsFrameType::Next),
            (
                r#"{"type":"pong","payload":{"data":{"queueEvents":{}}}}"#,
                WsFrameType::Other,
            ),
        ] {
            let frame = decode_frame(text).expect(text);
            assert_eq!(frame.kind, kind, "{text}");
            assert!(frame.payload.into_data().is_none(), "{text}");
        }
    }

    #[test]
    fn a_type_or_id_repeated_after_the_payload_decides_how_it_is_read() {
        // Read as ignored under "ping", then the frame turns out to be `next`.
        let frame = decode_frame(
            r#"{"type":"ping","id":"events","payload":{"data":{"queueEvents":{"cursor":"3","kind":"REMOVED","itemId":1,"item":null}}},"type":"next"}"#,
        )
        .expect("frame");
        assert_eq!(frame.kind, WsFrameType::Next);
        let event = frame
            .payload
            .into_data()
            .and_then(|data| data.queue_events)
            .expect("queueEvents");
        assert_eq!(event.cursor, "3");

        // Read as data under a known id, then the id names no subscription.
        let frame =
            decode_frame(r#"{"type":"next","id":"events","payload":{"data":{}},"id":"unknown"}"#)
                .expect("frame");
        assert!(frame.payload.into_data().is_none());
    }

    #[test]
    fn malformed_data_fails_the_frame() {
        assert!(decode_frame(r#"{"type":"next","id":"snapshot","payload":{"data":5}}"#).is_err());
        assert!(
            decode_frame(r#"{"payload":{"data":5},"id":"snapshot","type":"next"}"#).is_err(),
            "a payload ahead of its type and id is still read for an opened subscription"
        );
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
