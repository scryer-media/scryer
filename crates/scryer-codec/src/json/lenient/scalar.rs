//! One JSON value read as a scalar, and the rules for reading it as a
//! number, a flag or text.

use std::borrow::Cow;
use std::fmt;

use serde::de::{self, Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// One JSON value as a reader reads it. Strings borrow from the input
/// unless they hold escapes; arrays and objects are skipped, never built.
///
/// An integer that fits `i64` is always [`Scalar::Int`], whichever way the
/// parser handed it over, so equal numbers compare equal.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Scalar<'a> {
    /// `null`, or (through `#[serde(default)]`) a field not sent.
    #[default]
    Null,
    Bool(bool),
    /// Any integer that fits `i64`.
    Int(i64),
    /// A non-negative integer past `i64::MAX`.
    UInt(u64),
    /// A number with a fraction or exponent.
    Float(f64),
    Str(Cow<'a, str>),
    /// An array or an object: present, never read as a value.
    Composite,
}

/// How a reader takes a JSON string that holds a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumericText {
    /// A string is never a number.
    Refuse,
    /// The whole string must parse; `" 7"` does not.
    Exact,
    /// The string must parse once surrounding whitespace is trimmed.
    Trimmed,
}

/// How an integer reader takes a value that is not an integer in range:
/// a number with a fraction, or one past the target type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fraction {
    /// Not an integer of the target type: absent.
    Refuse,
    /// Truncated toward zero, then clamped to the target type's range.
    /// A text that is not finite (`"inf"`, `"NaN"`) stays absent.
    Truncate,
}

/// What an integer reader takes. The constants are the rules callers use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IntegerRule {
    /// Whether a string holding the number counts.
    pub text: NumericText,
    /// A JSON number with a fraction, or past the target type.
    pub number_fraction: Fraction,
    /// A string holding a number with a fraction or exponent, or past the
    /// target type. Applies only when [`IntegerRule::text`] takes strings.
    pub text_fraction: Fraction,
}

impl IntegerRule {
    /// A JSON integer in range only, as `serde_json::Value::as_i64` and
    /// `as_u64` read it.
    pub const NUMBER: Self = Self {
        text: NumericText::Refuse,
        number_fraction: Fraction::Refuse,
        text_fraction: Fraction::Refuse,
    };
    /// A JSON integer in range, or a trimmed string holding one.
    pub const NUMBER_OR_TEXT: Self = Self {
        text: NumericText::Trimmed,
        number_fraction: Fraction::Refuse,
        text_fraction: Fraction::Refuse,
    };
    /// Any JSON number, truncated and clamped, or a trimmed string holding an
    /// integer in range.
    pub const TRUNCATED_NUMBER_OR_TEXT: Self = Self {
        text: NumericText::Trimmed,
        number_fraction: Fraction::Truncate,
        text_fraction: Fraction::Refuse,
    };
    /// Any JSON number, or a trimmed string holding any number, truncated
    /// and clamped.
    pub const TRUNCATED: Self = Self {
        text: NumericText::Trimmed,
        number_fraction: Fraction::Truncate,
        text_fraction: Fraction::Truncate,
    };
}

/// What a float reader does with a value that is not finite. A JSON number
/// is always finite; a string may say `"inf"` or `"NaN"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NonFinite {
    Keep,
    /// Absent.
    Drop,
}

/// What a float reader takes. The constants are the rules callers use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FloatRule {
    /// Whether a string holding the number counts.
    pub text: NumericText,
    pub non_finite: NonFinite,
}

impl FloatRule {
    /// Any JSON number, as `serde_json::Value::as_f64` reads it.
    pub const NUMBER: Self = Self {
        text: NumericText::Refuse,
        non_finite: NonFinite::Keep,
    };
    /// Any JSON number, or a trimmed string holding one (`"inf"` included).
    pub const NUMBER_OR_TEXT: Self = Self {
        text: NumericText::Trimmed,
        non_finite: NonFinite::Keep,
    };
    /// Any JSON number, or a trimmed string holding a finite one.
    pub const FINITE_NUMBER_OR_TEXT: Self = Self {
        text: NumericText::Trimmed,
        non_finite: NonFinite::Drop,
    };
}

/// What a flag reader takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlagRule {
    /// A JSON boolean only, as `serde_json::Value::as_bool` reads it.
    Bool,
    /// A JSON boolean, or a string that, trimmed and in any ASCII case, is
    /// `true`, `1` or `yes` (true) or `false`, `0` or `no` (false).
    BoolOrWord,
    /// [`FlagRule::BoolOrWord`], or a JSON integer that fits `i64` (non-zero
    /// is true). An integer past `i64::MAX` or a float is absent.
    BoolIntOrWord,
}

/// How a number is written when a reader takes it as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberText {
    /// As `serde_json` writes it: `1.0`, `1e+20`.
    Json,
    /// As Rust's `Debug` writes an `f64`: `1.0`, `1e20`.
    Debug,
}

