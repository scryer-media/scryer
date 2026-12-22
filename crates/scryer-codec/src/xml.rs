//! XML through `quick-xml`, in the one configuration the project uses.
//!
//! # Reader configuration
//!
//! [`reader`], [`ns_reader`] and [`reader_bounded`] all apply
//! [`configure`]:
//!
//! | setting | value | why |
//! |---|---|---|
//! | `trim_text_start`, `trim_text_end` | `false` | Lossless. Trimming drops whitespace-only text events and edge whitespace a caller may need; a caller that wants trimmed text trims the `&str` it gets, which costs nothing. |
//! | `expand_empty_elements` | `false` | `<a/>` arrives as `Event::Empty`, not `Start` + `End`. Handle `Empty` wherever `Start` is handled. |
//! | `check_end_names` | `true` | A closing tag must match its opening tag, so `End` pairs with `Start` and depth tracking is exact. |
//! | `allow_unmatched_ends` | `false` | A stray closing tag is an error. |
//! | `allow_dangling_amp` | `false` | A bare `&` is an error. |
//! | `check_comments` | `false` | `--` inside a comment is tolerated: comments carry no data, and NFO and feed producers emit them. |
//! | `trim_markup_names_in_closing_tags` | `true` | `</a >` closes `<a>`. |
//!
//! # Text in `quick-xml` 0.42
//!
//! Text events never contain `&` or `<`: each entity or character reference
//! arrives as its own `Event::GeneralRef`. Use [`text_content`] for `Text`,
//! [`cdata_content`] for `CData`, and [`resolve_ref`] for `GeneralRef`. All
//! borrow from the input when nothing needs changing.
//!
//! # Depth
//!
//! The `quick-xml` reader is iterative, so nesting depth never grows the
//! stack. [`reader_bounded`] still bounds it for callers that build a
//! structure per level.

use std::borrow::Cow;
use std::error::Error as StdError;
use std::fmt;
use std::io;

use quick_xml::errors::{IllFormedError, SyntaxError};
use quick_xml::escape::{EscapeError, ParseCharRefError};
use quick_xml::events::attributes::{AttrError, Attribute};
use quick_xml::events::{BytesCData, BytesRef, BytesText, Event};
use quick_xml::name::{NamespaceError, QName};
use quick_xml::reader::{Config, Span};
use quick_xml::{NsReader, Reader, XmlVersion};

/// Bounds applied to one XML document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Largest accepted document in bytes, checked before reading starts.
    pub max_bytes: usize,
    /// Deepest accepted element nesting, counting the root element as
    /// level 1.
    pub max_depth: usize,
}

impl Limits {
    /// 256 MiB and 256 levels: far above any feed, capability document, NFO
    /// or media-server reply Scryer reads, there only to stop a hostile or
    /// broken peer.
    pub const DEFAULT: Self = Self {
        max_bytes: 256 * 1024 * 1024,
        max_depth: 256,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Apply the project's one reader configuration. See the module docs.
pub fn configure(config: &mut Config) {
    config.trim_text(false);
    config.expand_empty_elements = false;
    config.check_end_names = true;
    config.allow_unmatched_ends = false;
    config.allow_dangling_amp = false;
    config.check_comments = false;
    config.trim_markup_names_in_closing_tags = true;
}

/// A reader over `bytes` in the project configuration. Events borrow from
/// `bytes`. No size or depth bound; prefer [`reader_bounded`] for untrusted
/// input.
pub fn reader(bytes: &[u8]) -> Reader<&[u8]> {
    let mut reader = Reader::from_reader(bytes);
    configure(reader.config_mut());
    reader
}

/// A namespace-resolving reader over `bytes` in the project configuration.
/// No size or depth bound; check `bytes.len()` against a limit first for
/// untrusted input.
pub fn ns_reader(bytes: &[u8]) -> NsReader<&[u8]> {
    let mut reader = NsReader::from_reader(bytes);
    configure(reader.config_mut());
    reader
}

/// A reader over `bytes` within `limits`. The size is checked here, before
/// any parsing; depth is checked on every `Start` event.
pub fn reader_bounded(bytes: &[u8], limits: Limits) -> Result<BoundedReader<'_>, XmlError> {
    if bytes.len() > limits.max_bytes {
        return Err(XmlError {
            limit: Some(limits.max_bytes),
            actual: Some(bytes.len()),
            ..XmlError::bare(XmlErrorKind::TooLarge)
        });
    }
    Ok(BoundedReader {
        inner: reader(bytes),
        max_depth: limits.max_depth,
        depth: 0,
    })
}

/// A slice reader that enforces a nesting bound and returns [`XmlError`].
pub struct BoundedReader<'a> {
    inner: Reader<&'a [u8]>,
    max_depth: usize,
    depth: usize,
}

