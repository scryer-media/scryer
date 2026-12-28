//! The rows of a search, from what a plugin or the native engine answered to
//! Scryer's own results.
//!
//! A row is converted as soon as it is read, by [`RowContext::result`] alone,
//! and only the converted form is kept: neither a whole reply nor the pages of
//! a search are ever held in the plugin contract's shape. Rows arrive in one of
//! three ways: inside a JSON reply, where [`decode_reply`] converts each while
//! it reads the document; on a contract 1.3 stream, where the component host
//! converts each as it takes it; and from the native engine, in memory.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt;

use scryer_application::{
    DownloadSourceKind, IndexerResponseAttributes, IndexerSearchResult,
    is_password_protection_marker, is_valid_magnet_uri, normalize_release_password,
};
use scryer_codec::json::{self, JsonError};
use scryer_plugin_sdk::{
    IndexerSearchIncompleteReason, IndexerSearchInvalidResponseKind, IndexerSearchPluginError,
    PluginError, PluginErrorCode, PluginErrorDetails, PluginResult, PluginSearchResult,
};
use serde::Deserialize;
use serde::de::{
    DeserializeSeed, Deserializer, EnumAccess, Error as _, IgnoredAny, MapAccess, SeqAccess,
    VariantAccess, Visitor,
};

use crate::types::{
    IndexerProtocol, IndexerSourceKind, PluginDescriptor, PluginSearchResponse,
    normalize_external_ids, normalize_indexer_info_hash,
};
use crate::wasmtime_host::row_stream::{ComponentReply, ReplyRows, RowsRefusal, StreamedRows};

/// What the conversion of a row reads from the configured indexer.
pub(crate) struct RowContext {
    source: String,
    credential_parameter: Option<String>,
    standard_category_names: bool,
    plugin_type: String,
}

impl RowContext {
    pub(crate) fn new(
        descriptor: &PluginDescriptor,
        indexer_name: &str,
        credential_parameter: Option<String>,
    ) -> Self {
        Self {
            source: format!("{indexer_name} ({})", descriptor.provider_type()),
            credential_parameter,
            standard_category_names: names_standard_categories(descriptor),
            plugin_type: descriptor.plugin_type().to_string(),
        }
    }

    /// The one conversion of a row to Scryer's own result.
    pub(crate) fn result(&self, mut row: PluginSearchResult) -> IndexerSearchResult {
        let provider_extra = std::mem::take(&mut row.provider_extra);
        let extra = merge_result_extra_from(&row, provider_extra);
        let mut response_attributes = response_attributes(&extra, self.standard_category_names);
        let password_hint = plugin_password_hint(&row, &extra);
        let source_kind = explicit_source_kind(&row, &extra).or_else(|| {
            DownloadSourceKind::infer_from_indexer_result(
                Some(&self.plugin_type),
                row.download_url.as_deref(),
                row.link.as_deref(),
                &extra,
            )
        });

        response_attributes.original = row.attributes;
        response_attributes.credential_parameter = self.credential_parameter.clone();
        IndexerSearchResult {
            indexer_id: None,
            source: self.source.clone(),
            title: row.title,
            link: row.link,
            download_url: row.download_url,
            source_kind,
            size_bytes: row.size_bytes,
            published_at: row
                .published_at
                .map(scryer_domain::publish_time::normalize_publish_time),
            thumbs_up: row.thumbs_up,
            thumbs_down: row.thumbs_down,
            indexer_languages: (!row.languages.is_empty()).then_some(row.languages),
            indexer_subtitles: (!row.subtitles.is_empty()).then_some(row.subtitles),
            indexer_grabs: row.grabs,
            password_hint,
            candidate_token: None,
            parsed_release_metadata: None,
            quality_profile_decision: None,
            extra,
            response_attributes,
            guid: row.guid,
            info_url: row.info_url,
            provenance: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: None,
            auto_decision_code: None,
            auto_decision_summary: None,
            release_listing_json: None,
            http: row.http.map(Box::new),
        }
    }
}

