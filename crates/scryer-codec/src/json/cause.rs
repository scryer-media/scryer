//! What a parser said was wrong, as a closed enum.
//!
//! Neither JSON parser exposes its error code: each offers a category, a
//! position and a sentence. The sentence carries the text around the fault or
//! the refused value itself, so it may hold a password, a key or a token.
//! [`JsonCause::read`] turns it into an enum once, here, and the sentence is
//! dropped. A sentence it does not know becomes no cause, never text.

use std::fmt;

/// What was wrong at the position of a [`JsonError`](super::JsonError).
///
/// Holds nothing from the input. The one text it can hold is a field name
/// the target type itself declares.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum JsonCause {
    /// A `:` was expected after an object key.
    ExpectedColon,
    /// A `,` or `]` was expected in an array.
    ExpectedCommaOrArrayEnd,
    /// A `,` or `}` was expected in an object.
    ExpectedCommaOrObjectEnd,
    /// A quoted object key was expected.
    ExpectedKey,
    /// A `{` was expected.
    ExpectedObject,
    /// A `[` was expected.
    ExpectedArray,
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
    /// Nesting past the parser's own cap.
    NestedTooDeep,
    /// The type needs a field the object lacks.
    MissingField(DeclaredName),
    /// The object repeats a field.
    RepeatedField(DeclaredName),
    /// The type refuses a field it does not declare. The name came from the
    /// input, so it is not kept.
    UnknownField,
    /// The value names no variant of the type. The name is not kept.
    UnknownVariant,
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
    /// The type refused a value for a reason of its own.
    Refused,
}

/// The name of a field as its type declares it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeclaredName(Box<str>);

impl DeclaredName {
    /// Longest name kept.
    const MAX_LEN: usize = 64;

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `name` when it is spelled as a declared field is.
    fn new(name: &str) -> Option<Self> {
        let declared = !name.is_empty()
            && name.len() <= Self::MAX_LEN
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'$'));
        declared.then(|| Self(name.into()))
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
            "Expected this character to be '{'" => Self::ExpectedObject,
            "Expected this character to be '['" => Self::ExpectedArray,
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
            "Float number must be finite, not be Infinity or NaN"
            | "float key must be finite (got NaN or +/-inf)" => Self::NonFiniteNumber,
            "key must be a string" => Self::KeyNotAString,
            "Expect a numeric key in Value"
            | "invalid value: expected key to be a number in quotes" => Self::KeyNotANumber,
            "JSON has a comma after the last value in an array or object" | "trailing comma" => {
                Self::TrailingComma
            }
            "JSON has non-whitespace trailing characters after the value"
            | "trailing characters" => Self::TrailingCharacters,
            "Encountered nesting of JSON maps and arrays more than 128 layers deep"
            | "recursion limit exceeded" => Self::NestedTooDeep,
            _ => return None,
        })
    }

    /// Sentences serde builds around a name, a value or a count.
    fn shaped(sentence: &str) -> Option<Self> {
        if let Some(name) = sentence.strip_prefix("missing field `") {
            return declared(name).map(Self::MissingField);
        }
        if let Some(name) = sentence.strip_prefix("duplicate field `") {
            return declared(name).map(Self::RepeatedField);
        }
        if sentence.starts_with("unknown field `") {
            return Some(Self::UnknownField);
        }
        if sentence.starts_with("unknown variant `") {
            return Some(Self::UnknownVariant);
        }
        if sentence.starts_with("data did not match any variant of untagged enum ") {
            return Some(Self::NoMatchingVariant);
        }
        if sentence.starts_with("Expected the key to be string/bool/number when serializing map") {
            return Some(Self::KeyNotAString);
        }
        if let Some(rest) = sentence.strip_prefix("invalid type: ") {
            let (found, expected) = mismatch(rest);
            return Some(Self::WrongType { found, expected });
        }
        if let Some(rest) = sentence.strip_prefix("invalid value: ") {
            let (found, expected) = mismatch(rest);
            return Some(Self::WrongValue { found, expected });
        }
        let found = sentence.strip_prefix("invalid length ")?;
        let found = found.split_once(',').map_or(found, |(count, _)| count);
        found.parse().ok().map(|found| Self::WrongLength { found })
    }
}

/// The name in "`name`", when that is all that follows the opening quote.
fn declared(rest: &str) -> Option<DeclaredName> {
    DeclaredName::new(rest.strip_suffix('`')?)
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
    /// The type serde names in front of the value.
    fn read(rest: &str) -> Option<Self> {
        const PREFIXES: [(&str, FoundValue); 12] = [
            ("null", FoundValue::Null),
            ("unit value", FoundValue::Null),
            ("Option value", FoundValue::Null),
            ("boolean `", FoundValue::Boolean),
            ("integer `", FoundValue::Integer),
            ("floating point `", FoundValue::Float),
            ("character `", FoundValue::String),
            ("string ", FoundValue::String),
            ("byte array", FoundValue::String),
            ("unit variant", FoundValue::String),
            ("sequence", FoundValue::Array),
            ("map", FoundValue::Object),
        ];
        PREFIXES
            .iter()
            .find(|(prefix, _)| rest.starts_with(prefix))
            .map(|(_, found)| *found)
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
    fn read(expected: &str) -> Option<Self> {
        Some(match expected {
            "unit" => Self::Null,
            "a boolean" => Self::Boolean,
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
            | "u128" | "usize" => Self::Integer,
            "f32" | "f64" => Self::Float,
            "a character" => Self::Character,
            "a string" | "a borrowed string" | "str" | "string" => Self::String,
            "a sequence" => Self::Array,
            "a map" | "a JSON object" => Self::Object,
            "variant identifier" | "string or map" => Self::Variant,
            other if other.starts_with("a nonzero ") => Self::Integer,
            other
                if other.starts_with("tuple ")
                    || other.starts_with("a tuple of size ")
                    || other.starts_with("an array of length ") =>
            {
                Self::Array
            }
            other if other.starts_with("struct ") => Self::Object,
            other if other.starts_with("enum ") => Self::Variant,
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
            Self::ExpectedObject => "expected `{`",
            Self::ExpectedArray => "expected `[`",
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
            Self::NestedTooDeep => "nested too deeply",
            Self::UnknownField => "unknown field",
            Self::UnknownVariant => "unknown name for an enum",
            Self::NoMatchingVariant => "the value has none of the accepted shapes",
            Self::Refused => "the value was refused by its type",
            Self::MissingField(name) => return write!(f, "missing field `{}`", name.as_str()),
            Self::RepeatedField(name) => return write!(f, "repeated field `{}`", name.as_str()),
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
/// after that.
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
