//! One read of a Newznab or Torznab response body.
//!
//! A body is read exactly once. That one traversal yields the releases, the
//! number of items the page held, the API limits, any provider error or
//! account status the document carries (wherever it appears) and whether the
//! document was complete. Callers decide from the [`ParsedFeed`]; nothing
//! downstream reads the body again.

use std::borrow::Cow;
use std::fmt;

use quick_xml::events::Event;
use scryer_codec::json::JsonError;
use scryer_codec::xml::XmlError;
use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};

use super::*;

/// Rate limit metadata returned by Newznab indexers in `<limits>` elements.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ApiLimits {
    pub(crate) api_current: Option<u32>,
    pub(crate) api_max: Option<u32>,
    pub(crate) grab_current: Option<u32>,
    pub(crate) grab_max: Option<u32>,
}

/// What a caller asks one read to keep.
#[derive(Clone, Copy)]
pub(crate) struct FeedOptions<'a> {
    /// Results kept; items beyond it are still read, validated and counted.
    pub(crate) limit: usize,
    pub(crate) extract: MetadataExtractor,
    pub(crate) profile: Option<&'a PluginNewznabProfile>,
    /// Also build the releases past the limit, into [`FeedPage::overflow`],
    /// for a caller that judges the whole answer before keeping one page.
    pub(crate) keep_overflow: bool,
}

/// Items read between two checks of a [`ReadProbe`].
const PROBE_EVERY_ITEMS: usize = 256;

/// What a long read asks, every [`PROBE_EVERY_ITEMS`] items, to learn
/// whether to stop.
pub(crate) trait ReadProbe {
    /// What a stopped read returns.
    type Stop;
    fn check(&self) -> Result<(), Self::Stop>;
}

/// A read nothing stops.
pub(crate) struct Unstoppable;

impl ReadProbe for Unstoppable {
    type Stop = std::convert::Infallible;

    fn check(&self) -> Result<(), Self::Stop> {
        Ok(())
    }
}

/// A read that stops once `0` names a reason to. Nothing it read is kept.
pub(crate) struct StopWhen<'a>(pub(crate) &'a dyn Fn() -> Option<ReadStop>);

impl ReadProbe for StopWhen<'_> {
    type Stop = ReadStop;

    fn check(&self) -> Result<(), Self::Stop> {
        (self.0)().map_or(Ok(()), Err)
    }
}

/// Ask `probe` after every [`PROBE_EVERY_ITEMS`]th item.
fn probe_after_item<P: ReadProbe>(probe: &P, items_read: usize) -> Result<(), P::Stop> {
    if items_read.is_multiple_of(PROBE_EVERY_ITEMS) {
        probe.check()
    } else {
        Ok(())
    }
}

/// `body` past a leading byte order mark, which carries no content.
fn without_byte_order_mark(body: &str) -> &str {
    body.trim_start().strip_prefix('\u{feff}').unwrap_or(body)
}

/// Whether an element name says `error`, whatever its case or namespace
/// prefix.
fn is_error_name(qualified_name: &str) -> bool {
    let local = qualified_name
        .rsplit_once(':')
        .map_or(qualified_name, |(_, local)| local);
    local.eq_ignore_ascii_case("error")
}

/// Whether `document` opens with an `error` element, in any spelling
/// [`is_error_name`] accepts.
fn opens_with_error(document: &str) -> bool {
    document.strip_prefix('<').is_some_and(|rest| {
        rest.split(|c: char| c.is_whitespace() || matches!(c, '/' | '>'))
            .next()
            .is_some_and(is_error_name)
    })
}

/// The wire format a body is read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FeedFormat {
    Xml,
    Json,
}

impl FeedFormat {
    /// XML when the document starts like one of the Newznab XML answers,
    /// JSON otherwise.
    pub(crate) fn detect(body: &str) -> Self {
        let trimmed = without_byte_order_mark(body).trim_start();
        if trimmed.starts_with("<?xml")
            || trimmed.starts_with("<rss")
            || trimmed.starts_with("<error")
            || opens_with_error(trimmed)
        {
            Self::Xml
        } else {
            Self::Json
        }
    }

    /// XML for any markup at all, JSON otherwise: how a refused request's
    /// body is searched for the provider's error.
    pub(crate) fn detect_markup(body: &str) -> Self {
        if without_byte_order_mark(body).trim_start().starts_with('<') {
            Self::Xml
        } else {
            Self::Json
        }
    }
}

/// An `<error code=".." description=".."/>` element, or an account status the
/// provider reports as failing, exactly as the provider wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProviderError {
    pub(crate) code: String,
    pub(crate) description: String,
}

impl ProviderError {
    fn from_parts(code: Option<String>, description: Option<String>) -> Self {
        Self {
            code: code.unwrap_or_else(|| "unknown".into()),
            description: description.unwrap_or_else(|| "unknown".into()),
        }
    }

    /// An account status that reports a failure, classified once here.
    pub(crate) fn from_account_status(status: &str) -> Option<Self> {
        let status = status.trim();
        if status.is_empty() {
            return None;
        }
        let lower = status.to_ascii_lowercase();
        if lower.contains("invalid") && lower.contains("key") {
            Some(Self {
                code: "100".to_string(),
                description: status.to_string(),
            })
        } else if lower.contains("error") || lower.contains("denied") || lower.contains("disabled")
        {
            Some(Self {
                code: "unknown".to_string(),
                description: status.to_string(),
            })
        } else {
            None
        }
    }
}

/// The releases of one page that was read completely.
#[derive(Debug, Default)]
pub(crate) struct FeedPage {
    pub(crate) results: Vec<SearchResult>,
    pub(crate) limits: ApiLimits,
    /// Items the page held, titled or not, including those past the limit.
    pub(crate) item_count: usize,
    /// Releases past the limit, built only when the read asked for them.
    pub(crate) overflow: Vec<SearchResult>,
}

/// Why a body could not be read as a feed.
#[derive(Debug)]
pub(crate) enum FeedFailureDetail {
    /// The body is an HTML page or not the format it claims.
    IncompatibleFormat,
    /// The first XML element is not `rss`.
    UnexpectedXmlRoot(String),
    /// The XML document ended without its `rss` and `channel` elements.
    MissingXmlStructure,
    /// The XML reader rejected the document.
    Xml(XmlError),
    /// The JSON document has no `channel`.
    MissingJsonChannel,
    /// The JSON document's `channel` is null.
    NullJsonChannel,
    /// The JSON document's `channel` is an array, a string or another value
    /// that holds no items.
    JsonChannelNotAnObject,
    /// The JSON decoder rejected the document.
    Json(JsonError),
    /// The body is larger than a feed read accepts; nothing of it was read.
    TooLarge { bytes: usize, max_bytes: usize },
}

