//! Nesting-depth and item-count bounds enforced during the one decode pass.
//!
//! [`Guarded`] wraps any `serde::Deserializer` and every visitor, seed,
//! sequence, map and enum access it hands out. Each time the parser hands a
//! visitor an array or object (`visit_seq` / `visit_map`), the shared
//! [`Budget`] depth counter goes up for as long as that container is being
//! read; so does the object around an externally tagged enum variant that
//! carries content, while that content is read. Each element the target reads from an array (`next_element_seed`)
//! and each member it reads from an object (`next_key_seed`) counts one item
//! against that container and one against the document. One past any bound
//! fails with a `custom` error and records which bound it was, so the caller
//! reports [`JsonErrorKind::TooDeep`](super::JsonErrorKind::TooDeep) or
//! [`JsonErrorKind::TooMany`](super::JsonErrorKind::TooMany) from the record,
//! never from message text.
//!
//! Serde drives the visit, so an item is counted once the target has read
//! it: the item past a bound is decoded, then refused. At most one item past
//! each bound is ever held.
//!
//! The parser recurses only for values the target type decodes, which all pass
//! through the guard, so the decoder's stack depth is bounded by the limit.
//! Values the target skips (`IgnoredAny`, unknown fields) are skipped by the
//! parser's iterative skipper, which keeps its stack in a heap vector bounded
//! by the input size. They are neither depth- nor item-counted: nothing is
//! built from them, and [`Limits::max_bytes`](super::Limits::max_bytes)
//! bounds the work.
//!
//! Target types see [`Fault`] as their error type, so what they raise is
//! taken as serde's typed calls say it rather than read from a parser's
//! sentence.

use std::cell::Cell;
use std::fmt;

use super::error::{CountLimit, JsonError};
use super::fault::{Fault, Relay};

use serde::de::{
    self, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor,
};

/// Which bound a guarded decode went past.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exceeded {
    Depth,
    Items(CountLimit),
}

/// Shared depth and item counters for one decode.
pub(crate) struct Budget {
    max_depth: usize,
    max_items: usize,
    max_nodes: usize,
    current: Cell<usize>,
    nodes: Cell<usize>,
    exceeded: Cell<Option<Exceeded>>,
    relay: Relay,
}

impl Budget {
    /// Counters for a decode whose outermost value sits at nesting level
    /// `level` (0 for a whole document).
    pub(crate) fn new(max_depth: usize, max_items: usize, max_nodes: usize, level: usize) -> Self {
        Self {
            max_depth,
            max_items,
            max_nodes,
            current: Cell::new(level),
            nodes: Cell::new(0),
            exceeded: Cell::new(None),
            relay: Relay::default(),
        }
    }

    /// The bound this decode went past, as the codec's error, with the
    /// parser's position when it gave one.
    pub(crate) fn refusal(
        &self,
        line: Option<usize>,
        column: Option<usize>,
        offset: Option<usize>,
    ) -> Option<JsonError> {
        let error = match self.exceeded.get()? {
            Exceeded::Depth => JsonError::too_deep(self.max_depth, line, column),
            Exceeded::Items(CountLimit::PerContainer) => {
                JsonError::too_many(self.max_items, CountLimit::PerContainer, line, column)
            }
            Exceeded::Items(CountLimit::Total) => {
                JsonError::too_many(self.max_nodes, CountLimit::Total, line, column)
            }
        };
        Some(error.with_offset(offset))
    }

