//! The error a target type raises, kept typed on its way out.
//!
//! Both parsers turn what a target type says into one sentence, and the
//! sentence can quote the value the type refused. So the decode guard hands
//! target types an error of its own: [`Fault`] takes serde's typed calls
//! (`missing_field`, `invalid_type`, and the rest) as they are made and
//! records a [`JsonCause`]. Nothing is read back from text, a type's own
//! message is dropped before a parser sees it, and what is kept as text is
//! only what serde declares `&'static str`.
//!
//! The parser between two guarded levels still needs an error of its own to
//! place in the document. [`Relay`] holds the cause while the parser carries
//! that stand-in from one level to the next.

use std::cell::Cell;
use std::error::Error as StdError;
use std::fmt;

use serde::de::{self, Expected, Unexpected};

use super::cause::{DeclaredName, ExpectedValue, FoundValue, JsonCause};

/// What a parser is told in place of a target type's own words.
const REFUSED: &str = "refused by the target type";

/// How serde's derive opens the one refusal it raises as plain text. Only
/// the kind is taken from it, so a type that writes the same words gains
/// nothing but that kind.
const NO_MATCHING_VARIANT: &str = "data did not match any variant of untagged enum ";

thread_local! {
    /// The reason [`refuse`] is handing to the error it is building. Set only
    /// while that one call runs.
    static REASON: Cell<Option<&'static str>> = const { Cell::new(None) };
}

/// The error for a value its type does not accept, with `reason` kept for
/// [`JsonError::cause`](super::JsonError::cause) as
/// [`JsonCause::RefusedBecause`].
///
/// For a `Deserialize` impl or visitor that checks what it read:
///
/// ```
/// # use serde::Deserialize;
/// struct Even(u32);
///
/// impl<'de> Deserialize<'de> for Even {
///     fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
///         let value = u32::deserialize(deserializer)?;
///         if value % 2 == 1 {
///             return Err(scryer_codec::json::refuse("expected an even number"));
///         }
///         Ok(Self(value))
///     }
/// }
///
/// let error = scryer_codec::json::from_str::<Even>("3").map(|_| ()).unwrap_err();
/// assert_eq!(
///     error.to_string(),
///     "JSON does not match the expected shape: expected an even number"
/// );
/// ```
///
/// `reason` is `&'static str` so that no refused value can be in it. An error
/// built with `Error::custom` keeps no text at all. Under a deserializer that
/// is not the codec's, this is `E::custom(reason)`.
#[cold]
pub fn refuse<E: de::Error>(reason: &'static str) -> E {
    // `E` is the caller's, so the reason cannot be passed to it as a type of
    // the codec's. It is left where `Fault::custom`, called on this thread
    // before this returns, picks it up.
    REASON.set(Some(reason));
    let error = E::custom(reason);
    REASON.set(None);
    error
}

/// The error guarded target types see: what they raised, the parser's own
/// error, or both once a parser has placed what they raised.
pub(crate) struct Fault<E>(Box<Raised<E>>);

struct Raised<E> {
    /// What a target type said was wrong. `None` when the parser found the
    /// fault itself.
    cause: Option<JsonCause>,
    /// The parser's error, which knows the position.
    parser: Option<E>,
}

impl<E> Fault<E> {
    fn raised(cause: JsonCause) -> Self {
        Self(Box::new(Raised {
            cause: Some(cause),
            parser: None,
        }))
    }

    pub(super) fn into_parts(self) -> (Option<JsonCause>, Option<E>) {
        (self.0.cause, self.0.parser)
    }
}

/// Carries a cause past the parser between two guarded levels. Filled as an
/// error is handed to the parser and emptied as the parser hands it back, so
/// it never outlives that one error: a type that drops an error and reads on
/// drops its cause with it.
#[derive(Default)]
pub(crate) struct Relay(Cell<Option<JsonCause>>);

impl Relay {
    /// `fault` as the parser's own error type.
    pub(super) fn lower<E: de::Error>(&self, fault: Fault<E>) -> E {
        let (cause, parser) = fault.into_parts();
        self.0.set(cause);
        parser.unwrap_or_else(|| E::custom(REFUSED))
    }

    /// The parser's error with the cause it was carrying, if any.
    pub(super) fn lift<E>(&self, parser: E) -> Fault<E> {
        Fault(Box::new(Raised {
            cause: self.0.take(),
            parser: Some(parser),
        }))
    }
}

/// Holds no input: the parser's own words are left out.
impl<E> fmt::Display for Fault<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.cause {
            Some(cause) => cause.fmt(f),
            None => f.write_str("the parser refused the input"),
        }
    }
}

impl<E> fmt::Debug for Fault<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Fault").field(&self.0.cause).finish()
    }
}

impl<E> StdError for Fault<E> {}

impl<E: de::Error> de::Error for Fault<E> {
    #[cold]
    fn custom<T: fmt::Display>(message: T) -> Self {
        if let Some(reason) = REASON.take() {
            return Self::raised(JsonCause::RefusedBecause(reason));
        }
        Self::raised(if starts_with(&message, NO_MATCHING_VARIANT) {
            JsonCause::NoMatchingVariant
        } else {
            JsonCause::Refused
        })
    }

    #[cold]
    fn invalid_type(found: Unexpected<'_>, expected: &dyn Expected) -> Self {
        Self::raised(JsonCause::WrongType {
            found: FoundValue::of(found),
            expected: ExpectedValue::read(&expected.to_string()),
        })
    }

    #[cold]
    fn invalid_value(found: Unexpected<'_>, expected: &dyn Expected) -> Self {
        Self::raised(JsonCause::WrongValue {
            found: FoundValue::of(found),
            expected: ExpectedValue::read(&expected.to_string()),
        })
    }

    #[cold]
    fn invalid_length(found: usize, _expected: &dyn Expected) -> Self {
        Self::raised(JsonCause::WrongLength { found })
    }

    #[cold]
    fn unknown_variant(_name: &str, accepted: &'static [&'static str]) -> Self {
        Self::raised(JsonCause::UnknownVariant { accepted })
    }

    #[cold]
    fn unknown_field(_name: &str, accepted: &'static [&'static str]) -> Self {
        Self::raised(JsonCause::UnknownField { accepted })
    }

    #[cold]
    fn missing_field(name: &'static str) -> Self {
        Self::raised(JsonCause::MissingField(DeclaredName::new(name)))
    }

    #[cold]
    fn duplicate_field(name: &'static str) -> Self {
        Self::raised(JsonCause::RepeatedField(DeclaredName::new(name)))
    }
}

/// Whether `message` begins with `opening`, without building the message.
fn starts_with(message: &impl fmt::Display, opening: &str) -> bool {
    /// The part of the opening still to be seen. Writing fails, and so stops
    /// the message, once the answer is known.
    struct Opening<'a> {
        rest: &'a str,
        differs: bool,
    }

    impl fmt::Write for Opening<'_> {
        fn write_str(&mut self, part: &str) -> fmt::Result {
            let common = self.rest.len().min(part.len());
            if self.rest.as_bytes().get(..common) != part.as_bytes().get(..common) {
                self.differs = true;
                return Err(fmt::Error);
            }
            self.rest = self.rest.get(common..).unwrap_or_default();
            if self.rest.is_empty() {
                return Err(fmt::Error);
            }
            Ok(())
        }
    }

    let mut seen = Opening {
        rest: opening,
        differs: false,
    };
    // An error here is the early stop above.
    let _ = fmt::write(&mut seen, format_args!("{message}"));
    !seen.differs && seen.rest.is_empty()
}