impl fmt::Display for FeedFailureDetail {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IncompatibleFormat => {
                formatter.write_str("Newznab endpoint returned an incompatible response format")
            }
            Self::UnexpectedXmlRoot(root) => write!(
                formatter,
                "invalid Newznab XML feed root: expected rss, found {root}"
            ),
            Self::MissingXmlStructure => {
                formatter.write_str("invalid Newznab XML feed: missing rss/channel root")
            }
            Self::Xml(error) => write!(formatter, "invalid Newznab XML feed: {error}"),
            Self::MissingJsonChannel | Self::NullJsonChannel => {
                formatter.write_str("invalid Newznab JSON feed: missing channel root")
            }
            Self::JsonChannelNotAnObject => {
                formatter.write_str("invalid Newznab JSON feed: channel is not an object")
            }
            Self::Json(error) => write!(formatter, "invalid Newznab JSON feed: {error}"),
            Self::TooLarge { bytes, max_bytes } => write!(
                formatter,
                "Newznab response of {bytes} bytes exceeds the {max_bytes}-byte feed limit"
            ),
        }
    }
}

impl FeedFailureDetail {
    /// Whether a JSON document that failed this way still says it offers no
    /// releases: it is complete, and its `channel` holds nothing.
    fn json_offers_nothing(&self) -> bool {
        match self {
            Self::NullJsonChannel | Self::JsonChannelNotAnObject => true,
            Self::IncompatibleFormat
            | Self::UnexpectedXmlRoot(_)
            | Self::MissingXmlStructure
            | Self::Xml(_)
            | Self::MissingJsonChannel
            | Self::Json(_)
            | Self::TooLarge { .. } => false,
        }
    }
}

/// A body that could not be read as a feed, with the kind the host reports.
#[derive(Debug)]
pub(crate) struct FeedFailure {
    pub(crate) kind: IndexerSearchInvalidResponseKind,
    pub(crate) detail: FeedFailureDetail,
}

impl fmt::Display for FeedFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.detail.fmt(formatter)
    }
}

/// Everything one read of a body found.
#[derive(Debug)]
pub(crate) struct ParsedFeed {
    /// The first provider error the document carries, wherever it appears.
    pub(crate) provider_error: Option<ProviderError>,
    pub(crate) page: Result<FeedPage, FeedFailure>,
    /// Whether the answer offers no releases at all: a JSON document whose
    /// channel has no items or is not an object, a markup document with no `item` element, or a
    /// body that is neither. A search tier with such an answer falls back to
    /// the next one.
    pub(crate) looks_empty: bool,
}

impl ParsedFeed {
    /// A successful page with no items, for a search that sent no request.
    pub(crate) fn empty() -> Self {
        Self {
            provider_error: None,
            page: Ok(FeedPage::default()),
            looks_empty: true,
        }
    }

    /// Release the releases kept past the limit, leaving the page as a
    /// limited read would have produced it.
    pub(crate) fn drop_overflow(&mut self) {
        if let Ok(page) = &mut self.page {
            page.overflow = Vec::new();
        }
    }
}

/// Read `body` once, in the format it starts like.
pub(crate) fn parse_feed(body: &str, options: FeedOptions<'_>) -> ParsedFeed {
    parse_feed_as(body, FeedFormat::detect(body), options)
}

/// Read `body` once, in the format it starts like, stopping when `probe`
/// says to.
pub(crate) fn parse_feed_probed<P: ReadProbe>(
    body: &str,
    options: FeedOptions<'_>,
    probe: &P,
) -> Result<ParsedFeed, P::Stop> {
    parse_feed_as_probed(body, FeedFormat::detect(body), options, probe)
}

/// The provider error a body carries, read as `format`, without building
/// any release.
pub(crate) fn provider_error_of(body: &str, format: FeedFormat) -> Option<ProviderError> {
    let options = FeedOptions {
        limit: 0,
        extract: extract_base_metadata,
        profile: None,
        keep_overflow: false,
    };
    parse_feed_as(body, format, options).provider_error
}

/// Read `body` once as `format`.
pub(crate) fn parse_feed_as(
    body: &str,
    format: FeedFormat,
    options: FeedOptions<'_>,
) -> ParsedFeed {
    let Ok(parsed) = parse_feed_as_probed(body, format, options, &Unstoppable);
    parsed
}

fn parse_feed_as_probed<P: ReadProbe>(
    body: &str,
    format: FeedFormat,
    options: FeedOptions<'_>,
    probe: &P,
) -> Result<ParsedFeed, P::Stop> {
    let body = without_byte_order_mark(body);
    let trimmed = body.trim_start();
    let incompatible = trimmed.starts_with("<!DOCTYPE html")
        || trimmed.starts_with("<html")
        || (format == FeedFormat::Json && !trimmed.starts_with('{'));
    // Bounded before any parsing, whatever capped the transfer.
    let max_bytes = match format {
        FeedFormat::Xml => crate::codec::FEED_XML_LIMITS.max_bytes,
        FeedFormat::Json => crate::codec::FEED_JSON_LIMITS.max_bytes,
    };
    if body.len() > max_bytes {
        return Ok(ParsedFeed {
            provider_error: None,
            page: Err(FeedFailure {
                kind: IndexerSearchInvalidResponseKind::MalformedBody,
                detail: FeedFailureDetail::TooLarge {
                    bytes: body.len(),
                    max_bytes,
                },
            }),
            looks_empty: false,
        });
    }
    let (provider_error, page) = match format {
        FeedFormat::Xml => read_xml(body, options, probe)?,
        FeedFormat::Json => read_json(body, options, probe)?,
    };
    let looks_empty = if trimmed.starts_with('{') {
        match &page {
            Ok(page) => page.item_count == 0,
            Err(detail) => detail.json_offers_nothing(),
        }
    } else if trimmed.starts_with('<') {
        // Over the whole body, not the elements read before a reader error:
        // a malformed page that holds an item is a failure, never an empty
        // answer to fall back from.
        !trimmed.contains("<item")
    } else {
        true
    };
    let page = if incompatible {
        Err(FeedFailure {
            kind: IndexerSearchInvalidResponseKind::UnexpectedContentType,
            detail: FeedFailureDetail::IncompatibleFormat,
        })
    } else {
        page.map_err(|detail| FeedFailure {
            kind: failure_kind(&detail, format, trimmed),
            detail,
        })
    };
    Ok(ParsedFeed {
        provider_error,
        page,
        looks_empty,
    })
}

