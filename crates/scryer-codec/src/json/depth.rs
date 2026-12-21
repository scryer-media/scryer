//! Nesting-depth bound enforced during the one decode pass.
//!
//! [`Guarded`] wraps any `serde::Deserializer` and every visitor, seed,
//! sequence, map and enum access it hands out. Each time the parser hands a
//! visitor an array or object (`visit_seq` / `visit_map`), the shared
//! [`Depth`] counter goes up for as long as that container is being read. One
//! level past the limit fails with a `custom` error and marks the counter, so
//! the caller reports [`JsonErrorKind::TooDeep`](super::JsonErrorKind::TooDeep)
//! from the mark, never from message text.
//!
//! The parser recurses only for values the target type decodes, which all pass
//! through the guard, so the decoder's stack depth is bounded by the limit.
//! Values the target skips (`IgnoredAny`, unknown fields) are skipped by the
//! parser's iterative skipper, which keeps its stack in a heap vector bounded
//! by the input size, and are not counted.

use std::cell::Cell;
use std::fmt;

use serde::de::{
    self, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor,
};

/// Shared depth counter for one decode.
pub(crate) struct Depth {
    limit: usize,
    current: Cell<usize>,
    exceeded: Cell<bool>,
}

impl Depth {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            limit,
            current: Cell::new(0),
            exceeded: Cell::new(false),
        }
    }

    pub(crate) fn limit(&self) -> usize {
        self.limit
    }

    /// Whether any container went past the limit during this decode.
    pub(crate) fn exceeded(&self) -> bool {
        self.exceeded.get()
    }

    fn enter<E: de::Error>(&self) -> Result<Level<'_>, E> {
        let next = self.current.get() + 1;
        if next > self.limit {
            self.exceeded.set(true);
            return Err(E::custom(format_args!(
                "arrays and objects nest deeper than {} levels",
                self.limit
            )));
        }
        self.current.set(next);
        Ok(Level(self))
    }
}

/// One open container. Dropping it closes the level, on success and on error.
struct Level<'s>(&'s Depth);

impl Drop for Level<'_> {
    fn drop(&mut self) {
        let depth = self.0;
        depth.current.set(depth.current.get().saturating_sub(1));
    }
}

/// A deserializer whose containers are depth-counted.
pub(crate) struct Guarded<'s, D> {
    inner: D,
    depth: &'s Depth,
}

impl<'s, D> Guarded<'s, D> {
    pub(crate) fn new(inner: D, depth: &'s Depth) -> Self {
        Self { inner, depth }
    }
}

struct GuardedVisitor<'s, V> {
    inner: V,
    depth: &'s Depth,
}

struct GuardedSeed<'s, S> {
    inner: S,
    depth: &'s Depth,
}

struct GuardedSeq<'s, A> {
    inner: A,
    depth: &'s Depth,
}

struct GuardedMap<'s, A> {
    inner: A,
    depth: &'s Depth,
}

struct GuardedEnum<'s, A> {
    inner: A,
    depth: &'s Depth,
}

struct GuardedVariant<'s, A> {
    inner: A,
    depth: &'s Depth,
}

macro_rules! forward_deserialize {
    ($($method:ident),* $(,)?) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
                self.inner.$method(GuardedVisitor { inner: visitor, depth: self.depth })
            }
        )*
    };
}