/// A `PluginSearchResponse` whose rows are converted.
#[derive(Debug, Default)]
pub(crate) struct SearchPage {
    pub(crate) results: Vec<IndexerSearchResult>,
    pub(crate) api_current: Option<u32>,
    pub(crate) api_max: Option<u32>,
    pub(crate) grab_current: Option<u32>,
    pub(crate) grab_max: Option<u32>,
    pub(crate) next_cursor: Option<String>,
}

/// The answer to one search or one strategy.
#[derive(Debug)]
pub(crate) enum SearchReply {
    Answered(SearchPage),
    /// An error whose details are the rows read before it.
    Partial {
        page: SearchPage,
        reason: IndexerSearchIncompleteReason,
        retry_after_seconds: Option<i64>,
    },
    /// An error without rows.
    Failed(PluginError),
}

impl SearchReply {
    /// An answer the native engine gave in memory.
    pub(crate) fn from_native(
        context: &RowContext,
        result: PluginResult<PluginSearchResponse>,
    ) -> Self {
        let page = |response: PluginSearchResponse| SearchPage {
            results: response
                .results
                .into_iter()
                .map(|row| context.result(row))
                .collect(),
            api_current: response.api_current,
            api_max: response.api_max,
            grab_current: response.grab_current,
            grab_max: response.grab_max,
            next_cursor: response.next_cursor,
        };
        match result {
            PluginResult::Ok(response) => Self::Answered(page(response)),
            PluginResult::Err(PluginError {
                details:
                    Some(PluginErrorDetails::IndexerSearch(IndexerSearchPluginError::PartialResults {
                        response,
                        reason,
                        retry_after_seconds,
                    })),
                ..
            }) => Self::Partial {
                page: page(*response),
                reason,
                retry_after_seconds,
            },
            PluginResult::Err(error) => Self::Failed(error),
        }
    }

    /// Gives the answer the rows that were streamed ahead of it. An error that
    /// has no partial results has no place for them.
    fn with_streamed(mut self, rows: Vec<IndexerSearchResult>) -> Self {
        match &mut self {
            Self::Answered(page) | Self::Partial { page, .. } => page.results = rows,
            Self::Failed(_) => {}
        }
        self
    }
}

/// Why a component's reply could not be read.
#[derive(Debug)]
pub(crate) enum ReplyFault {
    Unreadable(JsonError),
    /// The reply does not fit the rows that were streamed for it.
    Rows(RowsRefusal),
}

/// Reads the reply of a component's `search`.
pub(crate) fn decode_reply(
    context: &RowContext,
    reply: ComponentReply,
) -> Result<SearchReply, ReplyFault> {
    let found = Cell::new(false);
    let rows = JsonRows::of(&reply.rows, context, &found);
    let answer = json::legacy::from_slice_seed(&reply.json, ReplySeed { rows })
        .map_err(ReplyFault::Unreadable)?;
    Ok(match reply.rows.claimed(found.get())? {
        Some(streamed) => answer.with_streamed(streamed.rows),
        None => answer,
    })
}

/// Reads one strategy event of a component: the strategy's id and its answer.
pub(crate) fn decode_event(
    context: &RowContext,
    event: ComponentReply,
) -> Result<(String, SearchReply), ReplyFault> {
    let found = Cell::new(false);
    let rows = JsonRows::of(&event.rows, context, &found);
    let (strategy_id, answer) = json::legacy::from_slice_seed(&event.json, EventSeed { rows })
        .map_err(ReplyFault::Unreadable)?;
    let answer = match event.rows.claimed(found.get())? {
        Some(streamed) if streamed.strategy.as_deref() != Some(strategy_id.as_str()) => {
            return Err(ReplyFault::Rows(RowsRefusal::WrongStrategy));
        }
        Some(streamed) => answer.with_streamed(streamed.rows),
        None => answer,
    };
    Ok((strategy_id, answer))
}