fn failure_kind(
    detail: &FeedFailureDetail,
    format: FeedFormat,
    trimmed: &str,
) -> IndexerSearchInvalidResponseKind {
    match detail {
        FeedFailureDetail::IncompatibleFormat => {
            IndexerSearchInvalidResponseKind::UnexpectedContentType
        }
        FeedFailureDetail::UnexpectedXmlRoot(_)
        | FeedFailureDetail::MissingJsonChannel
        | FeedFailureDetail::NullJsonChannel => IndexerSearchInvalidResponseKind::InvalidRoot,
        FeedFailureDetail::JsonChannelNotAnObject | FeedFailureDetail::TooLarge { .. } => {
            IndexerSearchInvalidResponseKind::MalformedBody
        }
        FeedFailureDetail::MissingXmlStructure
        | FeedFailureDetail::Xml(_)
        | FeedFailureDetail::Json(_) => {
            // An RSS document cut off before its closing tag was truncated in
            // transit, not written wrong.
            if format == FeedFormat::Xml
                && trimmed.starts_with("<rss")
                && !trimmed.contains("</rss>")
            {
                IndexerSearchInvalidResponseKind::TruncatedBody
            } else {
                IndexerSearchInvalidResponseKind::MalformedBody
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Release assembly shared by both formats
// ---------------------------------------------------------------------------

/// The fields of one item, as read from either format.
struct ItemFields {
    title: String,
    guid: Option<String>,
    link: Option<String>,
    comments: Option<String>,
    pub_date: Option<String>,
    download_url: Option<String>,
    size_bytes: Option<i64>,
    enclosure_type: Option<String>,
    attributes: Vec<PluginReleaseAttribute>,
}

fn build_result(
    fields: ItemFields,
    pairs: &[(String, String)],
    options: FeedOptions<'_>,
) -> SearchResult {
    let (languages, grabs, extra) = (options.extract)(pairs, options.profile);
    let info_url = fields
        .comments
        .as_deref()
        .map(|comments| comments.split('#').next().unwrap_or(comments).trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let mut result = SearchResult {
        title: fields.title,
        attributes: fields.attributes,
        link: fields.link,
        download_url: fields.download_url,
        size_bytes: fields.size_bytes,
        published_at: fields.pub_date,
        grabs,
        languages,
        thumbs_up: extra
            .get("thumbs_up")
            .and_then(|value| value.as_i64())
            .map(|value| value as i32),
        thumbs_down: extra
            .get("thumbs_down")
            .and_then(|value| value.as_i64())
            .map(|value| value as i32),
        subtitles: extra
            .get("subtitles")
            .and_then(|value| Vec::<String>::deserialize(value).ok())
            .unwrap_or_default(),
        password_hint: password_hint_from_extra(&extra),
        protected: protected_from_extra(&extra),
        provider_extra: extra,
        guid: fields.guid,
        info_url,
        ..SearchResult::default()
    };

    let mut usenet_date = None;
    apply_standard_attrs(pairs, &mut result, &mut usenet_date);
    apply_provider_extra_fields(&mut result);
    if usenet_date.is_some() {
        result.published_at = usenet_date;
    }
    if let Some(mime) = fields.enclosure_type
        && mime != "application/x-nzb"
    {
        result
            .provider_extra
            .insert("enclosure_type".to_string(), serde_json::Value::from(mime));
    }
    result
}

/// Record one decoded `attr`: its original form, and the name/value pair the
/// extractors read.
fn push_attribute(
    attributes: &mut Vec<PluginReleaseAttribute>,
    pairs: &mut Vec<(String, String)>,
    attribute: PluginReleaseAttribute,
) {
    pairs.push((attribute.name.clone(), attribute.value.clone()));
    attributes.push(attribute);
}

// ---------------------------------------------------------------------------
// XML
// ---------------------------------------------------------------------------

/// Per-item state of the XML reader, reused from item to item.
#[derive(Default)]
struct XmlItem {
    title: Option<String>,
    guid: Option<String>,
    link: Option<String>,
    comments: Option<String>,
    pub_date: Option<String>,
    download_url: Option<String>,
    size_bytes: Option<i64>,
    enclosure_type: Option<String>,
    pairs: Vec<(String, String)>,
    attributes: Vec<PluginReleaseAttribute>,
}

impl XmlItem {
    fn reset(&mut self) {
        self.title = None;
        self.guid = None;
        self.link = None;
        self.comments = None;
        self.pub_date = None;
        self.download_url = None;
        self.size_bytes = None;
        self.enclosure_type = None;
        self.pairs.clear();
        self.attributes.clear();
    }

    fn finish(&mut self, options: FeedOptions<'_>) -> Option<SearchResult> {
        let title = self.title.take().filter(|title| !title.is_empty())?;
        let mut size_bytes = self.size_bytes;
        // An enclosure without a usable length falls back to the `size` attr.
        if size_bytes.is_none() || size_bytes == Some(0) {
            if let Some((_, value)) = self.pairs.iter().find(|(name, _)| name == "size") {
                size_bytes = value.replace(',', "").parse::<i64>().ok();
            }
        }
        let fields = ItemFields {
            title,
            guid: self.guid.take(),
            link: self.link.take(),
            comments: self.comments.take(),
            pub_date: self.pub_date.take(),
            download_url: self.download_url.take(),
            size_bytes,
            enclosure_type: self.enclosure_type.take(),
            attributes: std::mem::take(&mut self.attributes),
        };
        Some(build_result(fields, &self.pairs, options))
    }
}

/// The text-bearing item children the reader keeps.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ItemText {
    Title,
    Guid,
    Link,
    Comments,
    PubDate,
    Category,
}

impl ItemText {
    fn of(name: &str) -> Option<Self> {
        Some(match name {
            "title" => Self::Title,
            "guid" => Self::Guid,
            "link" => Self::Link,
            "comments" => Self::Comments,
            "pubDate" => Self::PubDate,
            "category" => Self::Category,
            _ => return None,
        })
    }
}

/// The provider error an `<error>` or `<account>` element carries, if any.
///
/// An `error` element is known in any case and under any namespace prefix,
/// its attributes in any case; inside an item, where a feed may use the name
/// for something else, only the plain spelling counts.
fn xml_provider_error(
    element: &quick_xml::events::BytesStart<'_>,
    in_item: bool,
) -> Option<ProviderError> {
    match element.name().as_ref() {
        name if name == "error" || (!in_item && is_error_name(name)) => {
            let mut code = None;
            let mut description = None;
            for attr in element.attributes().flatten() {
                let key = attr.key.as_ref();
                if key.eq_ignore_ascii_case("code") {
                    code = Some(unescaped_attr_value(&attr));
                } else if key.eq_ignore_ascii_case("description") {
                    description = Some(unescaped_attr_value(&attr));
                }
            }
            (code.is_some() || description.is_some())
                .then(|| ProviderError::from_parts(code, description))
        }
        "account" => element
            .attributes()
            .flatten()
            .filter(|attr| attr.key.as_ref() == "status")
            .find_map(|attr| ProviderError::from_account_status(attr.value.as_ref())),
        _ => None,
    }
}

/// The provider error and the page one read of a body found.
type FeedRead = (Option<ProviderError>, Result<FeedPage, FeedFailureDetail>);

/// Read an XML body: the provider error and the page.
fn read_xml<P: ReadProbe>(
    body: &str,
    options: FeedOptions<'_>,
    probe: &P,
) -> Result<FeedRead, P::Stop> {
    // Text is not trimmed per event: an element's content arrives as several
    // events split at every entity, so the whitespace around `&amp;` belongs
    // to the value. It is trimmed once, when the element closes.
    let mut reader = crate::codec::feed_reader(body);
    let mut provider_error: Option<ProviderError> = None;
    // Set once the document is known not to be a feed; the read then only
    // looks for a provider error.
    let mut failure: Option<FeedFailureDetail> = None;

    let mut page = FeedPage::default();
    let mut text = String::new();
    let mut in_item = false;
    // An item past the limit, with no overflow kept: read and counted, its
    // fields never decoded.
    let mut skip_item = false;
    let mut item = XmlItem::default();
    let mut current: Option<ItemText> = None;
    let mut saw_rss_root = false;
    let mut saw_channel = false;
    let mut saw_rss_end = false;
    let mut saw_channel_end = false;

    loop {
        let event = match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(event) => event,
            Err(error) => {
                if failure.is_none() {
                    let at = reader.error_position();
                    failure = Some(FeedFailureDetail::Xml(XmlError::from_quick_xml(
                        error,
                        Some(at),
                    )));
                }
                break;
            }
        };
        if let Event::Start(element) | Event::Empty(element) = &event {
            if provider_error.is_none() {
                provider_error = xml_provider_error(element, in_item);
            }
        }
        if failure.is_some() {
            continue;
        }
        match event {
            Event::Start(ref element) => {
                let qname = element.name();
                let name = qname.as_ref();
                if !saw_rss_root {
                    if name != "rss" {
                        failure = Some(FeedFailureDetail::UnexpectedXmlRoot(name.to_string()));
                        continue;
                    }
                    saw_rss_root = true;
                } else if name == "channel" {
                    saw_channel = true;
                } else if name == "item" {
                    in_item = true;
                    skip_item = page.results.len() >= options.limit && !options.keep_overflow;
                    item.reset();
                    current = None;
                } else if in_item && skip_item {
                    current = None;
                } else if in_item {
                    text.clear();
                    if let Some(kind) = ItemText::of(name) {
                        current = Some(kind);
                    } else if name == "enclosure" {
                        apply_enclosure(element, &mut item);
                    } else {
                        if name == "attr" || name.ends_with(":attr") {
                            push_xml_attr(element, reader.resolver(), &mut item);
                        }
                        current = None;
                    }
                }
            }
            Event::Empty(ref element) if !in_item => {
                // Channel-level <limits>/<newznab:limits> (Newznab's own
                // spelling) or <newznab:apilimits> (NNTmux's).
                if is_api_limits_element(element.name().as_ref()) {
                    for attr in element.attributes().flatten() {
                        apply_api_limit_attribute(&mut page.limits, attr.key.as_ref(), &attr.value);
                    }
                }
            }
            Event::Empty(_) if skip_item => {}
            Event::Empty(ref element) => {
                let qname = element.name();
                let name = qname.as_ref();
                if name == "attr" || name.ends_with(":attr") {
                    push_xml_attr(element, reader.resolver(), &mut item);
                } else if name == "category" {
                    item.attributes.push(category_attribute(String::new()));
                } else if name == "enclosure" {
                    apply_enclosure(element, &mut item);
                }
            }
            Event::Text(ref content) if in_item && current.is_some() => {
                text.push_str(&content.xml10_content());
            }
            Event::GeneralRef(ref reference) if in_item && current.is_some() => {
                push_general_ref(&mut text, reference);
            }
            Event::CData(ref content) if in_item && current.is_some() => {
                text.push_str(&content.xml10_content());
            }
            Event::End(ref element) => {
                let qname = element.name();
                let name = qname.as_ref();
                if in_item
                    && let Some(kind) = current
                    && ItemText::of(name) == Some(kind)
                {
                    if kind == ItemText::Category {
                        item.attributes.push(category_attribute(text.clone()));
                    }
                    let value = text.trim();
                    if !value.is_empty() {
                        match kind {
                            ItemText::Title => item.title = Some(value.to_string()),
                            ItemText::Guid => item.guid = Some(value.to_string()),
                            ItemText::Link => item.link = Some(value.to_string()),
                            ItemText::Comments => item.comments = Some(value.to_string()),
                            ItemText::PubDate => item.pub_date = Some(value.to_string()),
                            ItemText::Category => push_category_element(value, &mut item.pairs),
                        }
                    }
                    text.clear();
                }
                if name == "rss" {
                    saw_rss_end = true;
                } else if name == "channel" {
                    saw_channel_end = true;
                } else if name == "item" && in_item {
                    in_item = false;
                    skip_item = false;
                    page.item_count += 1;
                    probe_after_item(probe, page.item_count)?;
                    if page.results.len() < options.limit {
                        if let Some(result) = item.finish(options) {
                            page.results.push(result);
                        }
                    } else if options.keep_overflow
                        && let Some(result) = item.finish(options)
                    {
                        page.overflow.push(result);
                    }
                }
                current = None;
            }
            _ => {}
        }
    }

    let page = if let Some(detail) = failure {
        Err(detail)
    } else if !saw_rss_root || !saw_channel || !saw_rss_end || !saw_channel_end {
        Err(FeedFailureDetail::MissingXmlStructure)
    } else {
        Ok(page)
    };
    Ok((provider_error, page))
}

fn category_attribute(value: String) -> PluginReleaseAttribute {
    PluginReleaseAttribute {
        origin: PluginReleaseAttributeOrigin::Element,
        namespace: None,
        namespace_uri: None,
        name: "category".to_owned(),
        value,
    }
}

/// Decode one `attr` element once, into both of the item's views of it.
///
/// `<newznab:attr>` / `<torznab:attr>` carries its payload in attributes and
/// has no content, but a feed is free to write it as `<attr … />` or as an
/// open/close pair; both shapes arrive here.
fn push_xml_attr(
    element: &quick_xml::events::BytesStart<'_>,
    resolver: &quick_xml::name::NamespaceResolver,
    item: &mut XmlItem,
) {
    let mut name = None;
    let mut value = None;
    for attr in element.attributes().flatten() {
        match attr.key.as_ref() {
            "name" => name = Some(unescaped_attr_value(&attr)),
            "value" => value = Some(unescaped_attr_value(&attr)),
            _ => {}
        }
    }
    let (Some(name), Some(value)) = (name, value) else {
        return;
    };
    let qualified = element.name();
    let namespace = qualified
        .as_ref()
        .split_once(':')
        .map(|(prefix, _)| prefix.to_owned());
    let namespace_uri = match resolver.resolve_element(qualified).0 {
        quick_xml::name::ResolveResult::Bound(uri) => Some(uri.as_ref().to_owned()),
        _ => None,
    };
    push_attribute(
        &mut item.attributes,
        &mut item.pairs,
        PluginReleaseAttribute {
            origin: PluginReleaseAttributeOrigin::Attribute,
            namespace,
            namespace_uri,
            name,
            value,
        },
    );
}

fn apply_enclosure(element: &quick_xml::events::BytesStart<'_>, item: &mut XmlItem) {
    parse_enclosure_attrs(
        element,
        &mut item.download_url,
        &mut item.size_bytes,
        &mut item.enclosure_type,
    );
}

// ---------------------------------------------------------------------------
// JSON
// ---------------------------------------------------------------------------

/// A value the provider writes either alone or as an array of them.
enum OneOrMany<T> {
    One(T),
    Many(Vec<T>),
}

impl<T> OneOrMany<T> {
    fn into_iter(self) -> impl Iterator<Item = T> {
        let (one, many) = match self {
            Self::One(value) => (Some(value), Vec::new()),
            Self::Many(values) => (None, values),
        };
        one.into_iter().chain(many)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for OneOrMany<T> {
    /// Decides on the first token, so the value is never buffered and decoded
    /// twice the way an untagged enum would.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct OneOrManyVisitor<T>(std::marker::PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for OneOrManyVisitor<T> {
            type Value = OneOrMany<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a value or an array of values")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element()? {
                    values.push(value);
                }
                Ok(OneOrMany::Many(values))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map)).map(OneOrMany::One)
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                T::deserialize(de::value::BorrowedStrDeserializer::new(value)).map(OneOrMany::One)
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                T::deserialize(de::value::StrDeserializer::new(value)).map(OneOrMany::One)
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                T::deserialize(de::value::StringDeserializer::new(value)).map(OneOrMany::One)
            }
        }

        deserializer.deserialize_any(OneOrManyVisitor(std::marker::PhantomData))
    }
}

