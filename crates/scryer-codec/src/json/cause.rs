//! What was wrong with the input, as a closed enum.
//!
//! What a target type raises arrives typed: see [`super::fault`]. This module
//! reads the rest, the faults a parser finds itself. Neither JSON parser
//! exposes its error code: each offers a category, a position and a sentence.
//! The sentence carries the text around the fault or the refused value
//! itself, so it may hold a password, a key or a token. [`JsonCause::read`]
//! turns it into an enum once, here, and the sentence is dropped. A sentence
//! it does not know becomes no cause, never text.

use std::fmt;

use serde::de::Unexpected;

/// What was wrong at the position of a [`JsonError`](super::JsonError).
///
/// Holds nothing from the input. The text it can hold is `&'static str` that
/// the target type itself declares: its field names, accepted names and
/// fixed reasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JsonCause {
    /// A `:` was expected after an object key.
    ExpectedColon,
    /// A `,` or `]` was expected in an array.
    ExpectedCommaOrArrayEnd,
    /// A `,` or `}` was expected in an object.
    ExpectedCommaOrObjectEnd,
    /// A quoted object key was expected.
    ExpectedKey,
    /// Something that begins no JSON value.
    InvalidValue,
    /// A misspelt `true`, `false` or `null`.
    InvalidLiteral,
    /// A bad `\` escape in a string.
    InvalidEscape,
    /// A `\u` escape that is not a character, or half of a surrogate pair.
    InvalidUnicode,
    /// An unescaped control character in a string.
    ControlCharacter,
    /// A malformed number.
    InvalidNumber,
    /// A number too large for the type that reads it.
    NumberOutOfRange,
    /// Infinity or NaN, which JSON cannot hold.
    NonFiniteNumber,
    /// An object key that is not a string.
    KeyNotAString,
    /// An object key that should be a number in quotes.
    KeyNotANumber,
    /// A comma after the last element or member.
    TrailingComma,
    /// Something after the end of the value.
    TrailingCharacters,
    /// The type needs a field the object lacks.
    MissingField(DeclaredName),
    /// The object repeats a field.
    RepeatedField(DeclaredName),
    /// The type refuses a field it does not declare. The name came from the
    /// input, so it is not kept; `accepted` is what the type declares.
    UnknownField { accepted: &'static [&'static str] },
    /// The value names no variant of the type. The name is not kept;
    /// `accepted` is what the type declares.
    UnknownVariant { accepted: &'static [&'static str] },
    /// The value fits no variant of an untagged type.
    NoMatchingVariant,
    /// A value of the wrong type.
    WrongType {
        found: Option<FoundValue>,
        expected: Option<ExpectedValue>,
    },
    /// A value of the right type that the target does not accept.
    WrongValue {
        found: Option<FoundValue>,
        expected: Option<ExpectedValue>,
    },
    /// An array or object with the wrong number of items.
    WrongLength { found: usize },
    /// The type refused a value for a reason of its own, which is not kept.
    Refused,
    /// The type refused a value and gave a fixed reason through
    /// [`refuse`](super::refuse).
    RefusedBecause(&'static str),
}

/// The name of a field as its type declares it.
///
/// Built only from the `&'static str` a type hands serde's `missing_field`
/// and `duplicate_field`, so a message that merely reads like one of those
/// never becomes a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DeclaredName(&'static str);

impl DeclaredName {
    pub(super) fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

/// The JSON type of a refused value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FoundValue {
    Null,
    Boolean,
    Integer,
    Float,
    String,
    Array,
    Object,
}

/// What the target type reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExpectedValue {
    Null,
    Boolean,
    Integer,
    Float,
    Character,
    String,
    Array,
    Object,
    /// One of the names of an enum.
    Variant,
}

impl JsonCause {
    /// The cause behind a parser's sentence, position suffix removed; `None`
    /// when the sentence is not one either parser is known to write.
    pub(super) fn read(sentence: &str) -> Option<Self> {
        Self::fixed(sentence).or_else(|| Self::shaped(sentence))
    }

