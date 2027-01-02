use std::error::Error as StdError;
use std::fmt;
use std::io;
use std::str::Utf8Error;

use super::cause::{JsonCause, before_position};
use super::fault::Fault;

/// Why a JSON decode or encode failed. Closed: match it exhaustively.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JsonErrorKind {
    /// The input is not syntactically valid JSON, including trailing
    /// characters after the value.
    Syntax,
    /// The input ended before the value was complete.
    UnexpectedEnd,
    /// Well-formed JSON that does not fit the target type: wrong type,
    /// missing or duplicate field, unknown variant, wrong length, number out
    /// of range. A decode reports this only after checking the whole input is
    /// well-formed, so it never stands for broken JSON; see the parent
    /// module's "Telling broken JSON from the wrong shape".
    Data,
    /// The input is larger than [`Limits::max_bytes`](super::Limits::max_bytes).
    /// Checked before parsing.
    TooLarge,
    /// Arrays and objects nest deeper than
    /// [`Limits::max_depth`](super::Limits::max_depth).
    TooDeep,
    /// An array or object has more items than
    /// [`Limits::max_items`](super::Limits::max_items), or the document more
    /// than [`Limits::max_nodes`](super::Limits::max_nodes). Which one is in
    /// [`JsonError::count_limit`].
    TooMany,
    /// The input is not valid UTF-8.
    InvalidUtf8,
    /// Reading or writing the underlying stream failed.
    Io,
}

impl JsonErrorKind {
    fn describe(self) -> &'static str {
        match self {
            Self::Syntax => "invalid JSON syntax",
            Self::UnexpectedEnd => "JSON input ended early",
            Self::Data => "JSON does not match the expected shape",
            Self::TooLarge => "JSON input is larger than the limit",
            Self::TooDeep => "JSON nests deeper than the limit",
            Self::TooMany => "JSON holds more items than the limit",
            Self::InvalidUtf8 => "JSON input is not valid UTF-8",
            Self::Io => "JSON stream I/O failed",
        }
    }
}

/// Which item bound a [`JsonErrorKind::TooMany`] error went past.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CountLimit {
    /// Elements of one array or members of one object:
    /// [`Limits::max_items`](super::Limits::max_items).
    PerContainer,
    /// Elements and members across the whole document:
    /// [`Limits::max_nodes`](super::Limits::max_nodes).
    Total,
}

/// Why [`array_items_at`](super::array_items_at) found no array to read.
/// The input is well-formed in each case; the error's kind is
/// [`JsonErrorKind::Data`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StreamShape {
    /// The value at the path, or the whole document, is not an array.
    NotAnArray,
    /// A value on the path that should hold the next key is not an object.
    NotAnObject,
    /// An object on the path does not hold the next key.
    MissingKey,
    /// An object on the path holds the next key more than once. Refused,
    /// as a derived struct refuses a repeated field.
    RepeatedKey,
}

impl StreamShape {
    fn describe(self) -> &'static str {
        match self {
            Self::NotAnArray => "the value is not an array",
            Self::NotAnObject => "a value on the path is not an object",
            Self::MissingKey => "an object on the path lacks the key",
            Self::RepeatedKey => "an object on the path repeats the key",
        }
    }
}

/// A failed JSON decode or encode.
///
/// Branch on [`kind`](Self::kind). Position and limit facts have their own
/// accessors; `Display` is for logs and people only.
///
/// Nothing in it comes from the input: not in `Display`, `Debug` or the
/// source chain. The parsers' own errors quote the text around a fault and
/// the value they refused, so none of them is kept; [`cause`](Self::cause)
/// says what was wrong instead. An error is safe to log and to show.
///
/// One pointer wide, so a `Result` carrying it stays small.
#[derive(Debug)]
pub struct JsonError(Box<Facts>);

