//! Containers that read an array or object of the wrong shape without
//! failing the record, and values kept as sent.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

use super::scalar::{Scalar, ScalarVisitor, Str, drain_map, drain_seq};
use crate::json::JsonError;

/// Answers every scalar the visitor does not take with `$out`.
macro_rules! other_scalars {
    ($out:expr) => {
        fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok($out)
        }

        fn visit_some<D: Deserializer<'de>>(
            self,
            deserializer: D,
        ) -> Result<Self::Value, D::Error> {
            deserializer.deserialize_any(self)
        }
    };
}

/// A JSON object decoded as `T`; any other value reads as `T::default()`.
/// `T`'s own fields should be lenient so a mistyped field does not fail the
/// object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object<T>(pub T);

impl<T> Object<T> {
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<'de, T: Deserialize<'de> + Default> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer
            .deserialize_any(OptionalObjectVisitor(PhantomData))
            .map(|object: OptionalObject<T>| Object(object.0.unwrap_or_default()))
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
        deserializer.deserialize_any(OptionalObjectVisitor(PhantomData))
    }
}

struct OptionalObjectVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for OptionalObjectVisitor<T> {
    type Value = OptionalObject<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any JSON value")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        T::deserialize(de::value::MapAccessDeserializer::new(map))
            .map(|value| OptionalObject(Some(value)))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
        drain_seq(seq)?;
        Ok(OptionalObject(None))
    }

    other_scalars!(OptionalObject(None));
}

/// A JSON array of `T`, kept apart from a field not sent and from a value of
/// any other shape, for a field whose wrong shape the caller reports rather
/// than reads as empty. Each element is decoded as `T`, so `T` should itself
/// be lenient (an [`Object`], say) when an element of another shape must not
/// fail the list.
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

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                // Grows with the elements sent, never from a size hint; the
                // codec's item limits bound it.
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<T>()? {
                    items.push(item);
                }
                Ok(Array::Items(items))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                drain_map(map)?;
                Ok(Array::Other)
            }

            other_scalars!(Array::Other);
        }

        deserializer.deserialize_any(ArrayVisitor(PhantomData))
    }
}

/// A JSON array of `T`; any other value reads as no items.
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
        Array::<T>::deserialize(deserializer)
            .map(|array| List(array.into_items().unwrap_or_default()))
    }
}

/// A JSON object's entries in the order sent, each value decoded as `V`;
/// any other value reads as no entries. A key sent twice keeps the place it
/// was first sent at and the value sent last, as a `serde_json::Map` with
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

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                // Grows with the entries sent. Small objects find a repeated
                // key by a scan; past `SCAN_LIMIT` entries an index of
                // positions takes over, so a large object stays linear.
                const SCAN_LIMIT: usize = 16;
                let mut entries: Vec<(String, V)> = Vec::new();
                let mut index: Option<HashMap<String, usize>> = None;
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

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(Entries::default())
            }

            other_scalars!(Entries::default());
        }

        deserializer.deserialize_any(EntriesVisitor(PhantomData))
    }
}

/// An object's top-level members, each read as a [`Scalar`]: for a small
/// settings or config document read field by field.
///
/// Any well-formed JSON decodes: a value that is not an object is
/// [`Fields::NotObject`], so the caller decides what that means without
/// telling shapes apart from error kinds. The last value of a repeated key
/// wins. Keys and strings borrow from the input; nested arrays and objects
/// are skipped and read as [`Scalar::Composite`]. The map holds one entry
/// per distinct key sent, bounded by the codec's item limits.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Fields<'a> {
    Object(HashMap<Cow<'a, str>, Scalar<'a>>),
    #[default]
    NotObject,
}

impl<'a> Fields<'a> {
    /// Decode `text` with the codec's default limits.
    pub fn parse(text: &'a str) -> Result<Self, JsonError> {
        crate::json::from_str(text)
    }

    pub fn get(&self, key: &str) -> Option<&Scalar<'a>> {
        match self {
            Self::Object(fields) => fields.get(key),
            Self::NotObject => None,
        }
    }

    /// The member's text, when it is a JSON string.
    pub fn str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Scalar::as_str)
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for Fields<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FieldsVisitor<'a>(PhantomData<Fields<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for FieldsVisitor<'a> {
            type Value = Fields<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut fields = HashMap::new();
                while let Some(Str(key)) = map.next_key::<Str<'a>>()? {
                    let value = map.next_value::<Scalar<'a>>()?;
                    fields.insert(key, value);
                }
                Ok(Fields::Object(fields))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(Fields::NotObject)
            }

            other_scalars!(Fields::NotObject);
        }

        deserializer.deserialize_any(FieldsVisitor(PhantomData))
    }
}

/// [`Scalar::Composite`], for [`Sent::scalar`] on a kept array or object.
static COMPOSITE: Scalar<'static> = Scalar::Composite;

/// One JSON value kept as sent. Scalars stay typed and borrowed; only an
/// array or object is held as a tree. Equality is the equality of the values
/// as sent: object key order does not matter, and a number equals only the
/// same number.
#[derive(Clone, Debug, PartialEq)]
pub enum Sent<'a> {
    Null,
    /// Never [`Scalar::Null`] or [`Scalar::Composite`].
    Scalar(Scalar<'a>),
    /// An array or object.
    Tree(Box<serde_json::Value>),
}