    /// Sentences that never vary. `sonic-rs` first, then `serde_json`.
    ///
    /// Only those a decode or encode through the codec can end in. Left out:
    /// `sonic-rs`'s "'{'" and "'['", written by its lazy iterators, whose
    /// first byte the stream module checks itself; its trailing comma, which
    /// the checking pass reports as [`Self::ExpectedKey`] or
    /// [`Self::InvalidValue`]; both parsers' nesting caps, which the codec's
    /// own limit stays under; and `serde_json`'s encoder, which is not used.
    fn fixed(sentence: &str) -> Option<Self> {
        Some(match sentence {
            "Expected this character to be a ':' while parsing" | "expected `:`" => {
                Self::ExpectedColon
            }
            "Expected this character to be either a ',' or a ']' while parsing"
            | "expected `,` or `]`" => Self::ExpectedCommaOrArrayEnd,
            "Expected this character to be either a ',' or a '}' while parsing"
            | "expected `,` or `}`" => Self::ExpectedCommaOrObjectEnd,
            "Expected this character to be '\"' or '}'" | "Expect a quote" | "expected `\"`" => {
                Self::ExpectedKey
            }
            "Invalid JSON value" | "expected value" => Self::InvalidValue,
            "Invalid literal (`true`, `false`, or a `null`) while parsing" | "expected ident" => {
                Self::InvalidLiteral
            }
            "Invalid escape chars" | "invalid escape" => Self::InvalidEscape,
            "Invalid unicode code point"
            | "Invalid surrogate Unicode code point"
            | "invalid unicode code point"
            | "lone leading surrogate in hex escape"
            | "unexpected end of hex escape" => Self::InvalidUnicode,
            "Control character found while parsing a string"
            | "control character (\\u0000-\\u001F) found while parsing a string" => {
                Self::ControlCharacter
            }
            "Invalid number" | "invalid number" => Self::InvalidNumber,
            "Number is bigger than the maximum value of its type" | "number out of range" => {
                Self::NumberOutOfRange
            }
            "Float number must be finite, not be Infinity or NaN" => Self::NonFiniteNumber,
            "key must be a string" => Self::KeyNotAString,
            "Expect a numeric key in Value"
            | "invalid value: expected key to be a number in quotes" => Self::KeyNotANumber,
            // Only `serde_json`, and only when bytes elsewhere in the input
            // are not UTF-8: any other syntax fault is reported by the
            // checking pass, which sees a missing value or key instead.
            "trailing comma" => Self::TrailingComma,
            "JSON has non-whitespace trailing characters after the value"
            | "trailing characters" => Self::TrailingCharacters,
            _ => return None,
        })
    }

    /// Sentences built around a value.
    fn shaped(sentence: &str) -> Option<Self> {
        if sentence.starts_with("Expected the key to be string/bool/number when serializing map") {
            return Some(Self::KeyNotAString);
        }
        let (found, expected) = mismatch(sentence.strip_prefix("invalid type: ")?);
        Some(Self::WrongType { found, expected })
    }
}

/// Both sides of "<value>, expected <type>". The value is read for its type
/// only.
fn mismatch(rest: &str) -> (Option<FoundValue>, Option<ExpectedValue>) {
    let expected = rest
        .rsplit_once(", expected ")
        .and_then(|(_, expected)| ExpectedValue::read(expected));
    (FoundValue::read(rest), expected)
}

impl FoundValue {
    /// The type named in front of the value, in a parser's sentence.
    fn read(rest: &str) -> Option<Self> {
        const PREFIXES: [(&str, FoundValue); 8] = [
            ("null", FoundValue::Null),
            ("boolean `", FoundValue::Boolean),
            ("integer `", FoundValue::Integer),
            ("floating point `", FoundValue::Float),
            ("string ", FoundValue::String),
            ("unit variant", FoundValue::String),
            ("sequence", FoundValue::Array),
            ("map", FoundValue::Object),
        ];
        PREFIXES
            .iter()
            .find(|(prefix, _)| rest.starts_with(prefix))
            .map(|(_, found)| *found)
    }

    /// The type of the value a target type refused; the value is not read.
    pub(super) fn of(value: Unexpected<'_>) -> Option<Self> {
        Some(match value {
            Unexpected::Unit | Unexpected::Option => Self::Null,
            Unexpected::Bool(_) => Self::Boolean,
            Unexpected::Unsigned(_) | Unexpected::Signed(_) => Self::Integer,
            Unexpected::Float(_) => Self::Float,
            // JSON spells a unit variant as a string.
            Unexpected::Char(_)
            | Unexpected::Str(_)
            | Unexpected::Bytes(_)
            | Unexpected::UnitVariant => Self::String,
            Unexpected::Seq => Self::Array,
            // JSON spells a variant with content as an object.
            Unexpected::Map
            | Unexpected::NewtypeVariant
            | Unexpected::TupleVariant
            | Unexpected::StructVariant => Self::Object,
            // An enum may be written as a string or an object.
            Unexpected::Enum | Unexpected::NewtypeStruct | Unexpected::Other(_) => return None,
        })
    }

    fn describe(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Boolean => "a boolean",
            Self::Integer => "an integer",
            Self::Float => "a decimal number",
            Self::String => "a string",
            Self::Array => "an array",
            Self::Object => "an object",
        }
    }
}

