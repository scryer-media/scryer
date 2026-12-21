//! Lenient readers for JSON documents from other applications.
//!
//! A field of an unexpected type reads as absent or as [`Scalar::Other`],
//! a list element that is not an object can be skipped, and a repeated key
//! keeps its last value, as a JSON tree does. Values the reader does not
//! use are skipped in place and never allocated; strings borrow from the
//! input until they are kept.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// One JSON value read as a scalar. Arrays and objects are skipped and read
/// as [`Scalar::Other`]; `null` is absent (`Option::None`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Scalar<'a> {
    Str(Cow<'a, str>),
    I64(i64),
    U64(u64),
    F64(f64),
    Bool(bool),
    Other,
}

impl<'a> Scalar<'a> {
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(text) => Some(text),
            Self::I64(_) | Self::U64(_) | Self::F64(_) | Self::Bool(_) | Self::Other => None,
        }
    }

    /// An integer that fits `i64`; floats are not integers.
    pub(crate) fn as_i64(&self) -> Option<i64> {
        match self {
            Self::I64(value) => Some(*value),
            Self::U64(value) => i64::try_from(*value).ok(),
            Self::Str(_) | Self::F64(_) | Self::Bool(_) | Self::Other => None,
        }
    }

    /// A non-negative integer; floats are not integers.
    pub(crate) fn as_u64(&self) -> Option<u64> {
        match self {
            Self::I64(value) => u64::try_from(*value).ok(),
            Self::U64(value) => Some(*value),
            Self::Str(_) | Self::F64(_) | Self::Bool(_) | Self::Other => None,
        }
    }

    /// Any number, as `f64`.
    pub(crate) fn as_f64(&self) -> Option<f64> {
        match self {
            Self::I64(value) => Some(*value as f64),
            Self::U64(value) => Some(*value as f64),
            Self::F64(value) => Some(*value),
            Self::Str(_) | Self::Bool(_) | Self::Other => None,
        }
    }

    /// The same value, its text no longer borrowed from the input.
    pub(crate) fn into_owned(self) -> Scalar<'static> {
        match self {
            Self::Str(text) => Scalar::Str(Cow::Owned(text.into_owned())),
            Self::I64(value) => Scalar::I64(value),
            Self::U64(value) => Scalar::U64(value),
            Self::F64(value) => Scalar::F64(value),
            Self::Bool(value) => Scalar::Bool(value),
            Self::Other => Scalar::Other,
        }
    }

    pub(crate) fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            Self::Str(_) | Self::I64(_) | Self::U64(_) | Self::F64(_) | Self::Other => None,
        }
    }

    /// A number written the way `serde_json` writes it.
    pub(crate) fn number_text(&self) -> Option<String> {
        match self {
            Self::I64(value) => Some(value.to_string()),
            Self::U64(value) => Some(value.to_string()),
            Self::F64(value) => {
                serde_json::Number::from_f64(*value).map(|number| number.to_string())
            }
            Self::Str(_) | Self::Bool(_) | Self::Other => None,
        }
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for Scalar<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ScalarVisitor<'a>(PhantomData<Scalar<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for ScalarVisitor<'a> {
            type Value = Scalar<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
                Ok(Scalar::Bool(value))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                Ok(Scalar::I64(value))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                Ok(Scalar::U64(value))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
                Ok(Scalar::F64(value))
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(Scalar::Str(Cow::Borrowed(value)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Scalar::Str(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Scalar::Str(Cow::Owned(value)))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(Scalar::Other)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Scalar::Other)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(Scalar::Other)
            }
        }

        deserializer.deserialize_any(ScalarVisitor(PhantomData))
    }
}

/// An object decoded as `T`, or `None` for any other JSON value (skipped).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ObjectOr<T>(pub(crate) Option<T>);

