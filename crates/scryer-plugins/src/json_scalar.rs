//! Lenient JSON scalars and config objects, decoded through the shared codec.
//!
//! Plugin and indexer configs are operator-edited JSON: numbers arrive as
//! strings, fields change type, unknown fields appear. A reader keeps each
//! field it reads as a [`Scalar`] and decides how leniently to read it, with
//! the same answers `serde_json::Value`'s accessors gave. A config object is
//! read as a [`ConfigObject`]: one pass, keys and strings borrowed from the
//! input, the last value of a repeated key wins, arrays and objects inside it
//! skipped without being built.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

use scryer_codec::json::JsonError;
use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// One JSON value as a config reader reads it: strings borrow from the input
/// where they can, arrays and objects are skipped.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Scalar<'a> {
    #[default]
    Null,
    /// Any integer that fits `i64`.
    Int(i64),
    /// A non-negative integer past `i64::MAX`.
    UInt(u64),
    Str(Cow<'a, str>),
    /// A boolean, a fractional number, an array or an object: present, never
    /// read as an integer or a string.
    Other,
}

impl Scalar<'_> {
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(value) => Some(value),
            _ => None,
        }
    }

    /// The integer, when the JSON number is a non-negative integer.
    pub(crate) fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Int(value) => u64::try_from(*value).ok(),
            Self::UInt(value) => Some(*value),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for Scalar<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ScalarVisitor)
    }
}

struct ScalarVisitor;

impl<'de> Visitor<'de> for ScalarVisitor {
    type Value = Scalar<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        let _ = value;
        Ok(Scalar::Other)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Scalar::Int(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        Ok(i64::try_from(value).map_or(Scalar::UInt(value), Scalar::Int))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E> {
        let _ = value;
        Ok(Scalar::Other)
    }

    fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E> {
        Ok(Scalar::Str(Cow::Borrowed(value)))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Scalar::Str(Cow::Owned(value.to_owned())))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(Scalar::Str(Cow::Owned(value)))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Scalar::Null)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Scalar::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        Scalar::deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
        drain_seq(seq)?;
        Ok(Scalar::Other)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        drain_map(map)?;
        Ok(Scalar::Other)
    }
}

fn drain_seq<'de, A: SeqAccess<'de>>(mut seq: A) -> Result<(), A::Error> {
    while seq.next_element::<IgnoredAny>()?.is_some() {}
    Ok(())
}

fn drain_map<'de, A: MapAccess<'de>>(mut map: A) -> Result<(), A::Error> {
    while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
    Ok(())
}

/// An object key, borrowed from the input when it holds no escapes.
struct RawKey<'de>(Cow<'de, str>);

impl<'de> Deserialize<'de> for RawKey<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeyVisitor;

        impl<'de> Visitor<'de> for KeyVisitor {
            type Value = RawKey<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object key")
            }

            fn visit_borrowed_str<E>(self, key: &'de str) -> Result<Self::Value, E> {
                Ok(RawKey(Cow::Borrowed(key)))
            }

            fn visit_str<E>(self, key: &str) -> Result<Self::Value, E> {
                Ok(RawKey(Cow::Owned(key.to_owned())))
            }
        }

        deserializer.deserialize_str(KeyVisitor)
    }
}

/// A JSON config document read field by field.
///
/// Any well-formed JSON decodes: a value that is not an object is
/// [`ConfigObject::NotObject`], so the caller decides what that means
/// without telling shapes apart from error kinds. Inside an object the last
/// value of a repeated key wins, as it did with `serde_json::Value`. The
/// map holds one entry per distinct top-level key of a config the operator
/// or Scryer wrote; it is bounded by the input, which the codec's default
/// limits bound.
#[derive(Debug, Default)]
pub(crate) enum ConfigObject<'a> {
    Object(HashMap<Cow<'a, str>, Scalar<'a>>),
    #[default]
    NotObject,
}

impl<'a> ConfigObject<'a> {
    /// Decode `raw` through the shared codec.
    pub(crate) fn parse(raw: &'a str) -> Result<Self, JsonError> {
        scryer_codec::json::from_str(raw)
    }

    pub(crate) fn get(&self, key: &str) -> Option<&Scalar<'a>> {
        match self {
            Self::Object(fields) => fields.get(key),
            Self::NotObject => None,
        }
    }

    /// The field's text, when the field is a JSON string.
    pub(crate) fn str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Scalar::as_str)
    }
}

impl<'de> Deserialize<'de> for ConfigObject<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;

        impl<'de> Visitor<'de> for ObjectVisitor {
            type Value = ConfigObject<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut fields = HashMap::new();
                while let Some(RawKey(key)) = map.next_key::<RawKey<'de>>()? {
                    let value = map.next_value::<Scalar<'de>>()?;
                    fields.insert(key, value);
                }
                Ok(ConfigObject::Object(fields))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(ConfigObject::NotObject)
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ConfigObject::NotObject)
            }

            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ConfigObject::NotObject)
            }

            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ConfigObject::NotObject)
            }

            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ConfigObject::NotObject)
            }

            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ConfigObject::NotObject)
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(ConfigObject::NotObject)
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(ConfigObject::NotObject)
            }
        }

        deserializer.deserialize_any(ObjectVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_object_reads_strings_and_skips_nested_values() {
        let config = ConfigObject::parse(
            r#"{"base_url":"https://example.invalid","nested":{"a":[1,2]},"count":"7","n":3}"#,
        )
        .unwrap();
        assert_eq!(config.str("base_url"), Some("https://example.invalid"));
        assert_eq!(config.get("nested"), Some(&Scalar::Other));
        assert_eq!(config.str("count"), Some("7"));
        assert_eq!(config.get("n"), Some(&Scalar::Int(3)));
        assert_eq!(config.str("n"), None);
        assert_eq!(config.get("missing"), None);
    }

    #[test]
    fn config_object_keeps_the_last_value_of_a_repeated_key() {
        let config = ConfigObject::parse(r#"{"api_key":"first","api_key":"second"}"#).unwrap();
        assert_eq!(config.str("api_key"), Some("second"));
    }

    #[test]
    fn config_object_reads_non_objects_as_not_object() {
        for raw in ["null", "[1,{\"a\":2}]", "\"text\"", "12", "true", "1.5"] {
            let config = ConfigObject::parse(raw).unwrap();
            assert!(matches!(config, ConfigObject::NotObject), "{raw}");
            assert_eq!(config.str("base_url"), None);
        }
    }

    #[test]
    fn config_object_rejects_malformed_json() {
        assert!(ConfigObject::parse("{\"base_url\":").is_err());
        assert!(ConfigObject::parse("not json").is_err());
    }

    #[test]
    fn scalars_follow_value_accessors() {
        let decode = |raw: &'static str| scryer_codec::json::from_str::<Scalar<'_>>(raw).unwrap();
        assert_eq!(decode("3").as_u64(), Some(3));
        assert_eq!(decode("-3").as_u64(), None);
        assert_eq!(decode("3.0").as_u64(), None);
        assert_eq!(decode("18446744073709551615").as_u64(), Some(u64::MAX));
        assert_eq!(decode("\"2\"").as_str(), Some("2"));
        assert_eq!(decode("\"2\"").as_u64(), None);
        assert_eq!(decode("{\"a\":[1]}"), Scalar::Other);
    }
}