impl ReplyRows {
    /// The rows that were streamed for a reply. `in_json` says whether its
    /// document has rows as well.
    fn claimed(self, in_json: bool) -> Result<Option<StreamedRows>, ReplyFault> {
        match self {
            Self::InJson => Ok(None),
            Self::Streamed(_) if in_json => Err(ReplyFault::Rows(RowsRefusal::RowsInJson)),
            Self::Streamed(rows) => Ok(rows),
        }
    }
}

// ---------------------------------------------------------------------------
// The JSON of a reply
// ---------------------------------------------------------------------------
//
// The documents are those of the SDK's `PluginResult<PluginSearchResponse>` and
// `PluginSearchStrategyEvent`, read by hand so that each element of `results`
// is converted before the next one is read.

/// What becomes of the elements of `results`.
#[derive(Clone, Copy)]
enum JsonRows<'r> {
    Convert(&'r RowContext),
    /// The rows were streamed, so none belong here. Notes whether there are.
    Note(&'r Cell<bool>),
}

impl<'r> JsonRows<'r> {
    fn of(rows: &ReplyRows, context: &'r RowContext, found: &'r Cell<bool>) -> Self {
        match rows {
            ReplyRows::InJson => Self::Convert(context),
            ReplyRows::Streamed(_) => Self::Note(found),
        }
    }
}

/// Reads a member's value into `slot`, once.
fn read_once<'de, T: Deserialize<'de>, A: MapAccess<'de>>(
    slot: &mut Option<T>,
    map: &mut A,
    name: &'static str,
) -> Result<(), A::Error> {
    read_once_seed(slot, map, name, std::marker::PhantomData::<T>)
}

fn read_once_seed<'de, S: DeserializeSeed<'de>, A: MapAccess<'de>>(
    slot: &mut Option<S::Value>,
    map: &mut A,
    name: &'static str,
    seed: S,
) -> Result<(), A::Error> {
    if slot.is_some() {
        return Err(A::Error::duplicate_field(name));
    }
    *slot = Some(map.next_value_seed(seed)?);
    Ok(())
}

fn required<T, E: serde::de::Error>(slot: Option<T>, name: &'static str) -> Result<T, E> {
    slot.ok_or_else(|| E::missing_field(name))
}

struct RowsSeed<'r>(JsonRows<'r>);

impl<'de> DeserializeSeed<'de> for RowsSeed<'_> {
    type Value = Vec<IndexerSearchResult>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for RowsSeed<'_> {
    type Value = Vec<IndexerSearchResult>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a list of results")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        // Not shrunk at the end: that may copy the rows, which costs more than
        // the spare slots of a list that lives as long as one search.
        let mut results = Vec::new();
        match self.0 {
            JsonRows::Convert(context) => {
                while let Some(row) = seq.next_element::<PluginSearchResult>()? {
                    results.push(context.result(row));
                }
            }
            JsonRows::Note(found) => {
                while let Some(IgnoredAny) = seq.next_element()? {
                    found.set(true);
                }
            }
        }
        Ok(results)
    }
}

/// A `PluginSearchResponse`.
struct PageSeed<'r> {
    rows: JsonRows<'r>,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum PageField {
    Results,
    ApiCurrent,
    ApiMax,
    GrabCurrent,
    GrabMax,
    NextCursor,
    #[serde(other)]
    Unknown,
}

impl<'de> DeserializeSeed<'de> for PageSeed<'_> {
    type Value = SearchPage;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for PageSeed<'_> {
    type Value = SearchPage;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a search response")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut results = None;
        let mut api_current = None;
        let mut api_max = None;
        let mut grab_current = None;
        let mut grab_max = None;
        let mut next_cursor = None;
        while let Some(field) = map.next_key()? {
            match field {
                PageField::Results => {
                    read_once_seed(&mut results, &mut map, "results", RowsSeed(self.rows))?;
                }
                PageField::ApiCurrent => read_once(&mut api_current, &mut map, "api_current")?,
                PageField::ApiMax => read_once(&mut api_max, &mut map, "api_max")?,
                PageField::GrabCurrent => read_once(&mut grab_current, &mut map, "grab_current")?,
                PageField::GrabMax => read_once(&mut grab_max, &mut map, "grab_max")?,
                PageField::NextCursor => read_once(&mut next_cursor, &mut map, "next_cursor")?,
                PageField::Unknown => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(SearchPage {
            results: results.unwrap_or_default(),
            api_current: api_current.flatten(),
            api_max: api_max.flatten(),
            grab_current: grab_current.flatten(),
            grab_max: grab_max.flatten(),
            next_cursor: next_cursor.flatten(),
        })
    }
}