/// A JSON string, borrowed from the body unless it holds an escape.
///
/// serde borrows only into a field typed exactly `Cow<str>`; inside `Option`
/// or [`OneOrMany`] a `Cow` would always be owned. This visitor keeps the
/// borrow wherever the string sits.
#[derive(Debug)]
struct Text<'a>(Cow<'a, str>);

impl Text<'_> {
    fn into_owned(self) -> String {
        self.0.into_owned()
    }
}

impl std::ops::Deref for Text<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for Text<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TextVisitor;

        impl<'de> Visitor<'de> for TextVisitor {
            type Value = Cow<'de, str>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a string")
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(Cow::Borrowed(value))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Cow::Owned(value.to_owned()))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Cow::Owned(value))
            }
        }

        deserializer.deserialize_str(TextVisitor).map(Text)
    }
}

#[derive(Deserialize)]
struct JsonAttributesNode<T> {
    #[serde(rename = "@attributes")]
    attributes: Option<T>,
}

#[derive(Deserialize)]
struct JsonLimitsNode<'a> {
    #[serde(rename = "@attributes", default, borrow)]
    attributes: Option<JsonLimitsAttrs<'a>>,
}

#[derive(Deserialize, Default)]
struct JsonLimitsAttrs<'a> {
    #[serde(default, alias = "apicurrent", borrow)]
    api_current: Option<Text<'a>>,
    #[serde(default, alias = "apimax", borrow)]
    api_max: Option<Text<'a>>,
    #[serde(default, alias = "grabcurrent", borrow)]
    grab_current: Option<Text<'a>>,
    #[serde(default, alias = "grabmax", borrow)]
    grab_max: Option<Text<'a>>,
}

