//! Field types for third-party JSON answers that are looser than their
//! documentation: numbers sent as strings, ids as either, fields missing or of
//! another type. Each type decodes straight from the body, takes exactly the
//! JSON shapes it names, and reads any other value as absent instead of
//! failing the whole answer. Every missing field reads as absent too, so
//! declare these fields `#[serde(default)]`.
//!
//! The scalar types match what `serde_json::Value`'s accessors returned
//! (`as_str`, `as_u64`, `as_i64`, `as_f64`, `as_bool`), so a reader moved off
//! `Value` keeps the answers it accepted.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// Consumes the rest of an array or object the field does not take.
macro_rules! ignore_compound {
    ($out:expr) => {
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            while seq.next_element::<IgnoredAny>()?.is_some() {}
            Ok($out)
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
            Ok($out)
        }
    };
}

/// Answers every scalar the field does not take with absent.
macro_rules! absent_scalars {
    ($out:expr; $($method:ident: $ty:ty),*) => {
        $(
            fn $method<E: de::Error>(self, _: $ty) -> Result<Self::Value, E> {
                Ok($out)
            }
        )*
    };
}

/// Lets `null` and an explicit `Some` through to the inner visitor.
macro_rules! option_passthrough {
    ($out:expr) => {
        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
            deserializer.deserialize_any(self)
        }
    };
}

/// A JSON string, as sent. Any other value is absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text(pub Option<String>);

impl Text {
    pub fn into_inner(self) -> Option<String> {
        self.0
    }

