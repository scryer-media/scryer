//! Translates Sonarr and Radarr custom-format JSON into Rego rules.
//!
//! The translation is a pure function of the custom formats, their source
//! application, and the scores to give them. It stores nothing. A paste
//! becomes one module the operator reviews in the rule editor before saving;
//! [`translate_arr_custom_format`] turns one format read from a running
//! instance into a module of its own.

mod document;
mod inspection;
mod js;
mod onig;
mod rego;
mod specifications;
mod translate;

#[cfg(test)]
mod tests;

use crate::error_reasons::arr_custom_formats as reasons;
use crate::{AppError, RefusalFact};
use scryer_codec::json::JsonError;
use scryer_codec::json::lenient::{Array, OptionalObject, Scalar};
use std::collections::HashMap;

crate::reason_codes! {
    /// Every reason the refusal of a paste of custom formats that cannot be read at
    /// all can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum ArrCustomFormatReason {
        /// The pasted custom-format JSON is larger than the import accepts.
        JsonTooLarge => "ARR_CUSTOM_FORMAT_JSON_TOO_LARGE",
        /// The pasted text is not valid JSON.
        JsonInvalid => "ARR_CUSTOM_FORMAT_JSON_INVALID",
        /// The pasted JSON is an empty array.
        FormatsEmpty => "ARR_CUSTOM_FORMAT_FORMATS_EMPTY",
        /// The pasted JSON holds more custom formats than one import accepts.
        FormatsTooMany => "ARR_CUSTOM_FORMAT_FORMATS_TOO_MANY",
    }
}

/// The largest paste accepted, in UTF-8 bytes.
pub const MAX_PASTED_JSON_BYTES: usize = 16 * 1024 * 1024;
/// The most custom formats one paste may hold.
pub const MAX_FORMATS: usize = inspection::MAX_FORMATS;

/// Stable diagnostic codes. Clients branch on these, never on the message.
pub mod codes {
    /// A pasted custom format is not a JSON object.
    pub const FORMAT_INVALID: &str = "arr.format.invalid";
    /// A pasted custom format has no name.
    pub const FORMAT_NAME_MISSING: &str = "arr.format.name_missing";
    /// A pasted custom format has no specifications.
    pub const FORMAT_SPECIFICATIONS_MISSING: &str = "arr.format.specifications_missing";
    /// A format lists more specifications than the import reads.
    pub const SPECIFICATIONS_TOO_MANY: &str = "arr.specifications.too_many";
    /// A specification is malformed.
    pub const SPECIFICATION_INVALID: &str = "arr.specification.invalid";
    /// The exported score and `trash_scores.default` disagree.
    pub const SCORE_CONFLICT: &str = "arr.score.conflict";
    /// The format exceeds the specification limit.
    pub const FORMAT_TOO_LARGE: &str = "arr.format.too_large";
    /// No specification of the format survived inspection.
    pub const SPECIFICATIONS_EMPTY: &str = "arr.specifications.empty";
    /// No usable score was supplied for the format.
    pub const SCORE_INVALID: &str = "arr.score.invalid";
    /// A regex specification has no regex.
    pub const REGEX_VALUE_INVALID: &str = "regex.value_invalid";
    /// A regex holds a control character.
    pub const REGEX_CONTROL_CHARACTER: &str = "regex.control_character";
    /// A regex exceeds the length limit.
    pub const REGEX_TOO_LARGE: &str = "regex.too_large";
    /// A regex uses a backreference.
    pub const REGEX_BACKREFERENCE_UNSUPPORTED: &str = "regex.backreference_unsupported";
    /// A regex uses a .NET construct with no Rego equivalent.
    pub const REGEX_RE2_INCOMPATIBLE: &str = "regex.re2_incompatible";
    /// A regex could not be parsed or uses an unsupported construct.
    pub const REGEX_PARSE_FAILED: &str = "regex.parse_failed";
    /// A regex quantifies a positional assertion.
    pub const REGEX_QUANTIFIED_LOOKAROUND_UNSUPPORTED: &str =
        "regex.quantified_lookaround_unsupported";
    /// A specification carries fields the translator does not read.
    pub const FIELDS_UNSUPPORTED: &str = "arr.fields.unsupported";
    /// An edition specification outside Radarr.
    pub const EDITION_UNMAPPED: &str = "arr.edition.unmapped";
    /// The specification implementation is unknown.
    pub const IMPLEMENTATION_UNSUPPORTED: &str = "arr.implementation.unsupported";
    /// A specification value is not an integer.
    pub const VALUE_INVALID: &str = "arr.value.invalid";
    /// A resolution has no Scryer equivalent.
    pub const RESOLUTION_UNMAPPED: &str = "arr.resolution.unmapped";
    /// A source has no Scryer equivalent.
    pub const SOURCE_UNMAPPED: &str = "arr.source.unmapped";
    /// A quality modifier has no Scryer equivalent.
    pub const QUALITY_MODIFIER_UNMAPPED: &str = "arr.quality_modifier.unmapped";
    /// A release type has no Scryer equivalent.
    pub const RELEASE_TYPE_UNMAPPED: &str = "arr.release_type.unmapped";
    /// An indexer flag has no Scryer equivalent.
    pub const INDEXER_FLAG_UNMAPPED: &str = "arr.indexer_flag.unmapped";
    /// `exceptLanguage` is not a boolean.
    pub const LANGUAGE_INVALID: &str = "arr.language.invalid";
    /// A language has no Scryer equivalent.
    pub const LANGUAGE_UNMAPPED: &str = "arr.language.unmapped";
    /// Year conditions need metadata the rule input lacks.
    pub const YEAR_UNMAPPED: &str = "arr.year.unmapped";
    /// A size range is malformed.
    pub const RANGE_INVALID: &str = "arr.range.invalid";
    /// A size range exceeds exact integer precision.
    pub const RANGE_UNSAFE: &str = "arr.range.unsafe";