#[derive(Deserialize)]
struct JsonAccountAttrs<'a> {
    #[serde(borrow)]
    status: Option<Text<'a>>,
}

#[derive(Deserialize)]
struct JsonItem<'a> {
    #[serde(borrow)]
    title: Option<Text<'a>>,
    #[serde(borrow)]
    guid: Option<Text<'a>>,
    #[serde(borrow)]
    link: Option<Text<'a>>,
    #[serde(borrow)]
    comments: Option<Text<'a>>,
    #[serde(rename = "pubDate", borrow)]
    pub_date: Option<Text<'a>>,
    #[serde(borrow)]
    enclosure: Option<JsonAttributesNode<JsonEnclosureAttrs<'a>>>,
    #[serde(borrow)]
    attr: Option<Lenient<JsonAttributes<'a>>>,
    #[serde(rename = "newznab:attr", borrow)]
    newznab_attr: Option<Lenient<JsonAttributes<'a>>>,
    #[serde(rename = "torznab:attr", borrow)]
    torznab_attr: Option<Lenient<JsonAttributes<'a>>>,
    #[serde(default, borrow)]
    category: Option<OneOrMany<Text<'a>>>,
}

#[derive(Deserialize)]
struct JsonEnclosureAttrs<'a> {
    #[serde(borrow)]
    url: Option<Text<'a>>,
    #[serde(borrow)]
    length: Option<Text<'a>>,
    #[serde(rename = "type", borrow)]
    mime_type: Option<Text<'a>>,
}

