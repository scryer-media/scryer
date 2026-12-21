use std::error::Error as StdError;
use std::fmt;

/// Why a JSON decode or encode failed. Closed: match it exhaustively.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JsonErrorKind {
    /// The input is not syntactically valid JSON, including trailing
    /// characters after the value.
    Syntax,
    /// The input ended before the value was complete.
    UnexpectedEnd,
    /// Valid JSON that does not fit the target type: wrong type, missing or
    /// duplicate field, unknown variant, number out of range.
    Data,
    /// The input is larger than [`Limits::max_bytes`](super::Limits::max_bytes).
    /// Checked before parsing.
    TooLarge,
    /// Arrays and objects nest deeper than
    /// [`Limits::max_depth`](super::Limits::max_depth).
    TooDeep,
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
            Self::InvalidUtf8 => "JSON input is not valid UTF-8",
            Self::Io => "JSON stream I/O failed",
        }
    }
}

/// A failed JSON decode or encode.
///
/// Branch on [`kind`](Self::kind). Position and limit facts have their own
/// accessors; `Display` is for logs and people only.
#[derive(Debug)]
pub struct JsonError {
    kind: JsonErrorKind,
    line: Option<usize>,
    column: Option<usize>,
    offset: Option<usize>,
    limit: Option<usize>,
    actual: Option<usize>,
    source: Option<Box<dyn StdError + Send + Sync + 'static>>,
}

impl JsonError {
    fn bare(kind: JsonErrorKind) -> Self {
        Self {
            kind,
            line: None,
            column: None,
            offset: None,
            limit: None,
            actual: None,
            source: None,
        }
    }

    /// The cause. Closed enum; match it exhaustively.
    pub fn kind(&self) -> JsonErrorKind {
        self.kind
    }

    /// One-based line of the error, when the parser reported one.
    pub fn line(&self) -> Option<usize> {
        self.line
    }

    /// One-based column of the error, when the parser reported one.
    pub fn column(&self) -> Option<usize> {
        self.column
    }

    /// Byte offset of the error from the start of the input, when known.
    pub fn offset(&self) -> Option<usize> {
        self.offset
    }

    /// The bound that was exceeded, for [`JsonErrorKind::TooLarge`]
    /// (bytes) and [`JsonErrorKind::TooDeep`] (levels).
    pub fn limit(&self) -> Option<usize> {
        self.limit
    }

    /// The input size in bytes, for [`JsonErrorKind::TooLarge`].
    pub fn actual(&self) -> Option<usize> {
        self.actual
    }

    pub(crate) fn too_large(actual: usize, limit: usize) -> Self {
        Self {
            limit: Some(limit),
            actual: Some(actual),
            ..Self::bare(JsonErrorKind::TooLarge)
        }
    }

    pub(crate) fn too_deep(limit: usize, line: Option<usize>, column: Option<usize>) -> Self {
        Self {
            limit: Some(limit),
            line,
            column,
            ..Self::bare(JsonErrorKind::TooDeep)
        }
    }

    pub(crate) fn invalid_utf8(error: std::str::Utf8Error) -> Self {
        Self {
            offset: Some(error.valid_up_to()),
            source: Some(Box::new(error)),
            ..Self::bare(JsonErrorKind::InvalidUtf8)
        }
    }

    /// The one conversion from a `sonic-rs` error.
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
        Self {
            line,
            column,
            offset: line.map(|_| error.offset()),
            source: Some(Box::new(error)),
            ..Self::bare(kind)
        }
    }

    /// The one conversion from a `serde_json` error.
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
        Self {
            line,
            column,
            source: Some(Box::new(error)),
            ..Self::bare(kind)
        }
    }
}

fn non_zero(value: usize) -> Option<usize> {
    (value != 0).then_some(value)
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kind.describe())?;
        match self.kind {
            JsonErrorKind::TooLarge => {
                if let (Some(actual), Some(limit)) = (self.actual, self.limit) {
                    write!(f, " ({actual} bytes, limit {limit})")?;
                }
            }
            JsonErrorKind::TooDeep => {
                if let Some(limit) = self.limit {
                    write!(f, " (limit {limit} levels)")?;
                }
            }
            JsonErrorKind::Syntax
            | JsonErrorKind::UnexpectedEnd
            | JsonErrorKind::Data
            | JsonErrorKind::InvalidUtf8
            | JsonErrorKind::Io => {}
        }
        match (self.line, self.column, self.offset) {
            (Some(line), Some(column), _) => write!(f, " at line {line} column {column}")?,
            (_, _, Some(offset)) => write!(f, " at byte {offset}")?,
            _ => {}
        }
        if let Some(source) = &self.source {
            write!(f, ": {source}")?;
        }
        Ok(())
    }
}

impl StdError for JsonError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn StdError + 'static))
    }
}