#[derive(Debug)]
struct Facts {
    kind: JsonErrorKind,
    line: Option<usize>,
    column: Option<usize>,
    offset: Option<usize>,
    limit: Option<usize>,
    actual: Option<usize>,
    count_limit: Option<CountLimit>,
    stream_shape: Option<StreamShape>,
    cause: Option<JsonCause>,
    source: Option<Source>,
}

/// The underlying error, for the two that hold nothing of the input.
#[derive(Debug)]
enum Source {
    /// The writer's own error, for [`JsonErrorKind::Io`] from an encode.
    Io(io::Error),
    /// Positions only, for [`JsonErrorKind::InvalidUtf8`].
    Utf8(Utf8Error),
}

impl Facts {
    fn bare(kind: JsonErrorKind) -> Self {
        Self {
            kind,
            line: None,
            column: None,
            offset: None,
            limit: None,
            actual: None,
            count_limit: None,
            stream_shape: None,
            cause: None,
            source: None,
        }
    }
}

impl From<Facts> for JsonError {
    fn from(facts: Facts) -> Self {
        Self(Box::new(facts))
    }
}

impl JsonError {
    fn bare(kind: JsonErrorKind) -> Self {
        Facts::bare(kind).into()
    }

    /// The cause. Closed enum; match it exhaustively.
    pub fn kind(&self) -> JsonErrorKind {
        self.0.kind
    }

    /// One-based line of the error, when the parser reported one.
    pub fn line(&self) -> Option<usize> {
        self.0.line
    }

    /// One-based column of the error, when the parser reported one.
    pub fn column(&self) -> Option<usize> {
        self.0.column
    }

    /// Byte offset of the error from the start of the input, when known.
    pub fn offset(&self) -> Option<usize> {
        self.0.offset
    }

    /// The bound that was exceeded, for [`JsonErrorKind::TooLarge`]
    /// (bytes), [`JsonErrorKind::TooDeep`] (levels) and
    /// [`JsonErrorKind::TooMany`] (items).
    pub fn limit(&self) -> Option<usize> {
        self.0.limit
    }

    /// The input size in bytes, for [`JsonErrorKind::TooLarge`].
    pub fn actual(&self) -> Option<usize> {
        self.0.actual
    }

    /// Which item bound was exceeded, for [`JsonErrorKind::TooMany`].
    pub fn count_limit(&self) -> Option<CountLimit> {
        self.0.count_limit
    }

    /// Why no array was found, for a [`JsonErrorKind::Data`] error from
    /// [`array_items_at`](super::array_items_at) before any element.
    pub fn stream_shape(&self) -> Option<StreamShape> {
        self.0.stream_shape
    }

    /// What the parser found wrong at the position, when it is known. Holds
    /// no part of the input.
    pub fn cause(&self) -> Option<&JsonCause> {
        self.0.cause.as_ref()
    }

    /// The writer's own error, for a [`JsonErrorKind::Io`] failure while
    /// encoding into a writer.
    pub fn io_error(&self) -> Option<&io::Error> {
        match &self.0.source {
            Some(Source::Io(error)) => Some(error),
            Some(Source::Utf8(_)) | None => None,
        }
    }

    /// The writer's error kind, for a [`JsonErrorKind::Io`] failure while
    /// encoding into a writer.
    pub fn io_error_kind(&self) -> Option<io::ErrorKind> {
        self.io_error().map(io::Error::kind)
    }

    pub(crate) fn too_large(actual: usize, limit: usize) -> Self {
        Facts {
            limit: Some(limit),
            actual: Some(actual),
            ..Facts::bare(JsonErrorKind::TooLarge)
        }
        .into()
    }

    pub(crate) fn too_deep(limit: usize, line: Option<usize>, column: Option<usize>) -> Self {
        Facts {
            limit: Some(limit),
            line,
            column,
            ..Facts::bare(JsonErrorKind::TooDeep)
        }
        .into()
    }

    pub(crate) fn too_many(
        limit: usize,
        which: CountLimit,
        line: Option<usize>,
        column: Option<usize>,
    ) -> Self {
        Facts {
            limit: Some(limit),
            line,
            column,
            count_limit: Some(which),
            ..Facts::bare(JsonErrorKind::TooMany)
        }
        .into()
    }