impl<'a> BoundedReader<'a> {
    /// The next event. A `Start` past the depth limit is
    /// [`XmlErrorKind::TooDeep`].
    pub fn read_event(&mut self) -> Result<Event<'a>, XmlError> {
        let event = self
            .inner
            .read_event()
            .map_err(|error| XmlError::from_quick_xml(error, Some(self.inner.error_position())))?;
        match &event {
            Event::Start(_) => {
                self.depth += 1;
                if self.depth > self.max_depth {
                    return Err(XmlError {
                        limit: Some(self.max_depth),
                        offset: Some(self.inner.buffer_position()),
                        ..XmlError::bare(XmlErrorKind::TooDeep)
                    });
                }
            }
            Event::End(_) => self.depth = self.depth.saturating_sub(1),
            Event::Empty(_)
            | Event::Text(_)
            | Event::CData(_)
            | Event::Comment(_)
            | Event::Decl(_)
            | Event::PI(_)
            | Event::DocType(_)
            | Event::GeneralRef(_)
            | Event::Eof => {}
        }
        Ok(event)
    }

    /// Skip to the end of the element whose `Start` was just read; see
    /// `quick_xml::Reader::read_to_end`. Closes that element's level.
    pub fn read_to_end(&mut self, end: QName<'_>) -> Result<Span, XmlError> {
        let span = self
            .inner
            .read_to_end(end)
            .map_err(|error| XmlError::from_quick_xml(error, Some(self.inner.error_position())))?;
        self.depth = self.depth.saturating_sub(1);
        Ok(span)
    }

    /// The raw text up to the end of the element whose `Start` was just
    /// read; see `quick_xml::Reader::read_text`. Closes that element's level.
    pub fn read_text(&mut self, end: QName<'_>) -> Result<BytesText<'a>, XmlError> {
        let text = self
            .inner
            .read_text(end)
            .map_err(|error| XmlError::from_quick_xml(error, Some(self.inner.error_position())))?;
        self.depth = self.depth.saturating_sub(1);
        Ok(text)
    }

    /// Elements currently open.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Bytes consumed so far.
    pub fn buffer_position(&self) -> u64 {
        self.inner.buffer_position()
    }

    /// The underlying reader, for read-only queries.
    pub fn get_ref(&self) -> &Reader<&'a [u8]> {
        &self.inner
    }
}

/// Text of a `Text` event with XML 1.0 line-end normalization. Borrowed
/// unless the text holds a `\r`.
pub fn text_content<'a>(text: &BytesText<'a>) -> Cow<'a, str> {
    text.xml10_content()
}

/// Content of a `CData` event with XML 1.0 line-end normalization. Borrowed
/// unless the content holds a `\r`.
pub fn cdata_content<'a>(cdata: &BytesCData<'a>) -> Cow<'a, str> {
    cdata.xml10_content()
}

/// What a `GeneralRef` event stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference {
    /// A character reference such as `&#233;` or `&#x00E9;`.
    Char(char),
    /// One of the five predefined entities (`&amp;`, `&lt;`, `&gt;`,
    /// `&apos;`, `&quot;`).
    Predefined(&'static str),
}

impl Reference {
    /// Append the referenced text to `out`.
    pub fn push_to(self, out: &mut String) {
        match self {
            Self::Char(ch) => out.push(ch),
            Self::Predefined(text) => out.push_str(text),
        }
    }
}