/// What a text reader takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextRule {
    /// A JSON string only, as sent.
    String,
    /// A JSON string as sent, or a number written as given.
    StringOrNumber(NumberText),
}

impl<'a> Scalar<'a> {
    /// The same value, owning its string.
    pub fn into_owned(self) -> Scalar<'static> {
        match self {
            Self::Null => Scalar::Null,
            Self::Bool(value) => Scalar::Bool(value),
            Self::Int(value) => Scalar::Int(value),
            Self::UInt(value) => Scalar::UInt(value),
            Self::Float(value) => Scalar::Float(value),
            Self::Str(value) => Scalar::Str(Cow::Owned(value.into_owned())),
            Self::Composite => Scalar::Composite,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// The string, as sent.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(value) => Some(value),
            Self::Null
            | Self::Bool(_)
            | Self::Int(_)
            | Self::UInt(_)
            | Self::Float(_)
            | Self::Composite => None,
        }
    }

    /// A JSON boolean ([`FlagRule::Bool`]).
    pub fn as_bool(&self) -> Option<bool> {
        self.flag(FlagRule::Bool)
    }

    /// A JSON integer that fits `i64` ([`IntegerRule::NUMBER`]).
    pub fn as_i64(&self) -> Option<i64> {
        self.integer(IntegerRule::NUMBER)
    }

    /// A non-negative JSON integer ([`IntegerRule::NUMBER`]).
    pub fn as_u64(&self) -> Option<u64> {
        self.unsigned(IntegerRule::NUMBER)
    }

    /// Any JSON number ([`FloatRule::NUMBER`]).
    pub fn as_f64(&self) -> Option<f64> {
        self.float(FloatRule::NUMBER)
    }

    /// The value as an `i64` under `rule`.
    pub fn integer(&self, rule: IntegerRule) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            Self::UInt(value) => match rule.number_fraction {
                Fraction::Refuse => None,
                Fraction::Truncate => Some(i64::try_from(*value).unwrap_or(i64::MAX)),
            },
            Self::Float(value) => match rule.number_fraction {
                Fraction::Refuse => None,
                Fraction::Truncate => clamp_i64(*value),
            },
            Self::Str(text) => {
                let text = numeric_text(text, rule.text)?;
                match text.parse::<i64>() {
                    Ok(value) => Some(value),
                    Err(_) => match rule.text_fraction {
                        Fraction::Refuse => None,
                        Fraction::Truncate => text.parse::<f64>().ok().and_then(clamp_i64),
                    },
                }
            }
            Self::Null | Self::Bool(_) | Self::Composite => None,
        }
    }

    /// The value as a `u64` under `rule`. A negative value is absent, except
    /// that [`Fraction::Truncate`] clamps it to zero.
    pub fn unsigned(&self, rule: IntegerRule) -> Option<u64> {
        match self {
            Self::Int(value) => match (u64::try_from(*value), rule.number_fraction) {
                (Ok(value), _) => Some(value),
                (Err(_), Fraction::Refuse) => None,
                (Err(_), Fraction::Truncate) => Some(0),
            },
            Self::UInt(value) => Some(*value),
            Self::Float(value) => match rule.number_fraction {
                Fraction::Refuse => None,
                Fraction::Truncate => clamp_u64(*value),
            },
            Self::Str(text) => {
                let text = numeric_text(text, rule.text)?;
                match text.parse::<u64>() {
                    Ok(value) => Some(value),
                    Err(_) => match rule.text_fraction {
                        Fraction::Refuse => None,
                        Fraction::Truncate => text.parse::<f64>().ok().and_then(clamp_u64),
                    },
                }
            }
            Self::Null | Self::Bool(_) | Self::Composite => None,
        }
    }

    /// The value as an `f64` under `rule`.
    pub fn float(&self, rule: FloatRule) -> Option<f64> {
        let value = match self {
            Self::Int(value) => *value as f64,
            Self::UInt(value) => *value as f64,
            Self::Float(value) => *value,
            Self::Str(text) => numeric_text(text, rule.text)?.parse::<f64>().ok()?,
            Self::Null | Self::Bool(_) | Self::Composite => return None,
        };
        match rule.non_finite {
            NonFinite::Keep => Some(value),
            NonFinite::Drop => value.is_finite().then_some(value),
        }
    }

    /// The value as a flag under `rule`.
    pub fn flag(&self, rule: FlagRule) -> Option<bool> {
        match (self, rule) {
            (Self::Bool(value), _) => Some(*value),
            (Self::Int(value), FlagRule::BoolIntOrWord) => Some(*value != 0),
            (Self::Str(text), FlagRule::BoolOrWord | FlagRule::BoolIntOrWord) => {
                let text = text.trim();
                if ["true", "1", "yes"]
                    .iter()
                    .any(|word| text.eq_ignore_ascii_case(word))
                {
                    Some(true)
                } else if ["false", "0", "no"]
                    .iter()
                    .any(|word| text.eq_ignore_ascii_case(word))
                {
                    Some(false)
                } else {
                    None
                }
            }
            (Self::Int(_), FlagRule::Bool | FlagRule::BoolOrWord)
            | (Self::Str(_), FlagRule::Bool)
            | (Self::Null | Self::UInt(_) | Self::Float(_) | Self::Composite, _) => None,
        }
    }

    /// The value as text under `rule`: borrowed for a string, written out
    /// for a number.
    pub fn text(&self, rule: TextRule) -> Option<Cow<'_, str>> {
        match (self, rule) {
            (Self::Str(text), _) => Some(Cow::Borrowed(text)),
            (Self::Int(value), TextRule::StringOrNumber(_)) => Some(Cow::Owned(value.to_string())),
            (Self::UInt(value), TextRule::StringOrNumber(_)) => Some(Cow::Owned(value.to_string())),
            (Self::Float(value), TextRule::StringOrNumber(format)) => {
                float_text(*value, format).map(Cow::Owned)
            }
            (Self::Int(_) | Self::UInt(_) | Self::Float(_), TextRule::String)
            | (Self::Null | Self::Bool(_) | Self::Composite, _) => None,
        }
    }

    /// A number written as `serde_json` writes it; `None` for anything else.
    pub fn number_text(&self) -> Option<String> {
        match self {
            Self::Int(_) | Self::UInt(_) | Self::Float(_) => self
                .text(TextRule::StringOrNumber(NumberText::Json))
                .map(Cow::into_owned),
            Self::Null | Self::Bool(_) | Self::Str(_) | Self::Composite => None,
        }
    }
}