/// A `PluginResult<PluginSearchResponse>`.
struct ReplySeed<'r> {
    rows: JsonRows<'r>,
}

#[derive(Deserialize)]
#[serde(variant_identifier, rename_all = "snake_case")]
enum ReplyVariant {
    Ok,
    Err,
}

impl<'de> DeserializeSeed<'de> for ReplySeed<'_> {
    type Value = SearchReply;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_enum("PluginResult", &["ok", "err"], self)
    }
}

impl<'de> Visitor<'de> for ReplySeed<'_> {
    type Value = SearchReply;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a search result")
    }

    fn visit_enum<A: EnumAccess<'de>>(self, access: A) -> Result<Self::Value, A::Error> {
        let (variant, content) = access.variant()?;
        match variant {
            ReplyVariant::Ok => content
                .newtype_variant_seed(PageSeed { rows: self.rows })
                .map(SearchReply::Answered),
            ReplyVariant::Err => content.newtype_variant_seed(ErrorSeed { rows: self.rows }),
        }
    }
}

/// A `PluginError`.
struct ErrorSeed<'r> {
    rows: JsonRows<'r>,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum ErrorField {
    Code,
    PublicMessage,
    DebugMessage,
    RetryAfterSeconds,
    Details,
    #[serde(other)]
    Unknown,
}

impl<'de> DeserializeSeed<'de> for ErrorSeed<'_> {
    type Value = SearchReply;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for ErrorSeed<'_> {
    type Value = SearchReply;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a plugin error")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut code: Option<PluginErrorCode> = None;
        let mut public_message: Option<String> = None;
        let mut debug_message = None;
        let mut retry_after_seconds = None;
        let mut details = None;
        while let Some(field) = map.next_key()? {
            match field {
                ErrorField::Code => read_once(&mut code, &mut map, "code")?,
                ErrorField::PublicMessage => {
                    read_once(&mut public_message, &mut map, "public_message")?;
                }
                ErrorField::DebugMessage => {
                    read_once(&mut debug_message, &mut map, "debug_message")?;
                }
                ErrorField::RetryAfterSeconds => {
                    read_once(&mut retry_after_seconds, &mut map, "retry_after_seconds")?;
                }
                ErrorField::Details => {
                    let seed = MaybeDetailsSeed { rows: self.rows };
                    read_once_seed(&mut details, &mut map, "details", seed)?;
                }
                ErrorField::Unknown => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        let code = required(code, "code")?;
        let public_message = required(public_message, "public_message")?;
        let details = match details.flatten() {
            Some(SearchErrorDetails::Partial {
                page,
                reason,
                retry_after_seconds,
            }) => {
                return Ok(SearchReply::Partial {
                    page,
                    reason,
                    retry_after_seconds,
                });
            }
            Some(SearchErrorDetails::WithoutRows(details)) => {
                Some(PluginErrorDetails::IndexerSearch(details))
            }
            None => None,
        };
        Ok(SearchReply::Failed(PluginError {
            code,
            public_message,
            debug_message: debug_message.flatten(),
            retry_after_seconds: retry_after_seconds.flatten(),
            details,
        }))
    }
}

/// The details of a search's error.
enum SearchErrorDetails {
    Partial {
        page: SearchPage,
        reason: IndexerSearchIncompleteReason,
        retry_after_seconds: Option<i64>,
    },
    WithoutRows(IndexerSearchPluginError),
}