    pub fn as_deref(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TextVisitor;
        impl<'de> Visitor<'de> for TextVisitor {
            type Value = Text;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Text, E> {
                Ok(Text(Some(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Text, E> {
                Ok(Text(Some(value)))
            }

            absent_scalars!(Text(None); visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64);
            option_passthrough!(Text(None));
            ignore_compound!(Text(None));
        }
        deserializer.deserialize_any(TextVisitor)
    }
}

/// An identifier sent as a JSON string (as sent) or a number (its decimal
/// text, as `serde_json` prints it). Any other value is absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id(pub Option<String>);

impl Id {
    pub fn into_inner(self) -> Option<String> {
        self.0
    }

    pub fn as_deref(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct IdVisitor;
        impl<'de> Visitor<'de> for IdVisitor {
            type Value = Id;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Id, E> {
                Ok(Id(Some(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Id, E> {
                Ok(Id(Some(value)))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Id, E> {
                Ok(Id(Some(value.to_string())))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Id, E> {
                Ok(Id(Some(value.to_string())))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Id, E> {
                // `serde_json` prints a float with a fraction or exponent
                // (`1.0`, `1e20`); `Debug` matches it for finite values.
                Ok(Id(value.is_finite().then(|| format!("{value:?}"))))
            }

            absent_scalars!(Id(None); visit_bool: bool);
            option_passthrough!(Id(None));
            ignore_compound!(Id(None));
        }
        deserializer.deserialize_any(IdVisitor)
    }
}

/// A non-negative JSON integer (`Value::as_u64`). Any other value, a float or
/// a numeric string included, is absent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unsigned(pub Option<u64>);

impl Unsigned {
    pub fn get(self) -> Option<u64> {
        self.0
    }
}

impl<'de> Deserialize<'de> for Unsigned {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct UnsignedVisitor;
        impl<'de> Visitor<'de> for UnsignedVisitor {
            type Value = Unsigned;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Unsigned, E> {
                Ok(Unsigned(Some(value)))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Unsigned, E> {
                Ok(Unsigned(u64::try_from(value).ok()))
            }

            absent_scalars!(Unsigned(None); visit_bool: bool, visit_f64: f64, visit_str: &str);
            option_passthrough!(Unsigned(None));
            ignore_compound!(Unsigned(None));
        }
        deserializer.deserialize_any(UnsignedVisitor)
    }
}

/// A JSON integer within `i64` (`Value::as_i64`). Any other value, a float or
/// a numeric string included, is absent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signed(pub Option<i64>);

impl Signed {
    pub fn get(self) -> Option<i64> {
        self.0
    }
}

impl<'de> Deserialize<'de> for Signed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct SignedVisitor;
        impl<'de> Visitor<'de> for SignedVisitor {
            type Value = Signed;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Signed, E> {
                Ok(Signed(Some(value)))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Signed, E> {
                Ok(Signed(i64::try_from(value).ok()))
            }

            absent_scalars!(Signed(None); visit_bool: bool, visit_f64: f64, visit_str: &str);
            option_passthrough!(Signed(None));
            ignore_compound!(Signed(None));
        }
        deserializer.deserialize_any(SignedVisitor)
    }
}

/// Any JSON number as `f64` (`Value::as_f64`). Any other value is absent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float(pub Option<f64>);

impl Float {
    pub fn get(self) -> Option<f64> {
        self.0
    }
}

impl<'de> Deserialize<'de> for Float {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FloatVisitor;
        impl<'de> Visitor<'de> for FloatVisitor {
            type Value = Float;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Float, E> {
                Ok(Float(Some(value)))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Float, E> {
                Ok(Float(Some(value as f64)))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Float, E> {
                Ok(Float(Some(value as f64)))
            }

            absent_scalars!(Float(None); visit_bool: bool, visit_str: &str);
            option_passthrough!(Float(None));
            ignore_compound!(Float(None));
        }
        deserializer.deserialize_any(FloatVisitor)
    }
}

/// A JSON boolean (`Value::as_bool`). Any other value is absent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flag(pub Option<bool>);

impl Flag {
    pub fn get(self) -> Option<bool> {
        self.0
    }
}

impl<'de> Deserialize<'de> for Flag {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FlagVisitor;
        impl<'de> Visitor<'de> for FlagVisitor {
            type Value = Flag;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Flag, E> {
                Ok(Flag(Some(value)))
            }

            absent_scalars!(Flag(None); visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            option_passthrough!(Flag(None));
            ignore_compound!(Flag(None));
        }
        deserializer.deserialize_any(FlagVisitor)
    }
}

/// A JSON object decoded as `T`; any other value reads as `T::default()`.
/// `T`'s own fields should be lenient types so a mistyped field does not fail
/// the object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object<T>(pub T);

impl<T> Object<T> {
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<'de, T: Deserialize<'de> + Default> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de> + Default> Visitor<'de> for ObjectVisitor<T> {
            type Value = Object<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Object<T>, A::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map)).map(Object)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Object<T>, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Object(T::default()))
            }

            absent_scalars!(Object(T::default()); visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            option_passthrough!(Object(T::default()));
        }
        deserializer.deserialize_any(ObjectVisitor(PhantomData))
    }
}

/// A JSON object decoded as `T`; any other value, `null` included, is
/// absent. For a field whose absence the caller reports on its own.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionalObject<T>(pub Option<T>);

impl<T> Default for OptionalObject<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> OptionalObject<T> {
    pub fn into_inner(self) -> Option<T> {
        self.0
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for OptionalObject<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct OptionalObjectVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for OptionalObjectVisitor<T> {
            type Value = OptionalObject<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<OptionalObject<T>, A::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(|value| OptionalObject(Some(value)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<OptionalObject<T>, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(OptionalObject(None))
            }

            absent_scalars!(OptionalObject(None); visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            option_passthrough!(OptionalObject(None));
        }
        deserializer.deserialize_any(OptionalObjectVisitor(PhantomData))
    }
}

/// A JSON array of `T`; any other value reads as no items. Each element is
/// decoded as `T`, so `T` should itself be lenient (an [`Object`], say) when
/// an element of another shape must not fail the list.
#[derive(Clone, Debug, PartialEq)]
pub struct List<T>(pub Vec<T>);

impl<T> Default for List<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> List<T> {
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for List<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for ListVisitor<T> {
            type Value = List<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<List<T>, A::Error> {
                // Grows with what is sent; the body limit bounds it.
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<T>()? {
                    items.push(item);
                }
                Ok(List(items))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<List<T>, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(List::default())
            }

            absent_scalars!(List::default(); visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            option_passthrough!(List::default());
        }
        deserializer.deserialize_any(ListVisitor(PhantomData))
    }
}

/// A JSON object's entries in the order sent, each value decoded as `V`; any
/// other value reads as no entries. A key sent twice keeps the place it was
/// first sent at and the value sent last, as a `serde_json::Map` with
/// `preserve_order` did.
#[derive(Clone, Debug, PartialEq)]
pub struct Entries<V>(pub Vec<(String, V)>);

impl<V> Default for Entries<V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<V> Entries<V> {
    pub fn into_inner(self) -> Vec<(String, V)> {
        self.0
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for Entries<V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct EntriesVisitor<V>(PhantomData<V>);
        impl<'de, V: Deserialize<'de>> Visitor<'de> for EntriesVisitor<V> {
            type Value = Entries<V>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entries<V>, A::Error> {
                // Grows with what is sent; the body limit bounds it. Small
                // objects find a repeated key by a scan; past
                // `SCAN_LIMIT` entries an index of positions takes over, so a
                // large object stays linear.
                const SCAN_LIMIT: usize = 16;
                let mut entries: Vec<(String, V)> = Vec::new();
                let mut index: Option<std::collections::HashMap<String, usize>> = None;
                while let Some((key, value)) = map.next_entry::<String, V>()? {
                    let earlier = match &index {
                        Some(index) => index.get(&key).copied(),
                        None => entries.iter().position(|(sent, _)| *sent == key),
                    };
                    if let Some(position) = earlier {
                        if let Some(entry) = entries.get_mut(position) {
                            entry.1 = value;
                        }
                        continue;
                    }
                    if let Some(index) = index.as_mut() {
                        index.insert(key.clone(), entries.len());
                    }
                    entries.push((key, value));
                    if index.is_none() && entries.len() > SCAN_LIMIT {
                        index = Some(
                            entries
                                .iter()
                                .enumerate()
                                .map(|(position, (key, _))| (key.clone(), position))
                                .collect(),
                        );
                    }
                }
                Ok(Entries(entries))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Entries<V>, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Entries::default())
            }

            absent_scalars!(Entries::default(); visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            option_passthrough!(Entries::default());
        }
        deserializer.deserialize_any(EntriesVisitor(PhantomData))
    }
}

/// A JSON string or number, keeping which it was: some readers take only a
/// string where others take either. Any other value is [`Scalar::Other`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Scalar {
    /// No value was decoded.
    #[default]
    Absent,
    /// A JSON string, as sent.
    String(String),
    /// A JSON number, as its decimal text (as [`Id`] prints it).
    Number(String),
    /// Any other JSON value.
    Other,
}

impl Scalar {
    /// The string, as `Value::as_str` gives it.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            Self::Absent | Self::Number(_) | Self::Other => None,
        }
    }

    /// The string or the number's text.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::String(text) | Self::Number(text) => Some(text),
            Self::Absent | Self::Other => None,
        }
    }
}

impl<'de> Deserialize<'de> for Scalar {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ScalarVisitor;
        impl<'de> Visitor<'de> for ScalarVisitor {
            type Value = Scalar;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Scalar, E> {
                Ok(Scalar::String(value.to_owned()))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Scalar, E> {
                Ok(Scalar::String(value))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Scalar, E> {
                Ok(Scalar::Number(value.to_string()))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Scalar, E> {
                Ok(Scalar::Number(value.to_string()))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Scalar, E> {
                Ok(if value.is_finite() {
                    Scalar::Number(format!("{value:?}"))
                } else {
                    Scalar::Other
                })
            }

            absent_scalars!(Scalar::Other; visit_bool: bool);
            option_passthrough!(Scalar::Other);
            ignore_compound!(Scalar::Other);
        }
        deserializer.deserialize_any(ScalarVisitor)
    }
}

/// An integer sent as a JSON number or as a numeric string. A float is
/// truncated toward zero, and a number past `i64` saturates; a string must
/// parse as an `i64` once trimmed. Any other value is absent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntegerOrString(pub Option<i64>);

impl IntegerOrString {
    pub fn get(self) -> Option<i64> {
        self.0
    }
}

impl<'de> Deserialize<'de> for IntegerOrString {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct IntegerVisitor;
        impl<'de> Visitor<'de> for IntegerVisitor {
            type Value = IntegerOrString;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<IntegerOrString, E> {
                Ok(IntegerOrString(Some(value)))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<IntegerOrString, E> {
                Ok(IntegerOrString(Some(
                    i64::try_from(value).unwrap_or(i64::MAX),
                )))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<IntegerOrString, E> {
                // `as` truncates and saturates, as the reader it replaces did.
                Ok(IntegerOrString(Some(value as i64)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<IntegerOrString, E> {
                Ok(IntegerOrString(value.trim().parse().ok()))
            }

            absent_scalars!(IntegerOrString(None); visit_bool: bool);
            option_passthrough!(IntegerOrString(None));
            ignore_compound!(IntegerOrString(None));
        }
        deserializer.deserialize_any(IntegerVisitor)
    }
}

/// A non-negative integer sent as a JSON number or as a numeric string. A
/// float is absent; a string must parse as a `u64` once trimmed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnsignedOrString(pub Option<u64>);

impl UnsignedOrString {
    pub fn get(self) -> Option<u64> {
        self.0
    }
}

impl<'de> Deserialize<'de> for UnsignedOrString {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct UnsignedVisitor;
        impl<'de> Visitor<'de> for UnsignedVisitor {
            type Value = UnsignedOrString;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<UnsignedOrString, E> {
                Ok(UnsignedOrString(Some(value)))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<UnsignedOrString, E> {
                Ok(UnsignedOrString(u64::try_from(value).ok()))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<UnsignedOrString, E> {
                Ok(UnsignedOrString(value.trim().parse().ok()))
            }

            absent_scalars!(UnsignedOrString(None); visit_bool: bool, visit_f64: f64);
            option_passthrough!(UnsignedOrString(None));
            ignore_compound!(UnsignedOrString(None));
        }
        deserializer.deserialize_any(UnsignedVisitor)
    }
}

/// A JSON array of `T`, kept apart from a field that was not sent and from
/// a value of any other shape, for a field whose wrong shape the caller
/// reports rather than reads as empty.
#[derive(Clone, Debug, PartialEq)]
pub enum Array<T> {
    /// Not sent: the default, never decoded.
    Absent,
    /// A JSON array.
    Items(Vec<T>),
    /// Any other value, `null` included.
    Other,
}

impl<T> Default for Array<T> {
    fn default() -> Self {
        Self::Absent
    }
}

impl<T> Array<T> {
    /// The items of an array; `None` when absent or of another shape.
    pub fn into_items(self) -> Option<Vec<T>> {
        match self {
            Self::Items(items) => Some(items),
            Self::Absent | Self::Other => None,
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Array<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ArrayVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for ArrayVisitor<T> {
            type Value = Array<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Array<T>, A::Error> {
                List::<T>::deserialize(de::value::SeqAccessDeserializer::new(seq))
                    .map(|list| Array::Items(list.0))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Array<T>, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(Array::Other)
            }

            absent_scalars!(Array::Other; visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            option_passthrough!(Array::Other);
        }
        deserializer.deserialize_any(ArrayVisitor(PhantomData))
    }
}

/// A field of a [`lenient_object!`] struct declared `folded`: the value sent
/// under the exact key, and the value sent under the first key that differs
/// only in ASCII case, kept apart so a reader can take either.
#[derive(Clone, Debug, PartialEq)]
pub struct Keyed<T> {
    exact: Option<T>,
    folded: Option<T>,
}

impl<T> Default for Keyed<T> {
    fn default() -> Self {
        Self {
            exact: None,
            folded: None,
        }
    }
}

impl<T> Keyed<T> {
    /// The value under the exact key, else under a key that differs only in
    /// case.
    pub fn get(&self) -> Option<&T> {
        self.exact.as_ref().or(self.folded.as_ref())
    }

    /// The value under the exact key only.
    pub fn exact(&self) -> Option<&T> {
        self.exact.as_ref()
    }

    /// [`Self::get`], by value.
    pub fn into_value(self) -> Option<T> {
        self.exact.or(self.folded)
    }

    /// Decodes the next map value into this field. A repeated exact key
    /// replaces the earlier value; only the first case-folded key is kept.
    #[doc(hidden)]
    pub fn take<'de, A: MapAccess<'de>>(&mut self, map: &mut A, exact: bool) -> Result<(), A::Error>
    where
        T: Deserialize<'de>,
    {
        if exact {
            self.exact = Some(map.next_value()?);
        } else if self.folded.is_none() {
            self.folded = Some(map.next_value()?);
        } else {
            map.next_value::<IgnoredAny>()?;
        }
        Ok(())
    }
}

/// Reads the one key a wrapper object takes, skipping every other key
/// unread. A repeated key keeps its last value, as a `serde_json::Map` did;
/// `None` when the key was not sent. For a generic wrapper the
/// [`lenient_object!`] macro cannot declare.
pub fn only_key<'de, D, T>(deserializer: D, key: &'static str) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct OnlyKey<T> {
        key: &'static str,
        marker: PhantomData<T>,
    }
    impl<'de, T: Deserialize<'de>> Visitor<'de> for OnlyKey<T> {
        type Value = Option<T>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a JSON object")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Option<T>, A::Error> {
            let mut value = None;
            while let Some(found) = map.next_key_seed(KeyIs(self.key))? {
                if found {
                    value = Some(map.next_value()?);
                } else {
                    map.next_value::<IgnoredAny>()?;
                }
            }
            Ok(value)
        }
    }
    deserializer.deserialize_map(OnlyKey {
        key,
        marker: PhantomData,
    })
}

/// Whether an object key is exactly the one key [`only_key`] takes.
#[derive(Clone, Copy)]
struct KeyIs(&'static str);

impl<'de> de::DeserializeSeed<'de> for KeyIs {
    type Value = bool;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<bool, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for KeyIs {
    type Value = bool;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object key")
    }

    fn visit_str<E: de::Error>(self, key: &str) -> Result<bool, E> {
        Ok(key == self.0)
    }
}

/// Which declared key an object key names, for [`lenient_object!`].
#[doc(hidden)]
pub struct KeyMatch {
    pub name: &'static str,
    pub exact: bool,
}

/// Matches an object key against a struct's declared keys without copying
/// it: exactly, or with `fold_case` also ignoring ASCII case.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct KeySeed {
    pub names: &'static [&'static str],
    pub fold_case: bool,
}

impl<'de> de::DeserializeSeed<'de> for KeySeed {
    type Value = Option<KeyMatch>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for KeySeed {
    type Value = Option<KeyMatch>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object key")
    }

    fn visit_str<E: de::Error>(self, key: &str) -> Result<Self::Value, E> {
        if let Some(name) = self.names.iter().find(|name| **name == key) {
            return Ok(Some(KeyMatch { name, exact: true }));
        }
        Ok(self
            .fold_case
            .then(|| self.names.iter().find(|name| name.eq_ignore_ascii_case(key)))
            .flatten()
            .map(|name| KeyMatch { name, exact: false }))
    }
}

#[doc(hidden)]
pub use serde as __serde;

/// Declares a struct decoded from a JSON object one key at a time, taking
/// only the declared keys and skipping the rest without decoding them.
///
/// `exact`: each field is `T` (`Default` when absent) and a repeated key
/// keeps its last value, as a `serde_json::Map` did. `folded`: each field is
/// a [`Keyed<T>`] that also takes a key differing only in ASCII case, for
/// servers whose key casing varies.
#[macro_export]
macro_rules! lenient_object {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident (exact) {
            $( $fvis:vis $field:ident: $ty:ty = $key:literal, )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Default)]
        $vis struct $name { $( $fvis $field: $ty, )* }

        $crate::lenient_object!(@impl exact, $name, false, { $( $field = $key, )* });
    };
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident (folded) {
            $( $fvis:vis $field:ident: $ty:ty = $key:literal, )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Default)]
        $vis struct $name { $( $fvis $field: $crate::lenient::Keyed<$ty>, )* }

        $crate::lenient_object!(@impl folded, $name, true, { $( $field = $key, )* });
    };
    (@take exact, $object:ident . $field:ident, $map:ident, $exact:ident) => {
        $object.$field = $map.next_value()?;
    };
    (@take folded, $object:ident . $field:ident, $map:ident, $exact:ident) => {
        $object.$field.take(&mut $map, $exact)?;
    };
    (@impl $mode:ident, $name:ident, $fold:expr, { $( $field:ident = $key:literal, )* }) => {
        impl<'de> $crate::lenient::__serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
            where
                D: $crate::lenient::__serde::Deserializer<'de>,
            {
                use $crate::lenient::__serde::de::{IgnoredAny, MapAccess, Visitor};

                const NAMES: &[&str] = &[$($key),*];
                struct ObjectVisitor;
                impl<'de> Visitor<'de> for ObjectVisitor {
                    type Value = $name;

                    fn expecting(
                        &self,
                        formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        formatter.write_str("a JSON object")
                    }

                    fn visit_map<A: MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> ::core::result::Result<$name, A::Error> {
                        let mut object = <$name as ::core::default::Default>::default();
                        let seed = $crate::lenient::KeySeed { names: NAMES, fold_case: $fold };
                        while let Some(found) = map.next_key_seed(seed)? {
                            let Some(found) = found else {
                                map.next_value::<IgnoredAny>()?;
                                continue;
                            };
                            #[allow(unused_variables)]
                            let exact = found.exact;
                            $(
                                if found.name == $key {
                                    $crate::lenient_object!(@take $mode, object.$field, map, exact);
                                    continue;
                                }
                            )*
                            map.next_value::<IgnoredAny>()?;
                        }
                        Ok(object)
                    }
                }
                deserializer.deserialize_map(ObjectVisitor)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Default, Deserialize, PartialEq)]
    struct Row {
        #[serde(default)]
        text: Text,
        #[serde(default)]
        id: Id,
        #[serde(default)]
        unsigned: Unsigned,
        #[serde(default)]
        signed: Signed,
        #[serde(default)]
        float: Float,
        #[serde(default)]
        flag: Flag,
    }

    fn row(json: &str) -> Row {
        scryer_codec::json::from_str(json).expect("a lenient row always decodes")
    }

    #[test]
    fn each_scalar_takes_only_its_own_shape() {
        assert_eq!(
            row(r#"{"text":" a ","id":"x1","unsigned":7,"signed":-3,"float":1.5,"flag":true}"#),
            Row {
                text: Text(Some(" a ".into())),
                id: Id(Some("x1".into())),
                unsigned: Unsigned(Some(7)),
                signed: Signed(Some(-3)),
                float: Float(Some(1.5)),
                flag: Flag(Some(true)),
            }
        );
        assert_eq!(
            row(r#"{"text":5,"id":true,"unsigned":-1,"signed":2.5,"float":"1","flag":1}"#),
            Row::default()
        );
        assert_eq!(
            row(r#"{"text":null,"id":[1],"unsigned":"7","signed":{"a":1},"float":null}"#),
            Row::default()
        );
        assert_eq!(row("{}"), Row::default());
    }

    #[test]
    fn an_id_takes_a_string_or_a_number() {
        assert_eq!(row(r#"{"id":42}"#).id, Id(Some("42".into())));
        assert_eq!(row(r#"{"id":-42}"#).id, Id(Some("-42".into())));
        assert_eq!(row(r#"{"id":1.0}"#).id, Id(Some("1.0".into())));
        assert_eq!(row(r#"{"id":"0042"}"#).id, Id(Some("0042".into())));
    }

    #[test]
    fn integers_follow_the_value_accessors() {
        assert_eq!(row(r#"{"unsigned":3.0}"#).unsigned, Unsigned(None));
        assert_eq!(
            row(r#"{"signed":18446744073709551615}"#).signed,
            Signed(None)
        );
        assert_eq!(
            row(r#"{"unsigned":18446744073709551615}"#).unsigned,
            Unsigned(Some(u64::MAX))
        );
        assert_eq!(row(r#"{"float":3}"#).float, Float(Some(3.0)));
    }

    #[test]
    fn containers_read_another_shape_as_empty() {
        let list: List<Object<Row>> =
            scryer_codec::json::from_str(r#"[{"text":"a"}, 5, "x", null, {"id":1}]"#).unwrap();
        assert_eq!(list.0.len(), 5);
        assert_eq!(list.0[0].0.text, Text(Some("a".into())));
        assert_eq!(list.0[1].0, Row::default());
        assert_eq!(list.0[4].0.id, Id(Some("1".into())));
        let not_a_list: List<Row> = scryer_codec::json::from_str(r#"{"a":1}"#).unwrap();
        assert!(not_a_list.0.is_empty());
        let entries: Entries<Text> =
            scryer_codec::json::from_str(r#"{"Tmdb":"1","Imdb":"tt2","Bad":3}"#).unwrap();
        assert_eq!(
            entries.0,
            vec![
                ("Tmdb".to_string(), Text(Some("1".into()))),
                ("Imdb".to_string(), Text(Some("tt2".into()))),
                ("Bad".to_string(), Text(None)),
            ]
        );
        let not_entries: Entries<Text> = scryer_codec::json::from_str("[1]").unwrap();
        assert!(not_entries.0.is_empty());
    }

    #[test]
    fn a_repeated_entry_keeps_its_first_place_and_last_value() {
        let entries: Entries<Text> =
            scryer_codec::json::from_str(r#"{"Tmdb":"1","tmdb":"2","Tmdb":"3"}"#).unwrap();
        assert_eq!(
            entries.0,
            vec![
                ("Tmdb".to_string(), Text(Some("3".into()))),
                ("tmdb".to_string(), Text(Some("2".into()))),
            ]
        );
        let mut json = String::from("{");
        for key in 0..40 {
            json.push_str(&format!("\"k{key}\":{key},"));
        }
        json.push_str("\"k3\":100,\"k30\":300}");
        let entries: Entries<Unsigned> = scryer_codec::json::from_str(&json).unwrap();
        assert_eq!(entries.0.len(), 40);
        assert_eq!(entries.0[3], ("k3".to_string(), Unsigned(Some(100))));
        assert_eq!(entries.0[30], ("k30".to_string(), Unsigned(Some(300))));
        assert_eq!(entries.0[39], ("k39".to_string(), Unsigned(Some(39))));
    }

    #[test]
    fn only_key_reads_one_key_and_keeps_its_last_value() {
        struct Wrapper(Option<Text>);
        impl<'de> Deserialize<'de> for Wrapper {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                only_key(deserializer, "Value").map(Wrapper)
            }
        }
        let wrapper: Wrapper =
            scryer_codec::json::from_str(r#"{"Value":"a","value":"b","Other":[1],"Value":"c"}"#)
                .unwrap();
        assert_eq!(wrapper.0, Some(Text(Some("c".into()))));
        let wrapper: Wrapper = scryer_codec::json::from_str(r#"{"value":"b"}"#).unwrap();
        assert_eq!(wrapper.0, None);
    }

    crate::lenient_object! {
        #[derive(Debug)]
        struct Exact (exact) {
            id: Scalar = "Id",
            count: IntegerOrString = "Count",
            size: UnsignedOrString = "size",
            items: Array<Object<Exact>> = "Items",
        }
    }

    crate::lenient_object! {
        struct Folded (folded) {
            id: Scalar = "Id",
            played: Flag = "Played",
        }
    }

    #[test]
    fn scalars_keep_whether_they_were_strings() {
        let exact: Exact = scryer_codec::json::from_str(r#"{"Id":" 7 "}"#).unwrap();
        assert_eq!(exact.id.as_str(), Some(" 7 "));
        assert_eq!(exact.id.as_text(), Some(" 7 "));
        let exact: Exact = scryer_codec::json::from_str(r#"{"Id":7}"#).unwrap();
        assert_eq!(exact.id.as_str(), None);
        assert_eq!(exact.id.as_text(), Some("7"));
        let exact: Exact = scryer_codec::json::from_str(r#"{"Id":true}"#).unwrap();
        assert_eq!(exact.id, Scalar::Other);
        let exact: Exact = scryer_codec::json::from_str("{}").unwrap();
        assert_eq!(exact.id, Scalar::Absent);
    }

    #[test]
    fn loose_integers_take_numbers_and_numeric_strings() {
        let count = |json: &str| {
            scryer_codec::json::from_str::<Exact>(json)
                .unwrap()
                .count
                .get()
        };
        assert_eq!(count(r#"{"Count":-4}"#), Some(-4));
        assert_eq!(count(r#"{"Count":" 12 "}"#), Some(12));
        assert_eq!(count(r#"{"Count":2.9}"#), Some(2));
        assert_eq!(count(r#"{"Count":18446744073709551615}"#), Some(i64::MAX));
        assert_eq!(count(r#"{"Count":"x"}"#), None);
        assert_eq!(count(r#"{"Count":false}"#), None);
        let size = |json: &str| scryer_codec::json::from_str::<Exact>(json).unwrap().size.get();
        assert_eq!(size(r#"{"size":3}"#), Some(3));
        assert_eq!(size(r#"{"size":"3"}"#), Some(3));
        assert_eq!(size(r#"{"size":-3}"#), None);
        assert_eq!(size(r#"{"size":3.0}"#), None);
    }

    #[test]
    fn an_array_tells_another_shape_from_absent() {
        let page: Exact = scryer_codec::json::from_str(r#"{"Items":[{"Id":"a"},5]}"#).unwrap();
        let items = page.items.into_items().unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].0.id.as_str(), Some("a"));
        let page: Exact = scryer_codec::json::from_str(r#"{"Items":{"Id":"a"}}"#).unwrap();
        assert!(matches!(page.items, Array::Other));
        let page: Exact = scryer_codec::json::from_str(r#"{"Items":null}"#).unwrap();
        assert!(matches!(page.items, Array::Other));
        let page: Exact = scryer_codec::json::from_str("{}").unwrap();
        assert!(matches!(page.items, Array::Absent));
    }

    #[test]
    fn an_exact_object_keeps_the_last_of_a_repeated_key() {
        let exact: Exact = scryer_codec::json::from_str(r#"{"Id":"a","id":"b","Id":"c"}"#).unwrap();
        assert_eq!(exact.id.as_str(), Some("c"));
    }

    #[test]
    fn a_folded_object_prefers_the_exact_key() {
        let folded: Folded =
            scryer_codec::json::from_str(r#"{"id":"a","ID":"b","played":true}"#).unwrap();
        assert_eq!(folded.id.exact(), None);
        assert_eq!(folded.id.get().and_then(Scalar::as_str), Some("a"));
        assert_eq!(folded.played.get().and_then(|flag| flag.get()), Some(true));
        let folded: Folded = scryer_codec::json::from_str(r#"{"id":"a","Id":"b"}"#).unwrap();
        assert_eq!(folded.id.get().and_then(Scalar::as_str), Some("b"));
        assert_eq!(folded.id.exact().and_then(Scalar::as_str), Some("b"));
    }
}