impl ExpectedValue {
    /// The target as its visitor describes itself. Only the wording of
    /// serde's own visitors and derives is known.
    pub(super) fn read(expected: &str) -> Option<Self> {
        Some(match expected {
            "unit" => Self::Null,
            "a boolean" => Self::Boolean,
            "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => {
                Self::Integer
            }
            "f32" | "f64" => Self::Float,
            "a character" => Self::Character,
            "a string" | "a borrowed string" => Self::String,
            "a sequence" => Self::Array,
            "a map" | "a JSON object" => Self::Object,
            "variant identifier" | "string or map" => Self::Variant,
            other if other.starts_with("a nonzero ") => Self::Integer,
            other
                if other.starts_with("tuple struct ")
                    || other.starts_with("tuple variant ")
                    || other.starts_with("a tuple of size ")
                    || other.starts_with("an array of length ") =>
            {
                Self::Array
            }
            other
                if other.starts_with("struct ")
                    || other.starts_with("internally tagged enum ")
                    || other.starts_with("adjacently tagged enum ") =>
            {
                Self::Object
            }
            _ => return None,
        })
    }

    fn describe(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Boolean => "a boolean",
            Self::Integer => "an integer",
            Self::Float => "a number",
            Self::Character => "a single character",
            Self::String => "a string",
            Self::Array => "an array",
            Self::Object => "an object",
            Self::Variant => "one of its known names",
        }
    }
}

impl fmt::Display for JsonCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::ExpectedColon => "expected `:`",
            Self::ExpectedCommaOrArrayEnd => "expected `,` or `]`",
            Self::ExpectedCommaOrObjectEnd => "expected `,` or `}`",
            Self::ExpectedKey => "expected a quoted key",
            Self::InvalidValue => "expected a value",
            Self::InvalidLiteral => "expected `true`, `false` or `null`",
            Self::InvalidEscape => "invalid escape in a string",
            Self::InvalidUnicode => "invalid Unicode escape in a string",
            Self::ControlCharacter => "unescaped control character in a string",
            Self::InvalidNumber => "invalid number",
            Self::NumberOutOfRange => "number out of range",
            Self::NonFiniteNumber => "number is not finite",
            Self::KeyNotAString => "an object key is not a string",
            Self::KeyNotANumber => "an object key is not a number",
            Self::TrailingComma => "trailing comma",
            Self::TrailingCharacters => "trailing characters after the value",
            Self::NoMatchingVariant => "the value has none of the accepted shapes",
            Self::Refused => "the value was refused by its type",
            Self::RefusedBecause(reason) => reason,
            Self::MissingField(name) => return write!(f, "missing field `{}`", name.as_str()),
            Self::RepeatedField(name) => return write!(f, "repeated field `{}`", name.as_str()),
            Self::UnknownField { accepted } => {
                return describe_unknown(f, "unknown field", accepted);
            }
            Self::UnknownVariant { accepted } => {
                return describe_unknown(f, "unknown name for an enum", accepted);
            }
            Self::WrongType { found, expected } => {
                return describe_mismatch(f, "wrong type", *found, *expected);
            }
            Self::WrongValue { found, expected } => {
                return describe_mismatch(f, "unaccepted value", *found, *expected);
            }
            Self::WrongLength { found } => return write!(f, "wrong number of items ({found})"),
        };
        f.write_str(text)
    }
}

/// Most accepted names written out; a longer list ends with the count of the
/// rest.
const NAMES_SHOWN: usize = 12;

fn describe_unknown(
    f: &mut fmt::Formatter<'_>,
    what: &str,
    accepted: &'static [&'static str],
) -> fmt::Result {
    f.write_str(what)?;
    for (index, name) in accepted.iter().take(NAMES_SHOWN).enumerate() {
        let before = if index == 0 { ", accepted: " } else { ", " };
        write!(f, "{before}`{name}`")?;
    }
    match accepted.len().saturating_sub(NAMES_SHOWN) {
        0 => Ok(()),
        more => write!(f, " and {more} more"),
    }
}

fn describe_mismatch(
    f: &mut fmt::Formatter<'_>,
    what: &str,
    found: Option<FoundValue>,
    expected: Option<ExpectedValue>,
) -> fmt::Result {
    f.write_str(what)?;
    match (found, expected) {
        (Some(found), Some(expected)) => write!(
            f,
            ": found {}, expected {}",
            found.describe(),
            expected.describe()
        ),
        (Some(found), None) => write!(f, ": found {}", found.describe()),
        (None, Some(expected)) => write!(f, ": expected {}", expected.describe()),
        (None, None) => Ok(()),
    }
}

/// `sentence` up to the position the parser reported, which either parser
/// writes after its message. `sonic-rs` writes the text around the fault
/// after that. The message is always the parser's own: a target type's words
/// never reach a parser, so they cannot stand in for the position.
pub(super) fn before_position(sentence: &str, line: usize, column: usize) -> &str {
    if line == 0 {
        return sentence;
    }
    let position = format!(" at line {line} column {column}");
    sentence
        .find(&position)
        .and_then(|at| sentence.get(..at))
        .unwrap_or(sentence)
}