/// An optional `PluginErrorDetails`.
struct MaybeDetailsSeed<'r> {
    rows: JsonRows<'r>,
}

impl<'de> DeserializeSeed<'de> for MaybeDetailsSeed<'_> {
    type Value = Option<SearchErrorDetails>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_option(self)
    }
}

impl<'de> Visitor<'de> for MaybeDetailsSeed<'_> {
    type Value = Option<SearchErrorDetails>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the details of a plugin error")
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer
            .deserialize_map(DetailsVisitor { rows: self.rows })
            .map(Some)
    }
}

/// A `PluginErrorDetails`: its `kind`, and a `value` of that kind.
struct DetailsVisitor<'r> {
    rows: JsonRows<'r>,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum DetailsField {
    Kind,
    Value,
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum DetailsKind {
    IndexerSearch,
}

impl<'de> Visitor<'de> for DetailsVisitor<'_> {
    type Value = SearchErrorDetails;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the details of a plugin error")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut kind = None;
        let mut value = None;
        while let Some(field) = map.next_key()? {
            match field {
                DetailsField::Kind => read_once(&mut kind, &mut map, "kind")?,
                DetailsField::Value => {
                    let seed = SearchErrorSeed { rows: self.rows };
                    read_once_seed(&mut value, &mut map, "value", seed)?;
                }
                DetailsField::Unknown => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        // The one kind there is says what `value` was read as.
        let DetailsKind::IndexerSearch = required(kind, "kind")?;
        required(value, "value")
    }
}

/// An `IndexerSearchPluginError`: its `code`, and beside it the members of that
/// code.
struct SearchErrorSeed<'r> {
    rows: JsonRows<'r>,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum SearchErrorField {
    Code,
    Response,
    Reason,
    RetryAfterSeconds,
    Kind,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SearchErrorCode {
    PartialResults,
    Deferred,
    InvalidResponse,
}

impl SearchErrorCode {
    /// Whether an error of this code has the member. One it does not have is
    /// skipped, whatever it holds.
    const fn has(self, field: &SearchErrorField) -> bool {
        match field {
            SearchErrorField::Code => true,
            SearchErrorField::Response => matches!(self, Self::PartialResults),
            SearchErrorField::Reason | SearchErrorField::RetryAfterSeconds => {
                matches!(self, Self::PartialResults | Self::Deferred)
            }
            SearchErrorField::Kind => matches!(self, Self::InvalidResponse),
            SearchErrorField::Unknown => false,
        }
    }
}

impl<'de> DeserializeSeed<'de> for SearchErrorSeed<'_> {
    type Value = SearchErrorDetails;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for SearchErrorSeed<'_> {
    type Value = SearchErrorDetails;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the details of a search error")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut code: Option<SearchErrorCode> = None;
        let mut response = None;
        let mut reason = None;
        let mut retry_after_seconds = None;
        let mut kind: Option<IndexerSearchInvalidResponseKind> = None;
        while let Some(field) = map.next_key()? {
            // The SDK writes the code first. Until it is known every member
            // is read as what its name stands for.
            if code.is_some_and(|code| !code.has(&field)) {
                map.next_value::<IgnoredAny>()?;
                continue;
            }
            match field {
                SearchErrorField::Code => read_once(&mut code, &mut map, "code")?,
                SearchErrorField::Response => {
                    let seed = PageSeed { rows: self.rows };
                    read_once_seed(&mut response, &mut map, "response", seed)?;
                }
                SearchErrorField::Reason => read_once(&mut reason, &mut map, "reason")?,
                SearchErrorField::RetryAfterSeconds => {
                    read_once(&mut retry_after_seconds, &mut map, "retry_after_seconds")?;
                }
                SearchErrorField::Kind => read_once(&mut kind, &mut map, "kind")?,
                SearchErrorField::Unknown => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(match required(code, "code")? {
            SearchErrorCode::PartialResults => SearchErrorDetails::Partial {
                page: required(response, "response")?,
                reason: required(reason, "reason")?,
                retry_after_seconds: retry_after_seconds.flatten(),
            },
            SearchErrorCode::Deferred => {
                SearchErrorDetails::WithoutRows(IndexerSearchPluginError::Deferred {
                    reason: required(reason, "reason")?,
                    retry_after_seconds: retry_after_seconds.flatten(),
                })
            }
            SearchErrorCode::InvalidResponse => {
                SearchErrorDetails::WithoutRows(IndexerSearchPluginError::InvalidResponse {
                    kind: required(kind, "kind")?,
                })
            }
        })
    }
}