/// Resolve a `GeneralRef` event. An entity that is neither a character
/// reference nor predefined is [`XmlErrorKind::Escape`].
pub fn resolve_ref(reference: &BytesRef<'_>) -> Result<Reference, XmlError> {
    if let Some(ch) = reference
        .resolve_char_ref()
        .map_err(|error| XmlError::from_quick_xml(error, None))?
    {
        return Ok(Reference::Char(ch));
    }
    let name: &str = reference;
    match quick_xml::escape::resolve_predefined_entity(name) {
        Some(text) => Ok(Reference::Predefined(text)),
        None => Err(XmlError {
            cause: Some(XmlCause::UnknownEntity),
            ..XmlError::bare(XmlErrorKind::Escape)
        }),
    }
}

/// Unescape raw markup text holding entity references (for example from
/// `read_text`). Borrowed when there is nothing to unescape.
pub fn unescape(raw: &str) -> Result<Cow<'_, str>, XmlError> {
    quick_xml::escape::unescape(raw)
        .map_err(|error| XmlError::from_quick_xml(quick_xml::Error::Escape(error), None))
}

/// An attribute's value, unescaped and normalized as XML 1.0 requires.
/// Borrowed when nothing needs changing.
pub fn attr_value<'a>(attribute: &Attribute<'a>) -> Result<Cow<'a, str>, XmlError> {
    attribute
        .normalized_value(XmlVersion::Implicit1_0)
        .map_err(|error| XmlError::from_quick_xml(error, None))
}

/// Why an XML read failed. Closed: match it exhaustively.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum XmlErrorKind {
    /// Not XML: an unclosed tag, comment, CDATA section or similar.
    Syntax,
    /// Not well-formed: a mismatched or missing closing tag, a bad
    /// declaration, a dangling `&`.
    IllFormed,
    /// A malformed attribute.
    Attribute,
    /// An unknown entity or invalid character reference.
    Escape,
    /// The document is not valid UTF-8.
    InvalidUtf8,
    /// An unknown or misbound namespace prefix.
    Namespace,
    /// The document is larger than [`Limits::max_bytes`]. Checked before
    /// reading.
    TooLarge,
    /// Elements nest deeper than [`Limits::max_depth`].
    TooDeep,
    /// Reading the underlying stream failed.
    Io,
}

impl XmlErrorKind {
    fn describe(self) -> &'static str {
        match self {
            Self::Syntax => "invalid XML syntax",
            Self::IllFormed => "XML is not well-formed",
            Self::Attribute => "malformed XML attribute",
            Self::Escape => "invalid XML entity or character reference",
            Self::InvalidUtf8 => "XML is not valid UTF-8",
            Self::Namespace => "invalid XML namespace",
            Self::TooLarge => "XML document is larger than the limit",
            Self::TooDeep => "XML nests deeper than the limit",
            Self::Io => "XML stream I/O failed",
        }
    }
}

/// What was wrong, in more detail than [`XmlErrorKind`]. Holds nothing from
/// the document: no element, attribute, entity or prefix name, and no
/// character code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XmlCause {
    /// A construct the document ends inside of.
    Syntax(SyntaxError),
    /// A malformed attribute; positions are relative to its tag.
    Attribute(AttrError),
    /// The XML declaration does not start with a `version`.
    MissingDeclVersion,
    /// The XML declaration names a version other than 1.0 or 1.1.
    UnknownVersion,
    /// A `<!DOCTYPE>` without a name.
    MissingDoctypeName,
    /// The document ends before an element is closed.
    MissingEndTag,
    /// A closing tag with no element open.
    UnmatchedEndTag,
    /// A closing tag for another element than the open one.
    MismatchedEndTag,
    /// `--` inside a comment.
    DoubleHyphenInComment,
    /// A `&` with no `;` after it.
    UnclosedReference,
    /// An entity that is not one of the five predefined ones.
    UnknownEntity,
    /// A character reference that is not a number, or not a character XML
    /// allows.
    InvalidCharacterReference,
    /// Entities that expand into too many others.
    TooManyNestedEntities,
    /// A namespace prefix nothing declares.
    UnknownPrefix,
    /// A namespace binding the standard reserves.
    ReservedNamespace,
    /// More namespace bindings than the reader accepts.
    TooManyNamespaces,
    /// Deeper nesting than the namespace reader accepts.
    NamespacesTooDeep,
    /// The stream's error kind.
    Io(io::ErrorKind),
}

