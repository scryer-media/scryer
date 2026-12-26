//! The JSON of one indexer action: the request with its typed payload, and
//! the reply decoded straight into the payload's type.
//!
//! The SDK types the payload as open JSON because every action has its own
//! shape. The host always knows which shape it asked for, so it writes and
//! reads that shape directly: a `grab` reply carries the whole NZB or torrent
//! as a list of numbers, and as open JSON each byte would become a node.

use std::fmt;
use std::marker::PhantomData;

use scryer_codec::json::{self, JsonError, JsonErrorKind};
use scryer_plugin_sdk::PluginResult;
use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeSeed, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

/// The bytes of `PluginActionRequest`, with the payload still typed.
#[derive(Serialize)]
struct ActionRequest<'a, P> {
    action: &'a str,
    payload: &'a P,
}

/// `PluginActionResponse`, with the payload typed.
#[derive(Deserialize)]
struct ActionResponse<T> {
    payload: T,
}

/// Why an action reply could not be read.
#[derive(Debug)]
pub(crate) enum ActionReplyFault {
    /// The reply is not JSON, or is past a codec bound.
    Unreadable(JsonError),
    /// The reply is well-formed JSON of another shape.
    WrongShape(JsonError),
}

/// Encode one action request.
pub(crate) fn encode_action<P: Serialize>(action: &str, payload: &P) -> Result<Vec<u8>, JsonError> {
    json::to_vec(&ActionRequest { action, payload })
}

/// Decode one action reply in a single pass. Plugin-produced JSON: decoded
/// with the tolerance plugins were built against.
pub(crate) fn decode_action_reply<'a, T: Deserialize<'a>>(
    bytes: &'a [u8],
) -> Result<PluginResult<T>, ActionReplyFault> {
    match json::legacy::from_slice::<PluginResult<ActionResponse<T>>>(bytes) {
        Ok(PluginResult::Ok(response)) => Ok(PluginResult::Ok(response.payload)),
        Ok(PluginResult::Err(error)) => Ok(PluginResult::Err(error)),
        Err(error) if error.kind() == JsonErrorKind::Data => {
            Err(ActionReplyFault::WrongShape(error))
        }
        Err(error) => Err(ActionReplyFault::Unreadable(error)),
    }
}

/// A payload that may be `{}`: how shipped Newznab-family plugins answer an
/// action they do not know.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum MaybeEmpty<T> {
    Empty,
    Filled(T),
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for MaybeEmpty<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = MaybeEmpty<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let Some(first_key) = map.next_key::<String>()? else {
                    return Ok(MaybeEmpty::Empty);
                };
                T::deserialize(MapAccessDeserializer::new(WithFirstKey {
                    first_key: Some(first_key),
                    map,
                }))
                .map(MaybeEmpty::Filled)
            }
        }

        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

/// An object whose first key was already read.
struct WithFirstKey<A> {
    first_key: Option<String>,
    map: A,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for WithFirstKey<A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        match self.first_key.take() {
            Some(key) => seed.deserialize(key.into_deserializer()).map(Some),
            None => self.map.next_key_seed(seed),
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        self.map.next_value_seed(seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_plugin_sdk::PluginErrorCode;

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Fixture {
        url: String,
        #[serde(default)]
        body: Vec<u8>,
    }

    fn reply(text: &str) -> Result<PluginResult<MaybeEmpty<Fixture>>, ActionReplyFault> {
        decode_action_reply(text.as_bytes())
    }

    fn payload(text: &str) -> MaybeEmpty<Fixture> {
        match reply(text) {
            Ok(PluginResult::Ok(payload)) => payload,
            other => panic!("an ok reply, not {other:?}"),
        }
    }

    #[test]
    fn an_action_request_keeps_its_bytes() {
        let encoded =
            |bytes: Result<Vec<u8>, JsonError>| String::from_utf8(bytes.unwrap()).unwrap();
        assert_eq!(
            encoded(encode_action("resolve_network_endpoints", &())),
            r#"{"action":"resolve_network_endpoints","payload":null}"#
        );
        #[derive(Serialize)]
        struct Grab {
            url: &'static str,
        }
        assert_eq!(
            encoded(encode_action(
                "grab",
                &Grab {
                    url: "https://indexer.invalid/1"
                }
            )),
            r#"{"action":"grab","payload":{"url":"https://indexer.invalid/1"}}"#
        );
    }

    #[test]
    fn a_reply_payload_is_read_as_its_own_type() {
        assert_eq!(
            payload(
                r#"{"ok":{"future":1,"payload":{"body":[0,255],"other":{"a":[1]},"url":"u"}}}"#
            ),
            MaybeEmpty::Filled(Fixture {
                url: "u".to_string(),
                body: vec![0, 255],
            })
        );
        assert_eq!(
            payload(r#"{"ok":{"payload":{}}}"#),
            MaybeEmpty::Empty,
            "an empty object is a plugin that does not know the action"
        );
    }

    #[test]
    fn a_plugin_error_is_passed_on() {
        let reply = reply(r#"{"err":{"code":"unsupported","public_message":"no"}}"#);
        assert!(
            matches!(reply, Ok(PluginResult::Err(error)) if error.code == PluginErrorCode::Unsupported)
        );
    }

    #[test]
    fn another_shape_is_told_from_broken_json() {
        for text in [
            r#"{"ok":{}}"#,
            r#"{"ok":{"payload":null}}"#,
            r#"{"ok":{"payload":[]}}"#,
            r#"{"ok":{"payload":{"url":null}}}"#,
            r#"{"ok":{"payload":{"body":[1]}}}"#,
            r#"{"ok":{"payload":{"url":"u","body":[256]}}}"#,
        ] {
            assert!(
                matches!(reply(text), Err(ActionReplyFault::WrongShape(_))),
                "{text}"
            );
        }
        for text in ["", "{", r#"{"ok":{"payload":{"url":"u"}}"#, "not json"] {
            assert!(
                matches!(reply(text), Err(ActionReplyFault::Unreadable(_))),
                "{text}"
            );
        }
    }
}