/// A `PluginSearchStrategyEvent`.
struct EventSeed<'r> {
    rows: JsonRows<'r>,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum EventField {
    StrategyId,
    Result,
    #[serde(other)]
    Unknown,
}

impl<'de> DeserializeSeed<'de> for EventSeed<'_> {
    type Value = (String, SearchReply);

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for EventSeed<'_> {
    type Value = (String, SearchReply);

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a strategy event")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut strategy_id = None;
        let mut result = None;
        while let Some(field) = map.next_key()? {
            match field {
                EventField::StrategyId => read_once(&mut strategy_id, &mut map, "strategy_id")?,
                EventField::Result => {
                    let seed = ReplySeed { rows: self.rows };
                    read_once_seed(&mut result, &mut map, "result", seed)?;
                }
                EventField::Unknown => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok((
            required(strategy_id, "strategy_id")?,
            required(result, "result")?,
        ))
    }
}

// ---------------------------------------------------------------------------
// What a result says beside its typed fields
// ---------------------------------------------------------------------------

#[cfg(test)]
pub(crate) fn merge_result_extra(
    result: &PluginSearchResult,
) -> HashMap<String, serde_json::Value> {
    merge_result_extra_from(result, result.provider_extra.clone())
}

/// The result's typed fields as extra entries, with `provider_extra` (taken
/// out of the result by the caller, never copied) filling every key the typed
/// fields left unset.
fn merge_result_extra_from(
    result: &PluginSearchResult,
    provider_extra: HashMap<String, serde_json::Value>,
) -> HashMap<String, serde_json::Value> {
    let mut extra = HashMap::new();

    insert_value(&mut extra, "source_kind", result.source_kind);
    insert_value(&mut extra, "protocol", result.protocol);

    let normalized_external_ids = normalize_external_ids(
        result
            .external_ids
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str())),
    );
    if !normalized_external_ids.is_empty() {
        insert_json(&mut extra, "external_ids", &normalized_external_ids);
        if let Some(imdb_id) = normalized_external_ids.get("imdb_id") {
            insert_json(&mut extra, "response_imdbid", imdb_id);
        }
        if let Some(tvdb_id) = normalized_external_ids.get("tvdb_id") {
            insert_json(&mut extra, "response_tvdbid", tvdb_id);
        }
        if let Some(anidb_id) = normalized_external_ids.get("anidb_id") {
            insert_json(&mut extra, "response_anidbid", anidb_id);
        }
    }

    if !result.categories.is_empty() {
        insert_json(&mut extra, "categories", &result.categories);
    }
    if !result.provider_categories.is_empty() {
        insert_json(
            &mut extra,
            "provider_categories",
            &result.provider_categories,
        );
    }

    if let Some(magnet_url) = result.magnet_url.as_deref() {
        insert_json(&mut extra, "magnet_url", magnet_url);
        insert_json(&mut extra, "magnet_uri", magnet_url);
    }

    let info_hash_v1 = normalize_indexer_info_hash(result.info_hash_v1.as_deref())
        .filter(|value| value.len() == 40);
    let info_hash_v2 = normalize_indexer_info_hash(result.info_hash_v2.as_deref())
        .filter(|value| value.len() == 64);
    if let Some(info_hash_v1) = info_hash_v1.as_deref() {
        insert_json(&mut extra, "info_hash_v1", info_hash_v1);
        insert_json(&mut extra, "info_hash", info_hash_v1);
    }
    if let Some(info_hash_v2) = info_hash_v2.as_deref() {
        insert_json(&mut extra, "info_hash_v2", info_hash_v2);
    }

    insert_value(&mut extra, "seeders", result.seeders);
    insert_value(&mut extra, "peers", result.peers);
    insert_value(&mut extra, "leechers", result.leechers);
    insert_value(
        &mut extra,
        "download_volume_factor",
        result.download_volume_factor,
    );
    insert_value(
        &mut extra,
        "upload_volume_factor",
        result.upload_volume_factor,
    );
    insert_value(
        &mut extra,
        "downloadvolumefactor",
        result.download_volume_factor,
    );
    insert_value(
        &mut extra,
        "uploadvolumefactor",
        result.upload_volume_factor,
    );
    insert_value(&mut extra, "origin", result.origin.as_deref());
    insert_value(&mut extra, "source", result.source.as_deref());
    insert_value(&mut extra, "container", result.container.as_deref());
    insert_value(&mut extra, "codec", result.codec.as_deref());
    insert_value(&mut extra, "resolution", result.resolution.as_deref());

    if !result.indexer_flags.is_empty() {
        insert_json(&mut extra, "indexer_flags", &result.indexer_flags);
    }

    insert_value(&mut extra, "comment_url", result.comment_url.as_deref());
    insert_value(&mut extra, "minimum_seed_ratio", result.minimum_seed_ratio);
    insert_value(
        &mut extra,
        "minimum_seed_time_minutes",
        result.minimum_seed_time_minutes,
    );
    insert_value(
        &mut extra,
        "season_pack_seed_ratio",
        result.season_pack_seed_ratio,
    );
    insert_value(
        &mut extra,
        "season_pack_seed_time_minutes",
        result.season_pack_seed_time_minutes,
    );

    for (key, value) in provider_extra {
        extra.entry(key).or_insert(value);
    }

    extra
}