impl XmlCause {
    fn from_quick_xml(error: quick_xml::Error) -> Option<Self> {
        Some(match error {
            quick_xml::Error::Io(error) => Self::Io(error.kind()),
            quick_xml::Error::Syntax(error) => Self::Syntax(error),
            quick_xml::Error::InvalidAttr(error) => Self::Attribute(error),
            // The kind already says all there is.
            quick_xml::Error::Encoding(_) => return None,
            quick_xml::Error::IllFormed(error) => match error {
                IllFormedError::MissingDeclVersion(_) => Self::MissingDeclVersion,
                IllFormedError::UnknownVersion => Self::UnknownVersion,
                IllFormedError::MissingDoctypeName => Self::MissingDoctypeName,
                IllFormedError::MissingEndTag(_) => Self::MissingEndTag,
                IllFormedError::UnmatchedEndTag(_) => Self::UnmatchedEndTag,
                IllFormedError::MismatchedEndTag { .. } => Self::MismatchedEndTag,
                IllFormedError::DoubleHyphenInComment => Self::DoubleHyphenInComment,
                IllFormedError::UnclosedReference => Self::UnclosedReference,
            },
            quick_xml::Error::Escape(error) => match error {
                EscapeError::UnrecognizedEntity(..) => Self::UnknownEntity,
                EscapeError::UnterminatedEntity(_) => Self::UnclosedReference,
                EscapeError::InvalidCharRef(
                    ParseCharRefError::UnexpectedSign
                    | ParseCharRefError::InvalidNumber(_)
                    | ParseCharRefError::InvalidCodepoint(_)
                    | ParseCharRefError::IllegalCharacter(_),
                ) => Self::InvalidCharacterReference,
                EscapeError::TooManyNestedEntities => Self::TooManyNestedEntities,
            },
            quick_xml::Error::Namespace(error) => match error {
                NamespaceError::UnknownPrefix(_) => Self::UnknownPrefix,
                NamespaceError::InvalidXmlPrefixBind(_)
                | NamespaceError::InvalidXmlnsPrefixBind(_)
                | NamespaceError::InvalidPrefixForXml(_)
                | NamespaceError::InvalidPrefixForXmlns(_) => Self::ReservedNamespace,
                NamespaceError::TooManyBindings(_) => Self::TooManyNamespaces,
                NamespaceError::TooDeeplyNested(_) => Self::NamespacesTooDeep,
            },
        })
    }
}

impl fmt::Display for XmlCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Syntax(error) => return error.fmt(f),
            Self::Attribute(error) => return error.fmt(f),
            Self::Io(kind) => return kind.fmt(f),
            Self::MissingDeclVersion => "the XML declaration does not start with `version`",
            Self::UnknownVersion => "the XML version is neither 1.0 nor 1.1",
            Self::MissingDoctypeName => "`<!DOCTYPE>` has no name",
            Self::MissingEndTag => "an element is not closed before the end of input",
            Self::UnmatchedEndTag => "a closing tag has no open element",
            Self::MismatchedEndTag => "a closing tag does not match the open element",
            Self::DoubleHyphenInComment => "`--` inside a comment",
            Self::UnclosedReference => "`&` is not followed by a `;`",
            Self::UnknownEntity => "unknown entity",
            Self::InvalidCharacterReference => "invalid character reference",
            Self::TooManyNestedEntities => "too many nested entities",
            Self::UnknownPrefix => "unknown namespace prefix",
            Self::ReservedNamespace => "a reserved namespace is bound again",
            Self::TooManyNamespaces => "too many namespace bindings",
            Self::NamespacesTooDeep => "elements nest too deeply",
        })
    }
}