    pub(crate) fn io(error: io::Error) -> Self {
        Facts {
            source: Some(Source::Io(error)),
            ..Facts::bare(JsonErrorKind::Io)
        }
        .into()
    }

    pub(crate) fn with_offset(mut self, offset: Option<usize>) -> Self {
        self.0.offset = offset;
        self
    }

    /// A shape the streaming reader refuses, at byte `offset` of `text`.
    pub(crate) fn stream_shape_at(shape: StreamShape, text: &str, offset: usize) -> Self {
        Self::from(Facts {
            stream_shape: Some(shape),
            ..Facts::bare(JsonErrorKind::Data)
        })
        .located(text, 0, offset)
    }

    /// Broken input at byte `offset` of `text`.
    pub(crate) fn syntax_at(text: &str, offset: usize) -> Self {
        Self::bare(JsonErrorKind::Syntax).located(text, 0, offset)
    }

    /// The same error with its position moved from a slice starting at byte
    /// `base` of `text` to `text` itself. Keeps the error as it is when it
    /// carries no byte offset.
    pub(crate) fn shifted(self, text: &str, base: usize) -> Self {
        match self.0.offset {
            Some(offset) => self.located(text, base, offset),
            None => self,
        }
    }

    /// Position at byte `base + offset` of `text`: one-based line, and
    /// one-based byte column within that line.
    fn located(mut self, text: &str, base: usize, offset: usize) -> Self {
        let at = base.saturating_add(offset).min(text.len());
        let before = text.as_bytes().get(..at).unwrap_or_default();
        let line_start = before
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |newline| newline + 1);
        let lines = before.iter().filter(|byte| **byte == b'\n').count();
        self.0.offset = Some(at);
        self.0.line = Some(lines + 1);
        self.0.column = Some(at - line_start + 1);
        self
    }

    /// The same error reported as `kind`: for a parser error whose category
    /// the codec corrected by checking the input itself.
    pub(crate) fn reclassified(mut self, kind: JsonErrorKind) -> Self {
        self.0.kind = kind;
        self.with_cause_for_kind()
    }

    /// A data error always has a cause: a type's own message is not kept, so
    /// what is left to say is that the type refused the value.
    fn with_cause_for_kind(mut self) -> Self {
        if self.0.kind == JsonErrorKind::Data && self.0.cause.is_none() {
            self.0.cause = Some(JsonCause::Refused);
        }
        self
    }

    /// The one conversion from a guarded decode's error: what the target type
    /// raised, placed by `convert` when a parser carried it.
    pub(crate) fn from_fault<E>(fault: Fault<E>, convert: impl FnOnce(E) -> Self) -> Self {
        let (raised, parser) = fault.into_parts();
        let mut error = parser.map_or_else(|| Self::bare(JsonErrorKind::Data), convert);
        if raised.is_some() {
            error.0.cause = raised;
        }
        error.with_cause_for_kind()
    }

    pub(crate) fn invalid_utf8(error: Utf8Error) -> Self {
        Facts {
            offset: Some(error.valid_up_to()),
            source: Some(Source::Utf8(error)),
            ..Facts::bare(JsonErrorKind::InvalidUtf8)
        }
        .into()
    }

    /// The one conversion from a `sonic-rs` error. Its text, which quotes
    /// the input, is read for the cause and dropped.
    pub(crate) fn from_sonic(error: sonic_rs::Error) -> Self {
        let kind = match error.classify() {
            sonic_rs::error::Category::Syntax => JsonErrorKind::Syntax,
            sonic_rs::error::Category::Eof => JsonErrorKind::UnexpectedEnd,
            sonic_rs::error::Category::Io => JsonErrorKind::Io,
            sonic_rs::error::Category::TypeUnmatched | sonic_rs::error::Category::NotFound => {
                JsonErrorKind::Data
            }
            // `Category` is `#[non_exhaustive]`. A category added upstream is
            // reported as a data error until it is mapped here.
            _ => JsonErrorKind::Data,
        };
        let line = non_zero(error.line());
        let column = if line.is_some() {
            non_zero(error.column())
        } else {
            None
        };
        let sentence = error.to_string();
        Self::from(Facts {
            line,
            column,
            offset: line.map(|_| error.offset()),
            cause: JsonCause::read(before_position(&sentence, error.line(), error.column())),
            ..Facts::bare(kind)
        })
        .with_cause_for_kind()
    }

    /// The one conversion from a `serde_json` error. Its text, which can
    /// quote a refused value, is read for the cause and dropped.
    pub(crate) fn from_serde_json(error: serde_json::Error) -> Self {
        let kind = match error.classify() {
            serde_json::error::Category::Syntax => JsonErrorKind::Syntax,
            serde_json::error::Category::Eof => JsonErrorKind::UnexpectedEnd,
            serde_json::error::Category::Data => JsonErrorKind::Data,
            serde_json::error::Category::Io => JsonErrorKind::Io,
        };
        let line = non_zero(error.line());
        let column = if line.is_some() {
            non_zero(error.column())
        } else {
            None
        };
        let sentence = error.to_string();
        Self::from(Facts {
            line,
            column,
            cause: JsonCause::read(before_position(&sentence, error.line(), error.column())),
            ..Facts::bare(kind)
        })
        .with_cause_for_kind()
    }
}