/// A finite float written in `format`.
pub(super) fn float_text(value: f64, format: NumberText) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    match format {
        NumberText::Json => serde_json::Number::from_f64(value).map(|number| number.to_string()),
        NumberText::Debug => Some(format!("{value:?}")),
    }
}

fn numeric_text(text: &str, rule: NumericText) -> Option<&str> {
    match rule {
        NumericText::Refuse => None,
        NumericText::Exact => Some(text),
        NumericText::Trimmed => Some(text.trim()),
    }
}

/// Truncate toward zero and clamp; `as` saturates and is defined for every
/// finite value.
fn clamp_i64(value: f64) -> Option<i64> {
    value.is_finite().then_some(value as i64)
}

fn clamp_u64(value: f64) -> Option<u64> {
    value.is_finite().then_some(value as u64)
}

impl<'de: 'a, 'a> Deserialize<'de> for Scalar<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ScalarVisitor(std::marker::PhantomData))
    }
}

pub(super) struct ScalarVisitor<'a>(pub(super) std::marker::PhantomData<Scalar<'a>>);

impl<'de: 'a, 'a> Visitor<'de> for ScalarVisitor<'a> {
    type Value = Scalar<'a>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any JSON value")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
        Ok(Scalar::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Scalar::Int(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
        Ok(i64::try_from(value).map_or(Scalar::UInt(value), Scalar::Int))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
        Ok(Scalar::Float(value))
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
        Ok(Scalar::Null)
    }

    fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(Scalar::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        Scalar::deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
        drain_seq(seq)?;
        Ok(Scalar::Composite)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        drain_map(map)?;
        Ok(Scalar::Composite)
    }
}

/// A [`Scalar`] owning its string, for a value decoded into an owned type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OwnedScalar(pub Scalar<'static>);

impl<'de> Deserialize<'de> for OwnedScalar {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Scalar::deserialize(deserializer).map(|value| Self(value.into_owned()))
    }
}

/// `#[serde(deserialize_with = "owned_scalar")]` for a `Scalar<'static>`
/// field; a missing field takes [`Scalar::Null`] through
/// `#[serde(default)]`.
pub fn owned_scalar<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Scalar<'static>, D::Error> {
    Scalar::deserialize(deserializer).map(Scalar::into_owned)
}

/// Skip the rest of an array without building anything.
pub fn drain_seq<'de, A: SeqAccess<'de>>(mut seq: A) -> Result<(), A::Error> {
    while seq.next_element::<IgnoredAny>()?.is_some() {}
    Ok(())
}

/// Skip the rest of an object without building anything.
pub fn drain_map<'de, A: MapAccess<'de>>(mut map: A) -> Result<(), A::Error> {
    while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
    Ok(())
}

/// A JSON string or object key, borrowed from the input unless it holds
/// escapes. Any other value is a decode error: for keys, and for a value
/// that must be a string.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Str<'a>(pub Cow<'a, str>);

impl<'de: 'a, 'a> Deserialize<'de> for Str<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct StrVisitor<'a>(std::marker::PhantomData<Str<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for StrVisitor<'a> {
            type Value = Str<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a string")
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(Str(Cow::Borrowed(value)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Str(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Str(Cow::Owned(value)))
            }
        }

        deserializer.deserialize_str(StrVisitor(std::marker::PhantomData))
    }
}