impl<T> ObjectOr<T> {
    pub(crate) fn into_inner(self) -> Option<T> {
        self.0
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for ObjectOr<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = ObjectOr<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(|v| ObjectOr(Some(v)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(ObjectOr(None))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }
        }

        deserializer.deserialize_any(ObjectVisitor(PhantomData))
    }
}

/// An array whose elements decode as `T` (each one lenient on its own), or
/// `None` when the value is not an array.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ArrayOr<T>(pub(crate) Option<Vec<T>>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for ArrayOr<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ArrayVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ArrayVisitor<T> {
            type Value = ArrayOr<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                // Grows with the elements actually present, never from a hint.
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<T>()? {
                    items.push(item);
                }
                Ok(ArrayOr(Some(items)))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(ArrayOr(None))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }
        }

        deserializer.deserialize_any(ArrayVisitor(PhantomData))
    }
}

/// A JSON string (or object key), borrowed from the input unless it holds
/// escapes. Any other value is a decode error.
pub(crate) struct Text<'de>(pub(crate) Cow<'de, str>);

impl<'de> Deserialize<'de> for Text<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TextVisitor;

        impl<'de> Visitor<'de> for TextVisitor {
            type Value = Text<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a string")
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(Text(Cow::Borrowed(value)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Text(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Text(Cow::Owned(value)))
            }
        }

        deserializer.deserialize_str(TextVisitor)
    }
}

/// A present value, `null` included, read as `T`: for a record field that
/// must tell a `null` from a missing key. For [`lenient_record`]'s `via`.
pub(crate) fn present<'de, A: MapAccess<'de>, T: Deserialize<'de>>(
    map: &mut A,
) -> Result<Option<T>, A::Error> {
    map.next_value::<T>().map(Some)
}

/// A present value as a tree, `null` included, for a record field whose
/// contents are kept as given. For [`lenient_record`]'s `via`.
pub(crate) fn present_entry<'de, A: MapAccess<'de>>(
    map: &mut A,
) -> Result<Option<serde_json::Value>, A::Error> {
    map.next_value::<serde_json::Value>().map(Some)
}

/// Reads a record from an object: missing keys keep their default, unknown
/// keys are skipped unread, and a repeated key keeps its last value, as a
/// JSON tree does. Third-party bodies sometimes repeat keys; a derived
/// decoder would refuse the whole body. The record derives `Default` and
/// has one lifetime, `'a`, for strings borrowed from the input.
macro_rules! lenient_record {
    (@read $map:ident) => {
        $map.next_value()?
    };
    (@read $map:ident $via:path) => {
        $via(&mut $map)?
    };
    ($name:ident { $($key:literal => $field:ident $(via $via:path)?),* $(,)? }) => {
        impl<'de: 'a, 'a> ::serde::Deserialize<'de> for $name<'a> {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::std::result::Result<Self, D::Error> {
                struct RecordVisitor<'a>(::std::marker::PhantomData<$name<'a>>);

                impl<'de: 'a, 'a> ::serde::de::Visitor<'de> for RecordVisitor<'a> {
                    type Value = $name<'a>;

                    fn expecting(
                        &self,
                        formatter: &mut ::std::fmt::Formatter<'_>,
                    ) -> ::std::fmt::Result {
                        formatter.write_str(concat!("a ", stringify!($name), " object"))
                    }

                    fn visit_map<A: ::serde::de::MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> ::std::result::Result<Self::Value, A::Error> {
                        let mut record = <$name<'a> as ::std::default::Default>::default();
                        while let Some(key) = map.next_key::<$crate::json_lenient::Text<'de>>()? {
                            match key.0.as_ref() {
                                $($key => record.$field = $crate::json_lenient::lenient_record!(@read map $($via)?),)*
                                _ => {
                                    map.next_value::<::serde::de::IgnoredAny>()?;
                                }
                            }
                        }
                        Ok(record)
                    }
                }

                deserializer.deserialize_map(RecordVisitor(::std::marker::PhantomData))
            }
        }
    };
}

pub(crate) use lenient_record;
