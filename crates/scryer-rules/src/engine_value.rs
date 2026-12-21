//! A `serde` serializer whose output is the engine's own value type.
//!
//! The engine accepts input only through `serde` deserialization and has no
//! serializer of its own. Engine inputs used to be built as a
//! `serde_json::Value` and then converted, which built every input twice.
//! [`to_engine_value`] builds the engine value in one pass and gives, value
//! for value, what that conversion gave from `serde_json::to_value`'s output:
//!
//! - integers are unsigned when zero or above and signed when negative;
//!   128-bit integers outside the 64-bit ranges are refused;
//! - an `f32` is widened exactly to `f64`; a non-finite float becomes null;
//! - `None`, unit and unit structs are null; `Some` and newtype structs are
//!   their content;
//! - a unit variant is its name; newtype, tuple and struct variants are a
//!   one-key object holding their content;
//! - bytes are an array of numbers;
//! - map keys are strings: integer, boolean and finite float keys are
//!   written as `serde_json` writes them, other keys are refused;
//! - a repeated map key keeps its last value;
//! - an object whose first key is `serde_json`'s number token and whose value
//!   is text becomes that number.
//!
//! When that number text does not parse, the engine's own conversion reads
//! the whole input as undefined instead of failing. [`to_engine_value`]
//! reports that case as `None`; `runtime::engine_input` then builds the
//! input through that conversion.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Display;

use regorus::Value;
use serde::Serialize;
use serde::ser::{self, Error as _, Impossible};

type Error = serde_json::Error;

/// The key `serde_json` uses to carry a number as text inside an object.
const NUMBER_TOKEN: &str = "$serde_json::private::Number";

/// `value` as the engine reads it; `None` when it holds a number-token object
/// whose text is not a number.
pub(crate) fn to_engine_value<T: Serialize + ?Sized>(value: &T) -> Result<Option<Value>, Error> {
    let undefined = Cell::new(false);
    let value = value.serialize(EngineValueSerializer {
        undefined: &undefined,
    })?;
    Ok((!undefined.get()).then_some(value))
}

#[derive(Clone, Copy)]
struct EngineValueSerializer<'a> {
    /// Set when a number-token object's text is not a number.
    undefined: &'a Cell<bool>,
}

/// A signed integer as the engine reads it from a JSON number.
fn signed(value: i64) -> Value {
    match u64::try_from(value) {
        Ok(unsigned) => Value::from(unsigned),
        Err(_) => Value::from(value),
    }
}

fn number_out_of_range() -> Error {
    Error::custom("number out of range")
}

impl<'a> ser::Serializer for EngineValueSerializer<'a> {
    type Ok = Value;
    type Error = Error;

    type SerializeSeq = ArrayBuilder<'a>;
    type SerializeTuple = ArrayBuilder<'a>;
    type SerializeTupleStruct = ArrayBuilder<'a>;
    type SerializeTupleVariant = VariantArrayBuilder<'a>;
    type SerializeMap = ObjectBuilder<'a>;
    type SerializeStruct = ObjectBuilder<'a>;
    type SerializeStructVariant = VariantObjectBuilder<'a>;

    fn serialize_bool(self, value: bool) -> Result<Value, Error> {
        Ok(Value::Bool(value))
    }

    fn serialize_i8(self, value: i8) -> Result<Value, Error> {
        Ok(signed(i64::from(value)))
    }

    fn serialize_i16(self, value: i16) -> Result<Value, Error> {
        Ok(signed(i64::from(value)))
    }

    fn serialize_i32(self, value: i32) -> Result<Value, Error> {
        Ok(signed(i64::from(value)))
    }

    fn serialize_i64(self, value: i64) -> Result<Value, Error> {
        Ok(signed(value))
    }

    fn serialize_i128(self, value: i128) -> Result<Value, Error> {
        if let Ok(unsigned) = u64::try_from(value) {
            Ok(Value::from(unsigned))
        } else if let Ok(signed) = i64::try_from(value) {
            Ok(Value::from(signed))
        } else {
            Err(number_out_of_range())
        }
    }

    fn serialize_u8(self, value: u8) -> Result<Value, Error> {
        Ok(Value::from(u64::from(value)))
    }

    fn serialize_u16(self, value: u16) -> Result<Value, Error> {
        Ok(Value::from(u64::from(value)))
    }

    fn serialize_u32(self, value: u32) -> Result<Value, Error> {
        Ok(Value::from(u64::from(value)))
    }

    fn serialize_u64(self, value: u64) -> Result<Value, Error> {
        Ok(Value::from(value))
    }