/// Lift the indexer-asserted response attrs the auto evaluator consumes (the
/// A2(2) id disambiguator and the D2 category veto) out of the merged extra map.
/// Both the SDK-typed `external_ids`/`categories` fields and the `response_*`
/// keys plugins set directly through `provider_extra` land there, so a single
/// read covers every plugin shape without touching the ABI.
pub(crate) fn response_attributes(
    extra: &HashMap<String, serde_json::Value>,
    standard_category_names: bool,
) -> IndexerResponseAttributes {
    let external_ids = extra
        .get("external_ids")
        .and_then(|value| value.as_object());
    let response_id = |normalized_key: &str, response_key: &str| {
        external_ids
            .and_then(|ids| ids.get(normalized_key))
            .or_else(|| extra.get(response_key))
            .and_then(response_attribute_id)
    };

    IndexerResponseAttributes {
        tvdb_id: response_id("tvdb_id", "response_tvdbid"),
        tmdb_id: response_id("tmdb_id", "response_tmdbid"),
        imdb_id: response_id("imdb_id", "response_imdbid"),
        anidb_id: response_id("anidb_id", "response_anidbid"),
        categories: response_attribute_categories(extra, standard_category_names),
        ..Default::default()
    }
}

/// The Cardigann engine names a result's categories with the standard Newznab
/// names its definition maps to; no other plugin's category names are read as
/// standard ones.
fn names_standard_categories(descriptor: &PluginDescriptor) -> bool {
    descriptor.id == "cardigann-engine" && descriptor.provider_type() == "cardigann"
}

/// Newznab writes `0` for "no id", so it is treated as absence rather than as a
/// disagreeing assertion.
fn response_attribute_id(value: &serde_json::Value) -> Option<String> {
    response_attribute_text(value).filter(|value| value != "0")
}