/// A value decoded whatever its JSON type is. A form `T` does not read is
/// passed over and leaves `T::default()`, so one malformed attribute never
/// costs its item or the page. Broken JSON is still an error.
struct Lenient<T>(T);

/// The JSON forms a [`Lenient`] value reads. Each one not overridden is
/// passed over.
trait LenientForm<'de>: Default {
    fn from_text(_text: Cow<'de, str>) -> Self {
        Self::default()
    }

    fn from_seq<A: SeqAccess<'de>>(mut seq: A) -> Result<Self, A::Error> {
        while seq.next_element::<de::IgnoredAny>()?.is_some() {}
        Ok(Self::default())
    }

    fn from_map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
        while map
            .next_entry::<de::IgnoredAny, de::IgnoredAny>()?
            .is_some()
        {}
        Ok(Self::default())
    }
}

impl<'de, T: LenientForm<'de>> Deserialize<'de> for Lenient<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct LenientVisitor<T>(std::marker::PhantomData<T>);

        impl<'de, T: LenientForm<'de>> Visitor<'de> for LenientVisitor<T> {
            type Value = T;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any value")
            }

            fn visit_unit<E: de::Error>(self) -> Result<T, E> {
                Ok(T::default())
            }

            fn visit_bool<E: de::Error>(self, _value: bool) -> Result<T, E> {
                Ok(T::default())
            }

            fn visit_i64<E: de::Error>(self, _value: i64) -> Result<T, E> {
                Ok(T::default())
            }

            fn visit_u64<E: de::Error>(self, _value: u64) -> Result<T, E> {
                Ok(T::default())
            }

            fn visit_f64<E: de::Error>(self, _value: f64) -> Result<T, E> {
                Ok(T::default())
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<T, E> {
                Ok(T::from_text(Cow::Borrowed(value)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<T, E> {
                Ok(T::from_text(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<T, E> {
                Ok(T::from_text(Cow::Owned(value)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<T, A::Error> {
                T::from_seq(seq)
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
                T::from_map(map)
            }
        }

        deserializer
            .deserialize_any(LenientVisitor(std::marker::PhantomData))
            .map(Lenient)
    }
}

/// A string, or nothing when the value is anything else. A number or boolean
/// is not turned into text.
#[derive(Default)]
struct TextOnly<'a>(Option<Cow<'a, str>>);

impl<'de: 'a, 'a> LenientForm<'de> for TextOnly<'a> {
    fn from_text(text: Cow<'de, str>) -> Self {
        Self(Some(text))
    }
}

/// The name and value of one attribute; nothing unless both are strings
/// written once.
type NameAndValue<'a> = Option<(Cow<'a, str>, Cow<'a, str>)>;

/// The `@attributes` object of one `attr` node.
#[derive(Default)]
struct JsonAttributePair<'a>(NameAndValue<'a>);

impl<'de: 'a, 'a> LenientForm<'de> for JsonAttributePair<'a> {
    fn from_map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
        let (mut name, mut value) = (None, None);
        let mut repeated = false;
        while let Some(key) = map.next_key::<Text<'de>>()? {
            let slot = match &*key {
                "name" => &mut name,
                "value" => &mut value,
                _ => {
                    map.next_value::<de::IgnoredAny>()?;
                    continue;
                }
            };
            let Lenient(TextOnly(text)) = map.next_value()?;
            repeated |= slot.replace(text).is_some();
        }
        if repeated {
            return Ok(Self::default());
        }
        Ok(Self(name.flatten().zip(value.flatten())))
    }
}

/// One `attr` node: `{"@attributes": {"name": .., "value": ..}}`.
#[derive(Default)]
struct JsonAttribute<'a>(NameAndValue<'a>);

impl<'de: 'a, 'a> LenientForm<'de> for JsonAttribute<'a> {
    fn from_map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
        let mut pair = None;
        let mut repeated = false;
        while let Some(key) = map.next_key::<Text<'de>>()? {
            if &*key == "@attributes" {
                let Lenient(JsonAttributePair(read)) = map.next_value()?;
                repeated |= pair.replace(read).is_some();
            } else {
                map.next_value::<de::IgnoredAny>()?;
            }
        }
        Ok(Self(pair.flatten().filter(|_| !repeated)))
    }
}

/// The well-formed attributes of an item, written as one node or an array of
/// them.
#[derive(Default)]
struct JsonAttributes<'a>(Vec<(Cow<'a, str>, Cow<'a, str>)>);

impl<'de: 'a, 'a> LenientForm<'de> for JsonAttributes<'a> {
    fn from_seq<A: SeqAccess<'de>>(mut seq: A) -> Result<Self, A::Error> {
        let mut attributes = Vec::new();
        while let Some(Lenient(JsonAttribute(attribute))) = seq.next_element()? {
            attributes.extend(attribute);
        }
        Ok(Self(attributes))
    }

    fn from_map<A: MapAccess<'de>>(map: A) -> Result<Self, A::Error> {
        JsonAttribute::from_map(map)
            .map(|JsonAttribute(attribute)| Self(attribute.into_iter().collect()))
    }
}

#[derive(Deserialize)]
struct JsonErrorAttrs<'a> {
    #[serde(borrow)]
    code: Option<Text<'a>>,
    #[serde(borrow)]
    description: Option<Text<'a>>,
}

/// Where decoded items go: straight into the page, one at a time, so items
/// past the limit are validated and counted but never built or held.
struct ItemSink<'p, 'o, P: ReadProbe> {
    page: &'p mut FeedPage,
    pairs: &'p mut Vec<(String, String)>,
    options: FeedOptions<'o>,
    probe: &'o P,
    /// Set when the probe stopped the read; the decoder is then failed to
    /// unwind it, and this, not the decoder's error, is the outcome.
    stopped: &'p mut Option<P::Stop>,
}

impl<P: ReadProbe> ItemSink<'_, '_, P> {
    fn reborrow(&mut self) -> ItemSink<'_, '_, P> {
        ItemSink {
            page: self.page,
            pairs: self.pairs,
            options: self.options,
            probe: self.probe,
            stopped: self.stopped,
        }
    }