    fn serialize_u128(self, value: u128) -> Result<Value, Error> {
        u64::try_from(value)
            .map(Value::from)
            .map_err(|_| number_out_of_range())
    }

    fn serialize_f32(self, value: f32) -> Result<Value, Error> {
        // Exact widening; a non-finite value becomes null.
        Ok(Value::from(f64::from(value)))
    }

    fn serialize_f64(self, value: f64) -> Result<Value, Error> {
        // A non-finite value becomes null.
        Ok(Value::from(value))
    }

    fn serialize_char(self, value: char) -> Result<Value, Error> {
        Ok(Value::from(String::from(value)))
    }

    fn serialize_str(self, value: &str) -> Result<Value, Error> {
        Ok(Value::from(value))
    }

    fn serialize_bytes(self, value: &[u8]) -> Result<Value, Error> {
        Ok(Value::from(
            value
                .iter()
                .map(|&byte| Value::from(u64::from(byte)))
                .collect::<Vec<_>>(),
        ))
    }

    fn serialize_none(self) -> Result<Value, Error> {
        Ok(Value::Null)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Value, Error> {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<Value, Error> {
        Ok(Value::Null)
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value, Error> {
        Ok(Value::Null)
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Value, Error> {
        Ok(Value::from(variant))
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Value, Error> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Value, Error> {
        let mut object = ObjectBuilder::new(self);
        object.insert(variant.to_owned(), value.serialize(self)?);
        Ok(object.finish())
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<ArrayBuilder<'a>, Error> {
        Ok(ArrayBuilder {
            serializer: self,
            items: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: usize) -> Result<ArrayBuilder<'a>, Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<ArrayBuilder<'a>, Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<VariantArrayBuilder<'a>, Error> {
        Ok(VariantArrayBuilder {
            variant,
            items: self.serialize_seq(Some(len))?,
        })
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<ObjectBuilder<'a>, Error> {
        Ok(ObjectBuilder::new(self))
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<ObjectBuilder<'a>, Error> {
        Ok(ObjectBuilder::new(self))
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<VariantObjectBuilder<'a>, Error> {
        Ok(VariantObjectBuilder {
            variant,
            fields: ObjectBuilder::new(self),
        })
    }

    fn collect_str<T: Display + ?Sized>(self, value: &T) -> Result<Value, Error> {
        Ok(Value::from(value.to_string()))
    }
}

struct ArrayBuilder<'a> {
    serializer: EngineValueSerializer<'a>,
    items: Vec<Value>,
}

impl ArrayBuilder<'_> {
    fn push<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.items.push(value.serialize(self.serializer)?);
        Ok(())
    }

    fn finish(self) -> Value {
        Value::from(self.items)
    }
}

impl ser::SerializeSeq for ArrayBuilder<'_> {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.push(value)
    }

    fn end(self) -> Result<Value, Error> {
        Ok(self.finish())
    }
}

impl ser::SerializeTuple for ArrayBuilder<'_> {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.push(value)
    }

    fn end(self) -> Result<Value, Error> {
        Ok(self.finish())
    }
}

impl ser::SerializeTupleStruct for ArrayBuilder<'_> {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.push(value)
    }

    fn end(self) -> Result<Value, Error> {
        Ok(self.finish())
    }
}

struct VariantArrayBuilder<'a> {
    variant: &'static str,
    items: ArrayBuilder<'a>,
}

impl ser::SerializeTupleVariant for VariantArrayBuilder<'_> {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.items.push(value)
    }

    fn end(self) -> Result<Value, Error> {
        let serializer = self.items.serializer;
        let mut object = ObjectBuilder::new(serializer);
        object.insert(self.variant.to_owned(), self.items.finish());
        Ok(object.finish())
    }
}

/// An object under construction. Entries are kept by key, so a repeated key
/// keeps its last value; the first key ever written is remembered for the
/// number-token check.
struct ObjectBuilder<'a> {
    serializer: EngineValueSerializer<'a>,
    entries: BTreeMap<Value, Value>,
    first_key_is_number_token: Option<bool>,
    next_key: Option<String>,
}

impl<'a> ObjectBuilder<'a> {
    fn new(serializer: EngineValueSerializer<'a>) -> Self {
        Self {
            serializer,
            entries: BTreeMap::new(),
            first_key_is_number_token: None,
            next_key: None,
        }
    }

    fn insert(&mut self, key: String, value: Value) {
        if self.first_key_is_number_token.is_none() {
            self.first_key_is_number_token = Some(key == NUMBER_TOKEN);
        }
        self.entries.insert(Value::from(key), value);
    }