impl<'de, 's, D: Deserializer<'de>> Deserializer<'de> for Guarded<'s, D> {
    type Error = D::Error;

    forward_deserialize!(
        deserialize_any,
        deserialize_bool,
        deserialize_i8,
        deserialize_i16,
        deserialize_i32,
        deserialize_i64,
        deserialize_i128,
        deserialize_u8,
        deserialize_u16,
        deserialize_u32,
        deserialize_u64,
        deserialize_u128,
        deserialize_f32,
        deserialize_f64,
        deserialize_char,
        deserialize_str,
        deserialize_string,
        deserialize_bytes,
        deserialize_byte_buf,
        deserialize_option,
        deserialize_unit,
        deserialize_seq,
        deserialize_map,
        deserialize_identifier,
        deserialize_ignored_any,
    );

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_unit_struct(
            name,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_newtype_struct(
            name,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_tuple(
            len,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_tuple_struct(
            name,
            len,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_struct(
            name,
            fields,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.inner.deserialize_enum(
            name,
            variants,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }

    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }
}

macro_rules! forward_visit {
    ($($method:ident: $ty:ty),* $(,)?) => {
        $(
            fn $method<E: de::Error>(self, value: $ty) -> Result<V::Value, E> {
                self.inner.$method(value)
            }
        )*
    };
}

impl<'de, 's, V: Visitor<'de>> Visitor<'de> for GuardedVisitor<'s, V> {
    type Value = V::Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.expecting(formatter)
    }

    forward_visit!(
        visit_bool: bool,
        visit_i8: i8,
        visit_i16: i16,
        visit_i32: i32,
        visit_i64: i64,
        visit_i128: i128,
        visit_u8: u8,
        visit_u16: u16,
        visit_u32: u32,
        visit_u64: u64,
        visit_u128: u128,
        visit_f32: f32,
        visit_f64: f64,
        visit_char: char,
        visit_str: &str,
        visit_borrowed_str: &'de str,
        visit_string: String,
        visit_bytes: &[u8],
        visit_borrowed_bytes: &'de [u8],
        visit_byte_buf: Vec<u8>,
    );

    fn visit_none<E: de::Error>(self) -> Result<V::Value, E> {
        self.inner.visit_none()
    }

    fn visit_unit<E: de::Error>(self) -> Result<V::Value, E> {
        self.inner.visit_unit()
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<V::Value, D::Error> {
        self.inner.visit_some(Guarded {
            inner: deserializer,
            depth: self.depth,
        })
    }

    fn visit_newtype_struct<D: Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<V::Value, D::Error> {
        self.inner.visit_newtype_struct(Guarded {
            inner: deserializer,
            depth: self.depth,
        })
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<V::Value, A::Error> {
        let _level = self.depth.enter::<A::Error>()?;
        self.inner.visit_seq(GuardedSeq {
            inner: seq,
            depth: self.depth,
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<V::Value, A::Error> {
        let _level = self.depth.enter::<A::Error>()?;
        self.inner.visit_map(GuardedMap {
            inner: map,
            depth: self.depth,
        })
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<V::Value, A::Error> {
        self.inner.visit_enum(GuardedEnum {
            inner: data,
            depth: self.depth,
        })
    }
}

impl<'de, 's, S: DeserializeSeed<'de>> DeserializeSeed<'de> for GuardedSeed<'s, S> {
    type Value = S::Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<S::Value, D::Error> {
        self.inner.deserialize(Guarded {
            inner: deserializer,
            depth: self.depth,
        })
    }
}

impl<'de, 's, A: SeqAccess<'de>> SeqAccess<'de> for GuardedSeq<'s, A> {
    type Error = A::Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, A::Error> {
        self.inner.next_element_seed(GuardedSeed {
            inner: seed,
            depth: self.depth,
        })
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

impl<'de, 's, A: MapAccess<'de>> MapAccess<'de> for GuardedMap<'s, A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        self.inner.next_key_seed(GuardedSeed {
            inner: seed,
            depth: self.depth,
        })
    }

    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, A::Error> {
        self.inner.next_value_seed(GuardedSeed {
            inner: seed,
            depth: self.depth,
        })
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

impl<'de, 's, A: EnumAccess<'de>> EnumAccess<'de> for GuardedEnum<'s, A> {
    type Error = A::Error;
    type Variant = GuardedVariant<'s, A::Variant>;

    fn variant_seed<T: DeserializeSeed<'de>>(
        self,
        seed: T,
    ) -> Result<(T::Value, Self::Variant), A::Error> {
        let depth = self.depth;
        let (value, variant) = self
            .inner
            .variant_seed(GuardedSeed { inner: seed, depth })?;
        Ok((
            value,
            GuardedVariant {
                inner: variant,
                depth,
            },
        ))
    }
}

impl<'de, 's, A: VariantAccess<'de>> VariantAccess<'de> for GuardedVariant<'s, A> {
    type Error = A::Error;

    fn unit_variant(self) -> Result<(), A::Error> {
        self.inner.unit_variant()
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, A::Error> {
        self.inner.newtype_variant_seed(GuardedSeed {
            inner: seed,
            depth: self.depth,
        })
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, A::Error> {
        self.inner.tuple_variant(
            len,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, A::Error> {
        self.inner.struct_variant(
            fields,
            GuardedVisitor {
                inner: visitor,
                depth: self.depth,
            },
        )
    }
}