    /// Every diagnostic code the translator emits.
    pub const ALL: &[&str] = &[
        FORMAT_INVALID,
        FORMAT_NAME_MISSING,
        FORMAT_SPECIFICATIONS_MISSING,
        SPECIFICATIONS_TOO_MANY,
        SPECIFICATION_INVALID,
        SCORE_CONFLICT,
        FORMAT_TOO_LARGE,
        SPECIFICATIONS_EMPTY,
        SCORE_INVALID,
        REGEX_VALUE_INVALID,
        REGEX_CONTROL_CHARACTER,
        REGEX_TOO_LARGE,
        REGEX_BACKREFERENCE_UNSUPPORTED,
        REGEX_RE2_INCOMPATIBLE,
        REGEX_PARSE_FAILED,
        REGEX_QUANTIFIED_LOOKAROUND_UNSUPPORTED,
        FIELDS_UNSUPPORTED,
        EDITION_UNMAPPED,
        IMPLEMENTATION_UNSUPPORTED,
        VALUE_INVALID,
        RESOLUTION_UNMAPPED,
        SOURCE_UNMAPPED,
        QUALITY_MODIFIER_UNMAPPED,
        RELEASE_TYPE_UNMAPPED,
        INDEXER_FLAG_UNMAPPED,
        LANGUAGE_INVALID,
        LANGUAGE_UNMAPPED,
        YEAR_UNMAPPED,
        RANGE_INVALID,
        RANGE_UNSAFE,
    ];
}

/// The application a custom-format export came from. Sonarr and Radarr number
/// sources and indexer flags differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrSourceApplication {
    Sonarr,
    Radarr,
}