    fn finish(self) -> Value {
        if self.entries.is_empty() {
            return Value::new_object();
        }
        if self.first_key_is_number_token == Some(true)
            && let Some(Value::String(text)) = self.entries.get(&Value::from(NUMBER_TOKEN))
        {
            return match Value::from_numeric_string(text) {
                Ok(number) => number,
                Err(_) => {
                    self.serializer.undefined.set(true);
                    Value::Undefined
                }
            };
        }
        Value::from(self.entries)
    }
}

impl ser::SerializeMap for ObjectBuilder<'_> {
    type Ok = Value;
    type Error = Error;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
        self.next_key = Some(key.serialize(KeySerializer)?);
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let key = self
            .next_key
            .take()
            .ok_or_else(|| Error::custom("map value written before its key"))?;
        let value = value.serialize(self.serializer)?;
        self.insert(key, value);
        Ok(())
    }

    fn end(self) -> Result<Value, Error> {
        Ok(self.finish())
    }
}

impl ser::SerializeStruct for ObjectBuilder<'_> {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        let value = value.serialize(self.serializer)?;
        self.insert(key.to_owned(), value);
        Ok(())
    }

    fn end(self) -> Result<Value, Error> {
        Ok(self.finish())
    }
}

struct VariantObjectBuilder<'a> {
    variant: &'static str,
    fields: ObjectBuilder<'a>,
}

impl ser::SerializeStructVariant for VariantObjectBuilder<'_> {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        ser::SerializeStruct::serialize_field(&mut self.fields, key, value)
    }

    fn end(self) -> Result<Value, Error> {
        let serializer = self.fields.serializer;
        let mut object = ObjectBuilder::new(serializer);
        object.insert(self.variant.to_owned(), self.fields.finish());
        Ok(object.finish())
    }
}

/// A map key's text. Text keys are taken as they are; every other key is
/// written by `serde_json`'s own key writer, so numbers, booleans and floats
/// read exactly as they did and every other key is refused the same way.
struct KeySerializer;

fn json_key<T: Serialize + ?Sized>(key: &T) -> Result<String, Error> {
    use serde::ser::{SerializeMap as _, Serializer as _};
    let mut map = serde_json::value::Serializer.serialize_map(Some(1))?;
    map.serialize_key(key)?;
    map.serialize_value(&())?;
    match map.end()? {
        serde_json::Value::Object(entries) => entries
            .into_iter()
            .next()
            .map(|(key, _)| key)
            .ok_or_else(|| Error::custom("map key was not written")),
        _ => Err(Error::custom("map key was not written")),
    }
}

/// A key `serde_json` refuses, refused with its own error.
fn refused_key() -> Error {
    match json_key(&()) {
        Err(error) => error,
        Ok(_) => Error::custom("key must be a string"),
    }
}

impl ser::Serializer for KeySerializer {
    type Ok = String;
    type Error = Error;

    type SerializeSeq = Impossible<String, Error>;
    type SerializeTuple = Impossible<String, Error>;
    type SerializeTupleStruct = Impossible<String, Error>;
    type SerializeTupleVariant = Impossible<String, Error>;
    type SerializeMap = Impossible<String, Error>;
    type SerializeStruct = Impossible<String, Error>;
    type SerializeStructVariant = Impossible<String, Error>;

    fn serialize_bool(self, value: bool) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_i8(self, value: i8) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_i16(self, value: i16) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_i32(self, value: i32) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_i64(self, value: i64) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_i128(self, value: i128) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_u8(self, value: u8) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_u16(self, value: u16) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_u32(self, value: u32) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_u64(self, value: u64) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_u128(self, value: u128) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_f32(self, value: f32) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_f64(self, value: f64) -> Result<String, Error> {
        json_key(&value)
    }

    fn serialize_char(self, value: char) -> Result<String, Error> {
        Ok(String::from(value))
    }