impl<'a> Sent<'a> {
    /// The value as a scalar: `None` for `null`, [`Scalar::Composite`] for
    /// an array or object.
    pub fn scalar(&self) -> Option<&Scalar<'a>> {
        match self {
            Self::Null => None,
            Self::Scalar(scalar) => Some(scalar),
            Self::Tree(_) => Some(&COMPOSITE),
        }
    }

    pub fn into_owned(self) -> Sent<'static> {
        match self {
            Self::Null => Sent::Null,
            Self::Scalar(scalar) => Sent::Scalar(scalar.into_owned()),
            Self::Tree(tree) => Sent::Tree(tree),
        }
    }
}

/// A field kept as sent: `None` when the key is missing, [`Sent::Null`] for
/// an explicit `null`. Read it with [`present`](super::present).
pub type SentField<'a> = Option<Sent<'a>>;

/// A kept field read as a scalar, as [`Sent::scalar`] reads it.
pub fn sent_scalar<'r, 'a>(field: &'r SentField<'a>) -> Option<&'r Scalar<'a>> {
    field.as_ref()?.scalar()
}

/// A kept field no longer borrowed from the input.
pub fn sent_owned(field: SentField<'_>) -> SentField<'static> {
    field.map(Sent::into_owned)
}

impl<'de: 'a, 'a> Deserialize<'de> for Sent<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(SentVisitor(PhantomData))
    }
}

struct SentVisitor<'a>(PhantomData<Sent<'a>>);

impl<'a> SentVisitor<'a> {
    fn scalar<E: de::Error>(result: Result<Scalar<'a>, E>) -> Result<Sent<'a>, E> {
        result.map(Sent::Scalar)
    }

    fn scalars() -> ScalarVisitor<'a> {
        ScalarVisitor(PhantomData)
    }
}

impl<'de: 'a, 'a> Visitor<'de> for SentVisitor<'a> {
    type Value = Sent<'a>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any JSON value")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
        Self::scalar(Self::scalars().visit_bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
        Self::scalar(Self::scalars().visit_i64(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
        Self::scalar(Self::scalars().visit_u64(value))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
        Self::scalar(Self::scalars().visit_f64(value))
    }

    fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
        Self::scalar(Self::scalars().visit_borrowed_str(value))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        Self::scalar(Self::scalars().visit_str(value))
    }

    fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
        Self::scalar(Self::scalars().visit_string(value))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(Sent::Null)
    }

    fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(Sent::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_any(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
        serde_json::Value::deserialize(de::value::SeqAccessDeserializer::new(seq))
            .map(|tree| Sent::Tree(Box::new(tree)))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        serde_json::Value::deserialize(de::value::MapAccessDeserializer::new(map))
            .map(|tree| Sent::Tree(Box::new(tree)))
    }
}

/// The keys of an object that its typed record does not read, kept as sent
/// so the record still compares as the object does. Empty, with nothing
/// allocated, for an object holding only the keys the record reads. A
/// repeated key keeps its last value. Equal when the same keys hold equal
/// values, in any order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Leftovers<'a>(BTreeMap<Cow<'a, str>, Sent<'a>>);

impl<'a> Leftovers<'a> {
    pub fn insert(&mut self, key: Cow<'a, str>, value: Sent<'a>) {
        self.0.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&Sent<'a>> {
        self.0.get(key)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The kept keys and values, ordered by key.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Sent<'a>)> {
        self.0.iter().map(|(key, value)| (key.as_ref(), value))
    }

    pub fn into_owned(self) -> Leftovers<'static> {
        Leftovers(
            self.0
                .into_iter()
                .map(|(key, value)| (Cow::Owned(key.into_owned()), value.into_owned()))
                .collect(),
        )
    }
}

/// An object decoded as `T`, or any other value kept as sent.
#[derive(Clone, Debug, PartialEq)]
pub enum Shaped<'a, T> {
    Object(T),
    /// Never an object.
    Other(Sent<'a>),
}

impl<'a, T> Shaped<'a, T> {
    pub fn object(&self) -> Option<&T> {
        match self {
            Self::Object(object) => Some(object),
            Self::Other(_) => None,
        }
    }

    pub fn into_owned<U>(self, object: impl FnOnce(T) -> U) -> Shaped<'static, U> {
        match self {
            Self::Object(value) => Shaped::Object(object(value)),
            Self::Other(sent) => Shaped::Other(sent.into_owned()),
        }
    }
}

impl<'de: 'a, 'a, T: Deserialize<'de>> Deserialize<'de> for Shaped<'a, T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ShapedVisitor<'a, T>(PhantomData<Shaped<'a, T>>);

        impl<'de: 'a, 'a, T: Deserialize<'de>> Visitor<'de> for ShapedVisitor<'a, T> {
            type Value = Shaped<'a, T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map)).map(Shaped::Object)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                SentVisitor(PhantomData).visit_seq(seq).map(Shaped::Other)
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
                SentVisitor(PhantomData)
                    .visit_bool(value)
                    .map(Shaped::Other)
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                SentVisitor(PhantomData).visit_i64(value).map(Shaped::Other)
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                SentVisitor(PhantomData).visit_u64(value).map(Shaped::Other)
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
                SentVisitor(PhantomData).visit_f64(value).map(Shaped::Other)
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                SentVisitor(PhantomData)
                    .visit_borrowed_str(value)
                    .map(Shaped::Other)
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                SentVisitor(PhantomData).visit_str(value).map(Shaped::Other)
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                SentVisitor(PhantomData)
                    .visit_string(value)
                    .map(Shaped::Other)
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(Shaped::Other(Sent::Null))
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(Shaped::Other(Sent::Null))
            }
        }

        deserializer.deserialize_any(ShapedVisitor(PhantomData))
    }
}