/// Categories from both the SDK-typed field and the provider-specific list, in
/// indexer order, deduped — a dual-categorized item keeps every value so the
/// set-level rule can find the compatible one.
///
/// With `standard_category_names`, a standard Newznab category the result
/// names (`Audio/Lossless`) becomes its id (`3040`); site categories stay as
/// the site gives them.
fn response_attribute_categories(
    extra: &HashMap<String, serde_json::Value>,
    standard_category_names: bool,
) -> Vec<String> {
    let mut categories: Vec<String> = Vec::new();
    for key in ["categories", "provider_categories"] {
        let Some(values) = extra.get(key).and_then(|value| value.as_array()) else {
            continue;
        };
        for category in values.iter().filter_map(response_attribute_text) {
            let category = if standard_category_names && key == "categories" {
                scryer_domain::newznab_categories::newznab_standard_category_id(&category)
                    .map_or(category, |id| id.to_string())
            } else {
                category
            };
            if !categories.contains(&category) {
                categories.push(category);
            }
        }
    }
    categories
}

fn response_attribute_text(value: &serde_json::Value) -> Option<String> {
    let text = match value {
        serde_json::Value::String(text) => text.trim().to_string(),
        serde_json::Value::Number(number) => number.to_string(),
        _ => return None,
    };
    (!text.is_empty()).then_some(text)
}

fn explicit_source_kind(
    result: &PluginSearchResult,
    extra: &HashMap<String, serde_json::Value>,
) -> Option<DownloadSourceKind> {
    match result.source_kind {
        Some(IndexerSourceKind::Usenet) => Some(DownloadSourceKind::NzbUrl),
        Some(IndexerSourceKind::Http) => Some(DownloadSourceKind::HttpResource),
        Some(IndexerSourceKind::Torrent) => {
            if result
                .magnet_url
                .as_deref()
                .is_some_and(is_valid_magnet_uri)
                || extra
                    .get("magnet_uri")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(is_valid_magnet_uri)
            {
                Some(DownloadSourceKind::MagnetUri)
            } else {
                Some(DownloadSourceKind::TorrentFile)
            }
        }
        Some(IndexerSourceKind::Generic) | None => match result.protocol {
            Some(IndexerProtocol::Usenet) => Some(DownloadSourceKind::NzbUrl),
            Some(IndexerProtocol::Http) => Some(DownloadSourceKind::HttpResource),
            Some(IndexerProtocol::Torrent) => {
                if result
                    .magnet_url
                    .as_deref()
                    .is_some_and(is_valid_magnet_uri)
                    || extra
                        .get("magnet_uri")
                        .and_then(serde_json::Value::as_str)
                        .is_some_and(is_valid_magnet_uri)
                {
                    Some(DownloadSourceKind::MagnetUri)
                } else {
                    Some(DownloadSourceKind::TorrentFile)
                }
            }
            _ => None,
        },
    }
}

pub(crate) fn plugin_password_hint(
    result: &PluginSearchResult,
    extra: &HashMap<String, serde_json::Value>,
) -> Option<String> {
    // Both fields come from the indexer, and plugins forward whatever the
    // indexer's password attribute held, so a protection marker can arrive in
    // the typed hint as well as in the legacy provider-extra field.
    result
        .password_hint
        .as_deref()
        .filter(|value| !is_password_protection_marker(value))
        .and_then(|value| normalize_release_password(Some(value)))
        .or_else(|| {
            extra
                .get("password")
                .and_then(|value| value.as_str())
                .filter(|value| !is_password_protection_marker(value))
                .and_then(|value| normalize_release_password(Some(value)))
        })
}

fn insert_json<T: serde::Serialize>(
    extra: &mut HashMap<String, serde_json::Value>,
    key: &str,
    value: T,
) {
    if !extra.contains_key(key)
        && let Ok(value) = serde_json::to_value(value)
    {
        if value.is_null() {
            return;
        }
        extra.insert(key.to_string(), value);
    }
}

fn insert_value<T: serde::Serialize>(
    extra: &mut HashMap<String, serde_json::Value>,
    key: &str,
    value: T,
) {
    insert_json(extra, key, value);
}