impl ArrSourceApplication {
    /// The product name the application reports as `appName`.
    pub const fn product_name(self) -> &'static str {
        match self {
            Self::Sonarr => "Sonarr",
            Self::Radarr => "Radarr",
        }
    }

    /// The application a reported `appName` names: trimmed, ASCII case
    /// ignored. `None` for an empty or any other name.
    pub fn from_reported_name(name: &str) -> Option<Self> {
        let name = name.trim();
        [Self::Sonarr, Self::Radarr]
            .into_iter()
            .find(|app| name.eq_ignore_ascii_case(app.product_name()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrDiagnosticSeverity {
    Error,
    Warning,
    Info,
}

/// One finding about the paste. `code` is one of [`codes::ALL`].
#[derive(Debug, Clone, PartialEq)]
pub struct ArrDiagnostic {
    pub code: &'static str,
    pub severity: ArrDiagnosticSeverity,
    pub message: String,
    /// JSON-path-like location in the pasted document, when known.
    pub location: Option<String>,
    pub format_id: Option<String>,
    pub specification_index: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrSpecificationSummary {
    pub index: usize,
    pub implementation: String,
    pub name: String,
    pub negate: bool,
    pub required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrFormatStatus {
    Translated,
    Disabled,
}

/// One pasted format: what inspection read, and how translation went.
#[derive(Debug, Clone, PartialEq)]
pub struct ArrTranslatedFormat {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub status: ArrFormatStatus,
    pub diagnostics: Vec<ArrDiagnostic>,
    /// Scores the export suggests, labelled as exported, in export order.
    pub suggested_scores: Vec<(String, f64)>,
    pub specifications: Vec<ArrSpecificationSummary>,
    pub inspection_diagnostics: Vec<ArrDiagnostic>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrCustomFormatTranslation {
    pub rego_source: String,
    pub name: String,
    pub description: String,
    pub applied_facets: Vec<String>,
    pub formats: Vec<ArrTranslatedFormat>,
    /// Diagnostics of the disabled formats.
    pub diagnostics: Vec<ArrDiagnostic>,
    /// Everything inspection found, including formats it could not read.
    pub inspection_diagnostics: Vec<ArrDiagnostic>,
}

/// A paste the translator cannot read at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrImportRefusal {
    JsonTooLarge,
    JsonInvalid,
    FormatsEmpty,
    FormatsTooMany,
}

impl ArrImportRefusal {
    pub fn reason(self) -> ArrCustomFormatReason {
        match self {
            Self::JsonTooLarge => ArrCustomFormatReason::JsonTooLarge,
            Self::JsonInvalid => ArrCustomFormatReason::JsonInvalid,
            Self::FormatsEmpty => ArrCustomFormatReason::FormatsEmpty,
            Self::FormatsTooMany => ArrCustomFormatReason::FormatsTooMany,
        }
    }

    pub fn message(self) -> String {
        match self {
            Self::JsonTooLarge => {
                format!("Paste no more than {MAX_PASTED_JSON_BYTES} bytes of JSON.")
            }
            Self::JsonInvalid => "Paste valid JSON exported by Sonarr or Radarr.".to_string(),
            Self::FormatsEmpty => "Paste at least one custom format.".to_string(),
            Self::FormatsTooMany => {
                format!("Paste no more than {MAX_FORMATS} custom formats at once.")
            }
        }
    }

    fn facts(self) -> Vec<RefusalFact> {
        match self {
            Self::JsonTooLarge => vec![RefusalFact::new(
                reasons::MAX_BYTES_FACT,
                MAX_PASTED_JSON_BYTES.to_string(),
            )],
            Self::FormatsTooMany => vec![RefusalFact::new(
                reasons::MAX_FORMATS_FACT,
                MAX_FORMATS.to_string(),
            )],
            Self::JsonInvalid | Self::FormatsEmpty => Vec::new(),
        }
    }
}

impl ArrImportRefusal {
    pub fn into_app_error(self) -> AppError {
        AppError::validation_refused_with_facts(self.reason(), self.message(), self.facts())
    }
}

/// How a single translated format scores a release it matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArrFormatScoring {
    /// The same score under every quality profile.
    Literal(i32),
    /// A score per Scryer quality profile name, read with
    /// `input.profile.name`. A profile the table does not list scores nothing.
    ProfileTable(Vec<(String, i32)>),
    /// Scores 0. The per-profile table follows the module's notes as a
    /// commented-out block for the operator to adapt.
    ReviewTable(Vec<(String, i32)>),
}

/// One custom format translated into its own module.
#[derive(Debug, Clone, PartialEq)]
pub struct ArrSingleFormatTranslation {
    /// The format's name, when inspection could read one.
    pub name: Option<String>,
    /// `None` when inspection could not read the format at all.
    pub status: Option<ArrFormatStatus>,
    /// The module, present only when the format translated.
    pub rego_source: Option<String>,
    /// Everything inspection and translation found about the format.
    pub diagnostics: Vec<ArrDiagnostic>,
}

/// One custom format as `GET /api/v3/customformat` lists it, read once and
/// kept in memory for the run.
#[derive(Debug, Clone)]
pub struct ArrCustomFormat(OptionalObject<document::FormatDocument<'static>>);

impl ArrCustomFormat {
    /// Reads a list body in one pass. `Ok(None)` when it is not a list; the
    /// error is only ever invalid JSON. A list element that is not an object
    /// reads, and translates as unreadable.
    pub fn list_from_body(body: &str) -> Result<Option<Vec<Self>>, JsonError> {
        let list = scryer_codec::json::from_str::<
            Array<OptionalObject<document::FormatDocument<'_>>>,
        >(body)?;
        Ok(list.into_items().map(|formats| {
            formats
                .into_iter()
                .map(|format| {
                    Self(OptionalObject(
                        format.0.map(document::FormatDocument::into_owned),
                    ))
                })
                .collect()
        }))
    }

    /// The format's `id`, when it is an integer.
    pub fn id(&self) -> Option<i64> {
        self.0.0.as_ref()?.id.as_ref().and_then(Scalar::as_i64)
    }

    /// The format's `name` as sent, when it is a string.
    pub fn name(&self) -> Option<&str> {
        self.0.0.as_ref()?.name.as_ref().and_then(Scalar::as_str)
    }
}

/// The facets a rule translated from `source` applies to: those whose titles
/// that application manages.
pub fn arr_source_facets(source: ArrSourceApplication) -> Vec<String> {
    let entity = match source {
        ArrSourceApplication::Radarr => crate::MetadataEntity::Movie,
        ArrSourceApplication::Sonarr => crate::MetadataEntity::Series,
    };
    crate::facet_definitions()
        .iter()
        .filter(|definition| definition.metadata_entity == entity)
        .map(|definition| definition.id.to_string())
        .collect()
}

/// Inspects and translates one custom format, as `GET /api/v3/customformat`
/// lists it, into a module of its own. `notes` become the module's trailing
/// comments; `review_notes` head the commented-out block of a
/// [`ArrFormatScoring::ReviewTable`].
pub fn translate_arr_custom_format(
    source: ArrSourceApplication,
    raw: &ArrCustomFormat,
    scoring: &ArrFormatScoring,
    notes: &[String],
    review_notes: &[String],
) -> ArrSingleFormatTranslation {
    let unreadable = || ArrSingleFormatTranslation {
        name: None,
        status: None,
        rego_source: None,
        diagnostics: vec![ArrDiagnostic {
            code: codes::FORMAT_INVALID,
            severity: ArrDiagnosticSeverity::Error,
            message: "A custom format must be an object.".to_string(),
            location: Some("$".to_string()),
            format_id: None,
            specification_index: None,
        }],
    };
    if raw.0.0.is_none() {
        return unreadable();
    }
    // One object is one format, so the batch refusals cannot occur.
    let Ok(inspected) = inspection::inspect_format(&raw.0, source) else {
        return unreadable();
    };
    let Some(format) = inspected.formats.into_iter().next() else {
        return ArrSingleFormatTranslation {
            name: None,
            status: None,
            rego_source: None,
            diagnostics: inspected.diagnostics,
        };
    };
    let (rego_source, outcome) = translate::translate_single(&format, scoring, notes, review_notes);
    let diagnostics = if outcome.status == ArrFormatStatus::Disabled {
        outcome.diagnostics
    } else {
        format.inspection_diagnostics
    };
    ArrSingleFormatTranslation {
        name: Some(format.name),
        status: Some(outcome.status),
        rego_source,
        diagnostics,
    }
}

/// Inspects and translates pasted custom-format JSON. Formats without a score
/// in `scores` translate as disabled, so an empty map reviews the paste.
pub fn translate_arr_custom_formats(
    source: ArrSourceApplication,
    json: &str,
    scores: &HashMap<String, i32>,
) -> Result<ArrCustomFormatTranslation, ArrImportRefusal> {
    let inspected = inspection::inspect(json, source)?;
    let translated = translate::translate_formats(&inspected.formats, scores);
    let formats = inspected
        .formats
        .into_iter()
        .zip(translated.formats)
        .map(|(format, outcome)| ArrTranslatedFormat {
            specifications: format
                .specifications
                .iter()
                .map(|spec| ArrSpecificationSummary {
                    index: spec.index,
                    implementation: spec.implementation.clone(),
                    name: spec.name.clone(),
                    negate: spec.negate,
                    required: spec.required,
                })
                .collect(),
            id: format.id,
            name: format.name,
            description: format.description,
            status: outcome.status,
            diagnostics: outcome.diagnostics,
            suggested_scores: format.suggested_scores,
            inspection_diagnostics: format.inspection_diagnostics,
        })
        .collect();
    Ok(ArrCustomFormatTranslation {
        rego_source: translated.rego_source,
        name: translated.name,
        description: translated.description,
        applied_facets: translated.applied_facets,
        formats,
        diagnostics: translated.diagnostics,
        inspection_diagnostics: inspected.diagnostics,
    })
}