    fn enter<E: de::Error>(&self) -> Result<Level<'_>, E> {
        let next = self.current.get() + 1;
        if next > self.max_depth {
            self.exceeded.set(Some(Exceeded::Depth));
            return Err(E::custom(format_args!(
                "arrays and objects nest deeper than {} levels",
                self.max_depth
            )));
        }
        self.current.set(next);
        Ok(Level(self))
    }

    /// [`Budget::count`] for an item the codec reads itself rather than
    /// through a visitor, reported as the codec's error.
    pub(crate) fn count_item(&self, held: usize) -> Result<(), JsonError> {
        match self.count::<serde::de::value::Error>(held) {
            Ok(()) => Ok(()),
            Err(_) => Err(self.refusal(None, None, None).unwrap_or_else(|| {
                JsonError::too_many(self.max_items, CountLimit::PerContainer, None, None)
            })),
        }
    }

    pub(crate) fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// Count one item read from a container that has now yielded `held`
    /// items, `held` included.
    pub(crate) fn count<E: de::Error>(&self, held: usize) -> Result<(), E> {
        if held > self.max_items {
            self.exceeded
                .set(Some(Exceeded::Items(CountLimit::PerContainer)));
            return Err(E::custom(format_args!(
                "an array or object holds more than {} items",
                self.max_items
            )));
        }
        let nodes = self.nodes.get().saturating_add(1);
        if nodes > self.max_nodes {
            self.exceeded.set(Some(Exceeded::Items(CountLimit::Total)));
            return Err(E::custom(format_args!(
                "the document holds more than {} items",
                self.max_nodes
            )));
        }
        self.nodes.set(nodes);
        Ok(())
    }
}

/// One open container. Dropping it closes the level, on success and on error.
struct Level<'s>(&'s Budget);

impl Drop for Level<'_> {
    fn drop(&mut self) {
        let depth = self.0;
        depth.current.set(depth.current.get().saturating_sub(1));
    }
}

/// A deserializer whose containers are depth-counted.
pub(crate) struct Guarded<'s, D> {
    inner: D,
    depth: &'s Budget,
}

impl<'s, D> Guarded<'s, D> {
    pub(crate) fn new(inner: D, depth: &'s Budget) -> Self {
        Self { inner, depth }
    }
}

struct GuardedVisitor<'s, V> {
    inner: V,
    depth: &'s Budget,
}

struct GuardedSeed<'s, S> {
    inner: S,
    depth: &'s Budget,
}

struct GuardedSeq<'s, A> {
    inner: A,
    depth: &'s Budget,
    held: usize,
}

struct GuardedMap<'s, A> {
    inner: A,
    depth: &'s Budget,
    held: usize,
}

struct GuardedEnum<'s, A> {
    inner: A,
    depth: &'s Budget,
}

struct GuardedVariant<'s, A> {
    inner: A,
    depth: &'s Budget,
}

macro_rules! forward_deserialize {
    ($($method:ident),* $(,)?) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
                self.inner
                    .$method(GuardedVisitor { inner: visitor, depth: self.depth })
                    .map_err(|error| self.depth.relay.lift(error))
            }
        )*
    };
}