    fn accept<E: de::Error>(&mut self, item: JsonItem<'_>) -> Result<(), E> {
        // The limit counts items, titled or not, the way a JSON page is cut.
        self.page.item_count += 1;
        let within_limit = self.page.item_count <= self.options.limit;
        if within_limit || self.options.keep_overflow {
            if let Some(result) = json_result(item, self.pairs, self.options) {
                if within_limit {
                    self.page.results.push(result);
                } else {
                    self.page.overflow.push(result);
                }
            }
        }
        if let Err(stop) = probe_after_item(self.probe, self.page.item_count) {
            *self.stopped = Some(stop);
            return Err(E::custom("the feed read was stopped"));
        }
        Ok(())
    }
}

/// Everything the document holds besides its items.
#[derive(Default)]
struct JsonEnvelopeParts<'a> {
    /// `None` when the document has no `channel`.
    channel: Option<JsonChannel<'a>>,
    error: Option<JsonAttributesNode<JsonErrorAttrs<'a>>>,
    limits: Option<JsonLimitsNode<'a>>,
}

/// What the document's `channel` turned out to be.
enum JsonChannel<'a> {
    Null,
    NotAnObject,
    Object(JsonChannelParts<'a>),
}

#[derive(Default)]
struct JsonChannelParts<'a> {
    account: Option<JsonAttributesNode<JsonAccountAttrs<'a>>>,
}

/// Fail on a key the document carries twice, as a derived decoder would.
fn first_time<E: de::Error>(seen: &mut bool, field: &'static str) -> Result<(), E> {
    if std::mem::replace(seen, true) {
        Err(E::duplicate_field(field))
    } else {
        Ok(())
    }
}

/// The document: `channel`, `error` and `limits` (or `apilimits`).
struct EnvelopeSeed<'p, 'o, P: ReadProbe>(ItemSink<'p, 'o, P>);

impl<'de, P: ReadProbe> de::DeserializeSeed<'de> for EnvelopeSeed<'_, '_, P> {
    type Value = JsonEnvelopeParts<'de>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de, P: ReadProbe> Visitor<'de> for EnvelopeSeed<'_, '_, P> {
    type Value = JsonEnvelopeParts<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a Newznab JSON document")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut sink = self.0;
        let mut parts = JsonEnvelopeParts::default();
        let (mut channel, mut error, mut limits) = (false, false, false);
        while let Some(key) = map.next_key::<Text<'de>>()? {
            match &*key {
                "channel" => {
                    first_time(&mut channel, "channel")?;
                    parts.channel = Some(map.next_value_seed(ChannelSeed(sink.reborrow()))?);
                }
                "error" => {
                    first_time(&mut error, "error")?;
                    parts.error = map.next_value()?;
                }
                "limits" | "apilimits" => {
                    first_time(&mut limits, "limits")?;
                    parts.limits = map.next_value()?;
                }
                _ => {
                    map.next_value::<de::IgnoredAny>()?;
                }
            }
        }
        Ok(parts)
    }
}

/// The `channel` value: an object with `item` and `account`. Null and every
/// other form are told apart rather than refused, so the document is read to
/// its end.
struct ChannelSeed<'p, 'o, P: ReadProbe>(ItemSink<'p, 'o, P>);

impl<'de, P: ReadProbe> de::DeserializeSeed<'de> for ChannelSeed<'_, '_, P> {
    type Value = JsonChannel<'de>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de, P: ReadProbe> Visitor<'de> for ChannelSeed<'_, '_, P> {
    type Value = JsonChannel<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a channel object or null")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(JsonChannel::Null)
    }

    fn visit_bool<E: de::Error>(self, _value: bool) -> Result<Self::Value, E> {
        Ok(JsonChannel::NotAnObject)
    }

    fn visit_i64<E: de::Error>(self, _value: i64) -> Result<Self::Value, E> {
        Ok(JsonChannel::NotAnObject)
    }

    fn visit_u64<E: de::Error>(self, _value: u64) -> Result<Self::Value, E> {
        Ok(JsonChannel::NotAnObject)
    }

    fn visit_f64<E: de::Error>(self, _value: f64) -> Result<Self::Value, E> {
        Ok(JsonChannel::NotAnObject)
    }

    fn visit_str<E: de::Error>(self, _value: &str) -> Result<Self::Value, E> {
        Ok(JsonChannel::NotAnObject)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        while seq.next_element::<de::IgnoredAny>()?.is_some() {}
        Ok(JsonChannel::NotAnObject)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut sink = self.0;
        let mut parts = JsonChannelParts::default();
        let (mut item, mut account) = (false, false);
        while let Some(key) = map.next_key::<Text<'de>>()? {
            match &*key {
                "item" => {
                    first_time(&mut item, "item")?;
                    map.next_value_seed(ItemsSeed(sink.reborrow()))?;
                }
                "account" => {
                    first_time(&mut account, "account")?;
                    parts.account = map.next_value()?;
                }
                _ => {
                    map.next_value::<de::IgnoredAny>()?;
                }
            }
        }
        Ok(JsonChannel::Object(parts))
    }
}

/// The `item` value: null, one item, or an array of them, each handed to the
/// sink as soon as it is decoded.
struct ItemsSeed<'p, 'o, P: ReadProbe>(ItemSink<'p, 'o, P>);

impl<'de, P: ReadProbe> de::DeserializeSeed<'de> for ItemsSeed<'_, '_, P> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_option(self)
    }
}

impl<'de, P: ReadProbe> Visitor<'de> for ItemsSeed<'_, '_, P> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an item, an array of items or null")
    }

    fn visit_none<E: de::Error>(self) -> Result<(), E> {
        Ok(())
    }

    fn visit_unit<E: de::Error>(self) -> Result<(), E> {
        Ok(())
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        let mut sink = self.0;
        while let Some(item) = seq.next_element::<JsonItem<'de>>()? {
            sink.accept::<A::Error>(item)?;
        }
        Ok(())
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<(), A::Error> {
        let mut sink = self.0;
        sink.accept(JsonItem::deserialize(
            de::value::MapAccessDeserializer::new(map),
        )?)
    }
}

