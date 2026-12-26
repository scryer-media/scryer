//! Owned field types that read a value of the wrong shape as absent.
//!
//! Each type decodes one value through [`Scalar`] and one rule, so it takes
//! exactly the shapes its rule names and reads anything else as absent
//! rather than failing the record. A missing field is absent too: declare
//! these fields `#[serde(default)]`.

use std::borrow::Cow;

use serde::de::{Deserialize, Deserializer};

use super::scalar::{FlagRule, FloatRule, IntegerRule, NumberText, Scalar, TextRule};

/// Declares an owned field type read from a [`Scalar`] by one expression.
macro_rules! scalar_field {
    (
        $(#[$meta:meta])*
        $name:ident($ty:ty) [$($extra:ident),*], |$scalar:ident| $read:expr
    ) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Default, PartialEq $(, $extra)*)]
        pub struct $name(pub Option<$ty>);

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let $scalar = Scalar::deserialize(deserializer)?;
                Ok(Self($read))
            }
        }
    };
}

scalar_field! {
    /// A JSON string, as sent ([`TextRule::String`]).
    Text(String) [Eq], |scalar| scalar.text(TextRule::String).map(Cow::into_owned)
}

scalar_field! {
    /// An identifier sent as a JSON string (as sent) or a number, written as
    /// Rust's `Debug` writes it ([`TextRule::StringOrNumber`] with
    /// [`NumberText::Debug`]).
    Id(String) [Eq], |scalar| scalar
        .text(TextRule::StringOrNumber(NumberText::Debug))
        .map(Cow::into_owned)
}

scalar_field! {
    /// A non-negative JSON integer ([`IntegerRule::NUMBER`]).
    Unsigned(u64) [Copy, Eq], |scalar| scalar.unsigned(IntegerRule::NUMBER)
}

scalar_field! {
    /// A JSON integer within `i64` ([`IntegerRule::NUMBER`]).
    Signed(i64) [Copy, Eq], |scalar| scalar.integer(IntegerRule::NUMBER)
}

scalar_field! {
    /// Any JSON number as `f64` ([`FloatRule::NUMBER`]).
    Float(f64) [Copy], |scalar| scalar.float(FloatRule::NUMBER)
}

scalar_field! {
    /// A JSON boolean ([`FlagRule::Bool`]).
    Flag(bool) [Copy, Eq], |scalar| scalar.flag(FlagRule::Bool)
}

scalar_field! {
    /// An integer sent as a JSON number (truncated, clamped) or as a trimmed
    /// string holding an integer ([`IntegerRule::TRUNCATED_NUMBER_OR_TEXT`]).
    IntegerOrString(i64) [Copy, Eq], |scalar| scalar
        .integer(IntegerRule::TRUNCATED_NUMBER_OR_TEXT)
}

scalar_field! {
    /// A non-negative integer sent as a JSON number or as a trimmed string
    /// holding one; a float is absent ([`IntegerRule::NUMBER_OR_TEXT`]).
    UnsignedOrString(u64) [Copy, Eq], |scalar| scalar
        .unsigned(IntegerRule::NUMBER_OR_TEXT)
}

macro_rules! getters {
    ($($name:ident: $ty:ty),*) => {
        $(
            impl $name {
                pub fn get(&self) -> Option<$ty> {
                    self.0
                }
            }
        )*
    };
}

getters!(
    Unsigned: u64,
    Signed: i64,
    Float: f64,
    Flag: bool,
    IntegerOrString: i64,
    UnsignedOrString: u64
);

macro_rules! text_getters {
    ($($name:ident),*) => {
        $(
            impl $name {
                pub fn into_inner(self) -> Option<String> {
                    self.0
                }

                pub fn as_deref(&self) -> Option<&str> {
                    self.0.as_deref()
                }
            }
        )*
    };
}

text_getters!(Text, Id);

/// A JSON string or number, keeping which it was, owned. Any other value is
/// [`StringOrNumber::Other`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum StringOrNumber {
    /// Not sent: the default, never decoded.
    #[default]
    Absent,
    /// A JSON string, as sent.
    String(String),
    /// A JSON number, written as [`Id`] writes it.
    Number(String),
    /// Any other JSON value, `null` included.
    Other,
}

impl StringOrNumber {
    /// The string, if it was one.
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

impl<'de> Deserialize<'de> for StringOrNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let scalar = Scalar::deserialize(deserializer)?;
        Ok(match scalar {
            Scalar::Str(text) => Self::String(text.into_owned()),
            Scalar::Int(_) | Scalar::UInt(_) | Scalar::Float(_) => scalar
                .text(TextRule::StringOrNumber(NumberText::Debug))
                .map_or(Self::Other, |text| Self::Number(text.into_owned())),
            Scalar::Null | Scalar::Bool(_) | Scalar::Composite => Self::Other,
        })
    }
}