/// A failed XML read. Branch on [`kind`](Self::kind); `Display` is for logs
/// and people only.
///
/// Nothing in it comes from the document. `quick-xml`'s own errors name the
/// tags and entities they stumble on, so none of them is kept;
/// [`cause`](Self::cause) says what was wrong instead. An error is safe to
/// log and to show.
#[derive(Debug)]
pub struct XmlError {
    kind: XmlErrorKind,
    offset: Option<u64>,
    limit: Option<usize>,
    actual: Option<usize>,
    cause: Option<XmlCause>,
}

impl XmlError {
    fn bare(kind: XmlErrorKind) -> Self {
        Self {
            kind,
            offset: None,
            limit: None,
            actual: None,
            cause: None,
        }
    }

    /// The one conversion from a `quick-xml` error. `offset` is the byte
    /// position the reader reported (`Reader::error_position`), when known.
    pub fn from_quick_xml(error: quick_xml::Error, offset: Option<u64>) -> Self {
        let kind = match &error {
            quick_xml::Error::Io(_) => XmlErrorKind::Io,
            quick_xml::Error::Syntax(_) => XmlErrorKind::Syntax,
            quick_xml::Error::IllFormed(_) => XmlErrorKind::IllFormed,
            quick_xml::Error::InvalidAttr(_) => XmlErrorKind::Attribute,
            quick_xml::Error::Encoding(_) => XmlErrorKind::InvalidUtf8,
            quick_xml::Error::Escape(_) => XmlErrorKind::Escape,
            quick_xml::Error::Namespace(_) => XmlErrorKind::Namespace,
        };
        Self {
            offset,
            cause: XmlCause::from_quick_xml(error),
            ..Self::bare(kind)
        }
    }

    /// The cause. Closed enum; match it exhaustively.
    pub fn kind(&self) -> XmlErrorKind {
        self.kind
    }

    /// What was wrong, when more is known than the kind says.
    pub fn cause(&self) -> Option<&XmlCause> {
        self.cause.as_ref()
    }

    /// Byte offset of the error from the start of the document, when known.
    pub fn offset(&self) -> Option<u64> {
        self.offset
    }

    /// The bound that was exceeded, for [`XmlErrorKind::TooLarge`] (bytes)
    /// and [`XmlErrorKind::TooDeep`] (levels).
    pub fn limit(&self) -> Option<usize> {
        self.limit
    }

    /// The document size in bytes, for [`XmlErrorKind::TooLarge`].
    pub fn actual(&self) -> Option<usize> {
        self.actual
    }
}

impl From<quick_xml::Error> for XmlError {
    fn from(error: quick_xml::Error) -> Self {
        Self::from_quick_xml(error, None)
    }
}

impl From<AttrError> for XmlError {
    fn from(error: AttrError) -> Self {
        Self {
            cause: Some(XmlCause::Attribute(error)),
            ..Self::bare(XmlErrorKind::Attribute)
        }
    }
}

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kind.describe())?;
        match self.kind {
            XmlErrorKind::TooLarge => {
                if let (Some(actual), Some(limit)) = (self.actual, self.limit) {
                    write!(f, " ({actual} bytes, limit {limit})")?;
                }
            }
            XmlErrorKind::TooDeep => {
                if let Some(limit) = self.limit {
                    write!(f, " (limit {limit} levels)")?;
                }
            }
            XmlErrorKind::Syntax
            | XmlErrorKind::IllFormed
            | XmlErrorKind::Attribute
            | XmlErrorKind::Escape
            | XmlErrorKind::InvalidUtf8
            | XmlErrorKind::Namespace
            | XmlErrorKind::Io => {}
        }
        if let Some(offset) = self.offset {
            write!(f, " at byte {offset}")?;
        }
        if let Some(cause) = &self.cause {
            write!(f, ": {cause}")?;
        }
        Ok(())
    }
}

impl StdError for XmlError {}