impl<'de, 's, D: Deserializer<'de>> Deserializer<'de> for Guarded<'s, D> {
    type Error = Fault<D::Error>;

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
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_unit_struct(
                name,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_newtype_struct(
                name,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_tuple(
                len,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_tuple_struct(
                name,
                len,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_struct(
                name,
                fields,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_enum(
                name,
                variants,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }
}

macro_rules! forward_visit {
    ($($method:ident: $ty:ty),* $(,)?) => {
        $(
            fn $method<E: de::Error>(self, value: $ty) -> Result<V::Value, E> {
                self.inner
                    .$method(value)
                    .map_err(|fault| self.depth.relay.lower(fault))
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
        self.inner
            .visit_none()
            .map_err(|fault| self.depth.relay.lower(fault))
    }

    fn visit_unit<E: de::Error>(self) -> Result<V::Value, E> {
        self.inner
            .visit_unit()
            .map_err(|fault| self.depth.relay.lower(fault))
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<V::Value, D::Error> {
        self.inner
            .visit_some(Guarded {
                inner: deserializer,
                depth: self.depth,
            })
            .map_err(|fault| self.depth.relay.lower(fault))
    }

    fn visit_newtype_struct<D: Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<V::Value, D::Error> {
        self.inner
            .visit_newtype_struct(Guarded {
                inner: deserializer,
                depth: self.depth,
            })
            .map_err(|fault| self.depth.relay.lower(fault))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<V::Value, A::Error> {
        let _level = self.depth.enter::<A::Error>()?;
        self.inner
            .visit_seq(GuardedSeq {
                inner: seq,
                depth: self.depth,
                held: 0,
            })
            .map_err(|fault| self.depth.relay.lower(fault))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<V::Value, A::Error> {
        let _level = self.depth.enter::<A::Error>()?;
        self.inner
            .visit_map(GuardedMap {
                inner: map,
                depth: self.depth,
                held: 0,
            })
            .map_err(|fault| self.depth.relay.lower(fault))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<V::Value, A::Error> {
        self.inner
            .visit_enum(GuardedEnum {
                inner: data,
                depth: self.depth,
            })
            .map_err(|fault| self.depth.relay.lower(fault))
    }
}

impl<'de, 's, S: DeserializeSeed<'de>> DeserializeSeed<'de> for GuardedSeed<'s, S> {
    type Value = S::Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<S::Value, D::Error> {
        self.inner
            .deserialize(Guarded {
                inner: deserializer,
                depth: self.depth,
            })
            .map_err(|fault| self.depth.relay.lower(fault))
    }
}

impl<'de, 's, A: SeqAccess<'de>> SeqAccess<'de> for GuardedSeq<'s, A> {
    type Error = Fault<A::Error>;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Self::Error> {
        let element = self
            .inner
            .next_element_seed(GuardedSeed {
                inner: seed,
                depth: self.depth,
            })
            .map_err(|error| self.depth.relay.lift(error))?;
        if element.is_some() {
            self.held = self.held.saturating_add(1);
            self.depth.count::<Self::Error>(self.held)?;
        }
        Ok(element)
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

impl<'de, 's, A: MapAccess<'de>> MapAccess<'de> for GuardedMap<'s, A> {
    type Error = Fault<A::Error>;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        let key = self
            .inner
            .next_key_seed(GuardedSeed {
                inner: seed,
                depth: self.depth,
            })
            .map_err(|error| self.depth.relay.lift(error))?;
        if key.is_some() {
            self.held = self.held.saturating_add(1);
            self.depth.count::<Self::Error>(self.held)?;
        }
        Ok(key)
    }

    fn next_value_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<T::Value, Self::Error> {
        self.inner
            .next_value_seed(GuardedSeed {
                inner: seed,
                depth: self.depth,
            })
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

impl<'de, 's, A: EnumAccess<'de>> EnumAccess<'de> for GuardedEnum<'s, A> {
    type Error = Fault<A::Error>;
    type Variant = GuardedVariant<'s, A::Variant>;

    fn variant_seed<T: DeserializeSeed<'de>>(
        self,
        seed: T,
    ) -> Result<(T::Value, Self::Variant), Self::Error> {
        let depth = self.depth;
        let (value, variant) = self
            .inner
            .variant_seed(GuardedSeed { inner: seed, depth })
            .map_err(|error| depth.relay.lift(error))?;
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
    type Error = Fault<A::Error>;

    fn unit_variant(self) -> Result<(), Self::Error> {
        self.inner
            .unit_variant()
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(
        self,
        seed: T,
    ) -> Result<T::Value, Self::Error> {
        // A variant with content is the object `{"Variant": content}`: one
        // level, open while the content is read. A unit variant is a string.
        let _level = self.depth.enter::<Self::Error>()?;
        self.inner
            .newtype_variant_seed(GuardedSeed {
                inner: seed,
                depth: self.depth,
            })
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn tuple_variant<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        let _level = self.depth.enter::<Self::Error>()?;
        self.inner
            .tuple_variant(
                len,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        let _level = self.depth.enter::<Self::Error>()?;
        self.inner
            .struct_variant(
                fields,
                GuardedVisitor {
                    inner: visitor,
                    depth: self.depth,
                },
            )
            .map_err(|error| self.depth.relay.lift(error))
    }
}