    fn serialize_str(self, value: &str) -> Result<String, Error> {
        Ok(value.to_owned())
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<String, Error> {
        Err(refused_key())
    }

    fn serialize_none(self) -> Result<String, Error> {
        Err(refused_key())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, _value: &T) -> Result<String, Error> {
        Err(refused_key())
    }

    fn serialize_unit(self) -> Result<String, Error> {
        Err(refused_key())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<String, Error> {
        Err(refused_key())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<String, Error> {
        Ok(variant.to_owned())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<String, Error> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<String, Error> {
        Err(refused_key())
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Error> {
        Err(refused_key())
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Error> {
        Err(refused_key())
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> {
        Err(refused_key())
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> {
        Err(refused_key())
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Error> {
        Err(refused_key())
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Error> {
        Err(refused_key())
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Error> {
        Err(refused_key())
    }

    fn collect_str<T: Display + ?Sized>(self, value: &T) -> Result<String, Error> {
        Ok(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::to_engine_value;
    use serde::Serialize;
    use std::collections::BTreeMap;

    use regorus::Value;

    fn engine<T: Serialize + ?Sized>(value: &T) -> Value {
        to_engine_value(value)
            .expect("serializes")
            .expect("defined")
    }

    /// A number's value as each of the engine's accessors reads it.
    fn readings(value: &Value) -> (Option<u64>, Option<i64>, Option<f64>, bool) {
        let number = value.as_number().expect("a number");
        (
            number.as_u64(),
            number.as_i64(),
            number.as_f64(),
            number.is_integer(),
        )
    }

    #[test]
    fn integers_are_unsigned_from_zero_and_signed_below() {
        // Equality between engine numbers is numeric, so the expected values
        // are built with the engine's own unsigned and signed constructors.
        assert_eq!(engine(&0i32), Value::from(0u64));
        assert_eq!(engine(&7i8), Value::from(7u64));
        assert_eq!(engine(&-7i64), Value::from(-7i64));
        assert_eq!(engine(&i64::MIN), Value::from(i64::MIN));
        assert_eq!(engine(&u64::MAX), Value::from(u64::MAX));
        assert_eq!(engine(&5u128), Value::from(5u64));
        assert_eq!(engine(&-5i128), Value::from(-5i64));
        assert_eq!(
            readings(&engine(&u64::MAX)),
            // An engine integer past 2^53 has no exact float reading; a float
            // would have one.
            (Some(u64::MAX), None, None, true)
        );
        assert_eq!(
            readings(&engine(&-7i64)),
            (None, Some(-7), Some(-7.0), true)
        );
        assert!(to_engine_value(&(u128::from(u64::MAX) + 1)).is_err());
        assert!(to_engine_value(&(i128::from(i64::MIN) - 1)).is_err());
    }

    #[test]
    fn floats_widen_exactly_and_non_finite_floats_are_null() {
        let widened = engine(&0.1f32);
        assert_eq!(
            readings(&widened),
            (None, None, Some(0.100_000_001_490_116_12), false)
        );
        assert_eq!(widened, Value::from(0.100_000_001_490_116_12f64));
        assert_eq!(readings(&engine(&0.5f64)), (None, None, Some(0.5), false));
        assert_eq!(
            readings(&engine(&-0.0f64)).2.map(f64::is_sign_negative),
            Some(true)
        );
        assert_eq!(engine(&3.0f64), Value::from(3.0f64));
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(engine(&value), Value::Null);
        }
        assert_eq!(engine(&f32::NAN), Value::Null);
        assert_eq!(engine(&f32::INFINITY), Value::Null);
    }

    #[derive(Serialize)]
    struct Unit;

    #[derive(Serialize)]
    struct Wrapper(u8);

    #[derive(Serialize)]
    enum Shape {
        Empty,
        One(i32),
        Pair(i32, i32),
        Named { width: u8 },
    }

    #[test]
    fn scalars_options_and_enum_forms() {
        assert_eq!(engine(&true), Value::Bool(true));
        assert_eq!(engine(&'é'), Value::from("é"));
        assert_eq!(engine(&()), Value::Null);
        assert_eq!(engine(&Unit), Value::Null);
        assert_eq!(engine(&None::<u8>), Value::Null);
        assert_eq!(engine(&Some(-1i32)), Value::from(-1i64));
        assert_eq!(engine(&Wrapper(2)), Value::from(2u64));
        assert_eq!(engine(&Shape::Empty), Value::from("Empty"));
        assert_eq!(
            to_engine_value(&Shape::One(-3)).unwrap().unwrap(),
            Value::from_json_str(r#"{"One": -3}"#).unwrap()
        );
        assert_eq!(
            to_engine_value(&Shape::Pair(1, -2)).unwrap().unwrap(),
            Value::from_json_str(r#"{"Pair": [1, -2]}"#).unwrap()
        );
        assert_eq!(
            to_engine_value(&Shape::Named { width: 4 })
                .unwrap()
                .unwrap(),
            Value::from_json_str(r#"{"Named": {"width": 4}}"#).unwrap()
        );
        assert_eq!(
            to_engine_value(&serde_bytes_like()).unwrap().unwrap(),
            Value::from_json_str("[0, 255]").unwrap()
        );
    }

    /// A value that serializes as bytes.
    fn serde_bytes_like() -> impl Serialize {
        struct Bytes;
        impl Serialize for Bytes {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_bytes(&[0, 255])
            }
        }
        Bytes
    }

    #[test]
    fn map_keys_are_written_as_text_and_other_keys_are_refused() {
        let numbers: BTreeMap<i64, &str> = [(-7, "a"), (3, "b")].into();
        assert_eq!(
            to_engine_value(&numbers).unwrap().unwrap(),
            Value::from_json_str(r#"{"-7": "a", "3": "b"}"#).unwrap()
        );
        let flags: BTreeMap<bool, u8> = [(false, 0), (true, 1)].into();
        assert_eq!(
            to_engine_value(&flags).unwrap().unwrap(),
            Value::from_json_str(r#"{"false": 0, "true": 1}"#).unwrap()
        );
        struct FloatKey(f64);
        impl Serialize for FloatKey {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry(&self.0, &1u8)?;
                map.end()
            }
        }
        assert_eq!(
            to_engine_value(&FloatKey(1.5)).unwrap().unwrap(),
            Value::from_json_str(r#"{"1.5": 1}"#).unwrap()
        );
        assert!(to_engine_value(&FloatKey(f64::NAN)).is_err());

        let units: BTreeMap<(), u8> = [((), 1)].into();
        assert!(to_engine_value(&units).is_err());
        let lists: BTreeMap<Vec<u8>, u8> = [(vec![1], 1)].into();
        assert!(to_engine_value(&lists).is_err());
    }

    #[test]
    fn a_repeated_key_keeps_its_last_value_and_empty_objects_are_objects() {
        struct Repeated;
        impl Serialize for Repeated {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(None)?;
                map.serialize_entry("b", &1u8)?;
                map.serialize_entry("a", &2u8)?;
                map.serialize_entry("b", &3u8)?;
                map.end()
            }
        }
        assert_eq!(
            to_engine_value(&Repeated).unwrap().unwrap(),
            Value::from_json_str(r#"{"a": 2, "b": 3}"#).unwrap()
        );
        assert_eq!(
            to_engine_value(&BTreeMap::<String, u8>::new())
                .unwrap()
                .unwrap(),
            Value::new_object()
        );
        assert_eq!(
            to_engine_value(&Vec::<u8>::new()).unwrap().unwrap(),
            Value::new_array()
        );
    }

    #[test]
    fn a_number_token_object_reads_as_its_number_or_leaves_the_input_undefined() {
        let number: BTreeMap<&str, &str> = [(super::NUMBER_TOKEN, "12")].into();
        assert_eq!(engine(&number), Value::from(12u64));

        let not_a_number: BTreeMap<&str, &str> = [(super::NUMBER_TOKEN, "twelve")].into();
        assert_eq!(
            to_engine_value(&vec![not_a_number]).expect("serializes"),
            None
        );

        // Only the first key counts, and only text.
        let later: Vec<(&str, &str)> = vec![("a", "1"), (super::NUMBER_TOKEN, "12")];
        struct Ordered<'a>(Vec<(&'a str, &'a str)>);
        impl Serialize for Ordered<'_> {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(None)?;
                for (key, value) in &self.0 {
                    map.serialize_entry(key, value)?;
                }
                map.end()
            }
        }
        let value = to_engine_value(&Ordered(later)).unwrap().unwrap();
        assert_eq!(value.as_object().expect("an object").len(), 2);
        let not_text: BTreeMap<&str, u8> = [(super::NUMBER_TOKEN, 12)].into();
        assert_eq!(
            to_engine_value(&not_text)
                .unwrap()
                .unwrap()
                .as_object()
                .expect("an object")
                .len(),
            1
        );
    }

    #[derive(Serialize)]
    struct Document {
        name: String,
        confidence: f32,
        count: i32,
        tags: Vec<String>,
        missing: Option<String>,
        nested: BTreeMap<String, i64>,
    }

    #[test]
    fn a_document_reads_field_for_field() {
        let document = Document {
            name: "Synthetic \"quoted\" é".to_owned(),
            confidence: 0.75,
            count: -2,
            tags: vec!["one".to_owned(), "two".to_owned()],
            missing: None,
            nested: [("z".to_owned(), 1), ("a".to_owned(), -1)].into(),
        };
        assert_eq!(
            to_engine_value(&document).unwrap().unwrap(),
            Value::from_json_str(
                r#"{"name": "Synthetic \"quoted\" é", "confidence": 0.75, "count": -2,
                    "tags": ["one", "two"], "missing": null, "nested": {"a": -1, "z": 1}}"#
            )
            .unwrap()
        );
    }
}