fn non_zero(value: usize) -> Option<usize> {
    (value != 0).then_some(value)
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.kind.describe())?;
        match self.0.kind {
            JsonErrorKind::TooLarge => {
                if let (Some(actual), Some(limit)) = (self.0.actual, self.0.limit) {
                    write!(f, " ({actual} bytes, limit {limit})")?;
                }
            }
            JsonErrorKind::TooDeep => {
                if let Some(limit) = self.0.limit {
                    write!(f, " (limit {limit} levels)")?;
                }
            }
            JsonErrorKind::TooMany => match (self.0.limit, self.0.count_limit) {
                (Some(limit), Some(CountLimit::PerContainer)) => {
                    write!(f, " (limit {limit} items in one array or object)")?
                }
                (Some(limit), Some(CountLimit::Total)) => {
                    write!(f, " (limit {limit} items in the document)")?
                }
                _ => {}
            },
            JsonErrorKind::Data => {
                if let Some(shape) = self.0.stream_shape {
                    write!(f, " ({})", shape.describe())?;
                }
            }
            JsonErrorKind::Syntax
            | JsonErrorKind::UnexpectedEnd
            | JsonErrorKind::InvalidUtf8
            | JsonErrorKind::Io => {}
        }
        match (self.0.line, self.0.column, self.0.offset) {
            (Some(line), Some(column), _) => write!(f, " at line {line} column {column}")?,
            (_, _, Some(offset)) => write!(f, " at byte {offset}")?,
            _ => {}
        }
        if let Some(cause) = &self.0.cause {
            write!(f, ": {cause}")?;
        }
        match &self.0.source {
            Some(Source::Io(source)) => write!(f, ": {source}")?,
            Some(Source::Utf8(source)) => write!(f, ": {source}")?,
            None => {}
        }
        Ok(())
    }
}

impl StdError for JsonError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match &self.0.source {
            Some(Source::Io(source)) => Some(source),
            Some(Source::Utf8(source)) => Some(source),
            None => None,
        }
    }
}

/// For callers that report an `io::Result`. A writer failure comes back as
/// the writer's own error, kind and all; every other failure is
/// `io::ErrorKind::InvalidData` carrying the `JsonError`, the same split
/// `serde_json` makes.
impl From<JsonError> for io::Error {
    fn from(error: JsonError) -> Self {
        match error.0.source {
            Some(Source::Io(source)) => source,
            Some(Source::Utf8(_)) | None => io::Error::new(io::ErrorKind::InvalidData, error),
        }
    }
}