fn read_json<P: ReadProbe>(
    body: &str,
    options: FeedOptions<'_>,
    probe: &P,
) -> Result<FeedRead, P::Stop> {
    let mut page = FeedPage::default();
    let mut pairs = Vec::new();
    let mut stopped = None;
    let sink = ItemSink {
        page: &mut page,
        pairs: &mut pairs,
        options,
        probe,
        stopped: &mut stopped,
    };
    let decoded = crate::codec::decode_json_str_seed(body, EnvelopeSeed(sink));
    if let Some(stop) = stopped {
        return Err(stop);
    }
    let parts = match decoded {
        Ok(parts) => parts,
        Err(error) => return Ok((None, Err(FeedFailureDetail::Json(error)))),
    };
    let JsonEnvelopeParts {
        channel,
        error,
        limits,
    } = parts;

    let (account, unreadable) = match channel {
        Some(JsonChannel::Object(channel)) => (channel.account, None),
        Some(JsonChannel::Null) => (None, Some(FeedFailureDetail::NullJsonChannel)),
        None => (None, Some(FeedFailureDetail::MissingJsonChannel)),
        // Not a Newznab document at all: nothing else in it is trusted, an
        // `error` included.
        Some(JsonChannel::NotAnObject) => {
            return Ok((None, Err(FeedFailureDetail::JsonChannelNotAnObject)));
        }
    };
    let provider_error = match error.and_then(|error| error.attributes) {
        Some(attrs) => Some(ProviderError::from_parts(
            attrs.code.map(Text::into_owned),
            attrs.description.map(Text::into_owned),
        )),
        None => account
            .and_then(|account| account.attributes)
            .and_then(|attrs| attrs.status)
            .and_then(|status| ProviderError::from_account_status(&status)),
    };
    if let Some(detail) = unreadable {
        return Ok((provider_error, Err(detail)));
    }
    page.limits = limits
        .map(|node| {
            let attrs = node.attributes.unwrap_or_default();
            let number = |value: Option<Text<'_>>| value.and_then(|value| value.parse().ok());
            ApiLimits {
                api_current: number(attrs.api_current),
                api_max: number(attrs.api_max),
                grab_current: number(attrs.grab_current),
                grab_max: number(attrs.grab_max),
            }
        })
        .unwrap_or_default();
    Ok((provider_error, Ok(page)))
}

fn json_result(
    item: JsonItem<'_>,
    pairs: &mut Vec<(String, String)>,
    options: FeedOptions<'_>,
) -> Option<SearchResult> {
    let title = item.title?.into_owned();
    let enclosure = item.enclosure.and_then(|node| node.attributes);
    let (download_url, size_bytes, enclosure_type) = match enclosure {
        Some(attrs) => (
            attrs.url.map(Text::into_owned),
            attrs
                .length
                .and_then(|length| length.replace(',', "").parse::<i64>().ok()),
            attrs.mime_type.map(Text::into_owned),
        ),
        None => (None, None, None),
    };

    pairs.clear();
    let mut attributes = Vec::new();
    for (namespace, group) in [
        (None, item.attr),
        (Some("newznab"), item.newznab_attr),
        (Some("torznab"), item.torznab_attr),
    ] {
        for (name, value) in group
            .into_iter()
            .flat_map(|Lenient(JsonAttributes(attributes))| attributes)
        {
            push_attribute(
                &mut attributes,
                pairs,
                PluginReleaseAttribute {
                    origin: PluginReleaseAttributeOrigin::Attribute,
                    namespace: namespace.map(str::to_owned),
                    namespace_uri: None,
                    name: name.into_owned(),
                    value: value.into_owned(),
                },
            );
        }
    }
    for category in item.category.into_iter().flat_map(OneOrMany::into_iter) {
        push_category_element(&category, pairs);
        attributes.push(category_attribute(category.into_owned()));
    }

    let fields = ItemFields {
        title,
        guid: item.guid.map(Text::into_owned),
        link: item.link.map(Text::into_owned),
        comments: item.comments.map(Text::into_owned),
        pub_date: item.pub_date.map(Text::into_owned),
        download_url,
        size_bytes,
        enclosure_type,
        attributes,
    };
    Some(build_result(fields, pairs, options))
}

// ---------------------------------------------------------------------------
// Test views
// ---------------------------------------------------------------------------

#[cfg(test)]
pub(crate) type ParsedPage = (Vec<SearchResult>, ApiLimits, usize);

#[cfg(test)]
fn test_options(limit: usize, extract: MetadataExtractor) -> FeedOptions<'static> {
    FeedOptions {
        limit,
        extract,
        profile: None,
        keep_overflow: false,
    }
}

/// The page of a body read as XML, before any content-type judgement.
#[cfg(test)]
pub(crate) fn parse_newznab_xml(
    body: &str,
    limit: usize,
    extract: MetadataExtractor,
) -> Result<ParsedPage, FeedFailure> {
    let Ok((_, page)) = read_xml(body, test_options(limit, extract), &Unstoppable);
    test_page(body, FeedFormat::Xml, page)
}

/// The page of a body read as JSON, before any content-type judgement.
#[cfg(test)]
pub(crate) fn parse_newznab_json(
    body: &str,
    limit: usize,
    extract: MetadataExtractor,
) -> Result<ParsedPage, FeedFailure> {
    let Ok((_, page)) = read_json(body, test_options(limit, extract), &Unstoppable);
    test_page(body, FeedFormat::Json, page)
}

#[cfg(test)]
fn test_page(
    body: &str,
    format: FeedFormat,
    page: Result<FeedPage, FeedFailureDetail>,
) -> Result<ParsedPage, FeedFailure> {
    page.map(|page| (page.results, page.limits, page.item_count))
        .map_err(|detail| FeedFailure {
            kind: failure_kind(&detail, format, body.trim_start()),
            detail,
        })
}

/// The page of a body, asserting it is read in the format the test expects.
#[cfg(test)]
pub(crate) fn parse_newznab_feed(
    body: &str,
    is_xml: bool,
    limit: usize,
    extract: MetadataExtractor,
) -> Result<ParsedPage, FeedFailure> {
    let format = if is_xml {
        FeedFormat::Xml
    } else {
        FeedFormat::Json
    };
    parse_feed_as(body, format, test_options(limit, extract))
        .page
        .map(|page| (page.results, page.limits, page.item_count))
}

/// The provider error of an XML body, as `(code, description)`.
#[cfg(test)]
pub(crate) fn parse_error_xml(body: &str) -> Option<(String, String)> {
    provider_error_as(body, FeedFormat::Xml)
}

/// The provider error of a JSON body, as `(code, description)`.
#[cfg(test)]
pub(crate) fn parse_error_json(body: &str) -> Option<(String, String)> {
    provider_error_as(body, FeedFormat::Json)
}

#[cfg(test)]
fn provider_error_as(body: &str, format: FeedFormat) -> Option<(String, String)> {
    provider_error_of(body, format).map(|error| (error.code, error.description))
}

#[cfg(test)]
#[path = "feed_tests.rs"]
mod tests;
