//! Records read from an object one key at a time.
//!
//! A derived `Deserialize` refuses a repeated key and decodes every field
//! it declares strictly. Third-party bodies repeat keys and vary key case;
//! the readers here keep the last value of a repeated key, as a JSON tree
//! did, and skip keys they do not read without decoding them.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Deserialize, DeserializeSeed, Deserializer, IgnoredAny, MapAccess, Visitor};

/// A field of a [`lenient_object!`](crate::lenient_object) struct declared
/// `folded`: the value sent under the exact key, and the value sent under
/// the first key that differs only in ASCII case, kept apart so a reader can
/// take either.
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
/// unread. A repeated key keeps its last value; `None` when the key was not
/// sent. For a generic wrapper the [`lenient_object!`](crate::lenient_object)
/// macro cannot declare.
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

impl<'de> DeserializeSeed<'de> for KeyIs {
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

/// Which declared key an object key names, for
/// [`lenient_object!`](crate::lenient_object).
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

impl<'de> DeserializeSeed<'de> for KeySeed {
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
            .then(|| {
                self.names
                    .iter()
                    .find(|name| name.eq_ignore_ascii_case(key))
            })
            .flatten()
            .map(|name| KeyMatch { name, exact: false }))
    }
}

/// A present value, `null` included, read as `T`: for a record field that
/// must tell a `null` from a missing key. For
/// [`lenient_record!`](crate::lenient_record)'s `via`.
pub fn present<'de, A: MapAccess<'de>, T: Deserialize<'de>>(
    map: &mut A,
) -> Result<Option<T>, A::Error> {
    map.next_value::<T>().map(Some)
}

/// A present value as a tree, `null` included, for a record field whose
/// contents are kept as given. For
/// [`lenient_record!`](crate::lenient_record)'s `via`.
pub fn present_entry<'de, A: MapAccess<'de>>(
    map: &mut A,
) -> Result<Option<serde_json::Value>, A::Error> {
    map.next_value::<serde_json::Value>().map(Some)
}

/// Declares a struct decoded from a JSON object one key at a time, taking
/// only the declared keys and skipping the rest without decoding them.
///
/// `exact`: each field is `T` (`Default` when absent) and a repeated key
/// keeps its last value. `folded`: each field is a
/// [`Keyed<T>`](crate::json::lenient::Keyed) that also takes a key differing
/// only in ASCII case, for servers whose key casing varies.
///
/// ```
/// use scryer_codec::json::lenient::{Signed, Text};
///
/// scryer_codec::lenient_object! {
///     #[derive(Debug)]
///     pub struct Row (exact) {
///         pub id: Signed = "Id",
///         pub name: Text = "Name",
///     }
/// }
///
/// let row: Row = scryer_codec::json::from_str(r#"{"Id":1,"Id":2,"Other":[]}"#).unwrap();
/// assert_eq!(row.id.get(), Some(2));
/// assert_eq!(row.name.as_deref(), None);
/// ```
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
        $vis struct $name { $( $fvis $field: $crate::json::lenient::Keyed<$ty>, )* }

        $crate::lenient_object!(@impl folded, $name, true, { $( $field = $key, )* });
    };
    (@take exact, $object:ident . $field:ident, $map:ident, $exact:ident) => {
        $object.$field = $map.next_value()?;
    };
    (@take folded, $object:ident . $field:ident, $map:ident, $exact:ident) => {
        $object.$field.take(&mut $map, $exact)?;
    };
    (@impl $mode:ident, $name:ident, $fold:expr, { $( $field:ident = $key:literal, )* }) => {
        impl<'de> $crate::json::lenient::__serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
            where
                D: $crate::json::lenient::__serde::Deserializer<'de>,
            {
                use $crate::json::lenient::__serde::de::{IgnoredAny, MapAccess, Visitor};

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
                        let seed = $crate::json::lenient::KeySeed { names: NAMES, fold_case: $fold };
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

/// Implements `Deserialize` for a record with one lifetime, `'a`, for
/// strings borrowed from the input: missing keys keep their default,
/// unknown keys are skipped unread (or, with `rest => field`, kept as sent
/// in that [`Leftovers`](crate::json::lenient::Leftovers) field), and a
/// repeated key keeps its last value. The record derives `Default`. A field
/// written `via path` is read by `path(&mut map)`, such as
/// [`present`](crate::json::lenient::present).
///
/// ```
/// use scryer_codec::json::lenient::{Leftovers, Scalar};
///
/// #[derive(Debug, Default)]
/// struct Item<'a> {
///     id: Option<Scalar<'a>>,
///     rest: Leftovers<'a>,
/// }
///
/// scryer_codec::lenient_record!(Item { "id" => id } rest => rest);
///
/// let item: Item<'_> = scryer_codec::json::from_str(r#"{"id":1,"x":true}"#).unwrap();
/// assert_eq!(item.id, Some(Scalar::Int(1)));
/// assert_eq!(item.rest.len(), 1);
/// ```
#[macro_export]
macro_rules! lenient_record {
    (@read $map:ident) => {
        $map.next_value()?
    };
    (@read $map:ident $via:path) => {
        $via(&mut $map)?
    };
    (@unknown $map:ident $record:ident $key:ident) => {
        $map.next_value::<$crate::json::lenient::__serde::de::IgnoredAny>()?;
    };
    (@unknown $map:ident $record:ident $key:ident $rest:ident) => {
        $record.$rest.insert($key.0, $map.next_value()?);
    };
    ($name:ident { $($key:literal => $field:ident $(via $via:path)?),* $(,)? } $(rest => $rest:ident)?) => {
        impl<'de: 'a, 'a> $crate::json::lenient::__serde::Deserialize<'de> for $name<'a> {
            fn deserialize<D: $crate::json::lenient::__serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::core::result::Result<Self, D::Error> {
                struct RecordVisitor<'a>(::core::marker::PhantomData<$name<'a>>);

                impl<'de: 'a, 'a> $crate::json::lenient::__serde::de::Visitor<'de> for RecordVisitor<'a> {
                    type Value = $name<'a>;

                    fn expecting(
                        &self,
                        formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        formatter.write_str(concat!("a ", stringify!($name), " object"))
                    }

                    fn visit_map<A: $crate::json::lenient::__serde::de::MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> ::core::result::Result<Self::Value, A::Error> {
                        let mut record = <$name<'a> as ::core::default::Default>::default();
                        while let Some(key) = map.next_key::<$crate::json::lenient::Str<'a>>()? {
                            match key.0.as_ref() {
                                $($key => record.$field = $crate::lenient_record!(@read map $($via)?),)*
                                _ => {
                                    $crate::lenient_record!(@unknown map record key $($rest)?);
                                }
                            }
                        }
                        Ok(record)
                    }
                }

                deserializer.deserialize_map(RecordVisitor(::core::marker::PhantomData))
            }
        }
    };
}
