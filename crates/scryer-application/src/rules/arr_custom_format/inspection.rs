//! Parses and normalizes pasted Sonarr or Radarr custom-format JSON.
//!
//! Lookups follow the JavaScript object semantics the exports were written
//! against: keys enumerate with array indexes first, and property names a
//! plain object inherits count as already defined.

use super::codes;
use super::document::{Field, FieldsDocument, FormatDocument, PastedDocument, ScoreTable};
use super::js::{OBJECT_PROTOTYPE_NAMES, js_number_to_string, js_trim, object_order};
use super::{
    ArrDiagnostic, ArrDiagnosticSeverity, ArrImportRefusal, ArrSourceApplication,
    MAX_PASTED_JSON_BYTES,
};
use scryer_codec::json::lenient::{Array, OptionalObject, Scalar};
use serde_json::Value;
use std::collections::HashMap;

pub(super) const MAX_FORMATS: usize = 1_000;
pub(super) const MAX_SPECIFICATIONS: usize = 1_000;

/// One normalized specification. `fields` keeps the pasted values.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Specification {
    pub(super) implementation: String,
    pub(super) name: String,
    pub(super) negate: bool,
    pub(super) required: bool,
    pub(super) fields: Vec<(String, Value)>,
    pub(super) index: usize,
}

impl Specification {
    pub(super) fn field(&self, name: &str) -> Option<&Value> {
        self.fields
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ImportedFormat {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) source: ArrSourceApplication,
    pub(super) specifications: Vec<Specification>,
    pub(super) suggested_scores: Vec<(String, f64)>,
    pub(super) description: Option<String>,
    pub(super) inspection_diagnostics: Vec<ArrDiagnostic>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Inspection {
    pub(super) formats: Vec<ImportedFormat>,
    pub(super) diagnostics: Vec<ArrDiagnostic>,
}

fn error(
    code: codes::ArrDiagnosticCode,
    message: impl Into<String>,
    location: String,
) -> ArrDiagnostic {
    ArrDiagnostic {
        code,
        severity: ArrDiagnosticSeverity::Error,
        message: message.into(),
        location: Some(location),
        format_id: None,
        specification_index: None,
    }
}

/// A non-blank string, trimmed.
fn string_value(value: &Field<'_>) -> Option<String> {
    let trimmed = js_trim(value.as_ref()?.as_str()?);
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn number_value(value: &Field<'_>) -> Option<f64> {
    value
        .as_ref()
        .and_then(Scalar::as_f64)
        .filter(|value| value.is_finite())
}

/// An object's entries as a parsed object holds them: a repeated key keeps
/// the position of its first occurrence and the value of its last.
fn merge_repeated<T>(entries: impl IntoIterator<Item = (String, T)>) -> Vec<(String, T)> {
    let mut positions: HashMap<String, usize> = HashMap::new();
    let mut merged: Vec<(String, T)> = Vec::new();
    for (key, value) in entries {
        match positions.get(&key).and_then(|&index| merged.get_mut(index)) {
            Some(slot) => slot.1 = value,
            None => {
                positions.insert(key.clone(), merged.len());
                merged.push((key, value));
            }
        }
    }
    merged
}

fn normalize_fields(value: Option<&FieldsDocument<'_>>) -> Option<Vec<(String, Value)>> {
    match value? {
        FieldsDocument::Object(entries) => Some(object_order(merge_repeated(
            entries
                .iter()
                .map(|(key, value)| (key.to_string(), value.clone())),
        ))),
        FieldsDocument::List(entries) => {
            let mut fields: Vec<(String, Value)> = Vec::new();
            for entry in entries {
                let entry = entry.0.as_ref()?;
                let name = string_value(&entry.name).or_else(|| string_value(&entry.key));
                let (Some(name), Some(value)) = (name, entry.value.as_ref()) else {
                    return None;
                };
                let inherited = OBJECT_PROTOTYPE_NAMES.contains(&name.as_str());
                if inherited || fields.iter().any(|(key, _)| *key == name) {
                    return None;
                }
                fields.push((name, value.clone()));
            }
            Some(object_order(fields))
        }
        FieldsDocument::Other => None,
    }
}

/// A flag's boolean, or `None` for any other value.
fn flag_value(flag: &Field<'_>) -> Option<bool> {
    flag.as_ref().and_then(Scalar::as_bool)
}

fn set_score(scores: &mut Vec<(String, f64)>, name: &str, value: f64) {
    // Assigning `__proto__` on a plain object never creates a key.
    if name == "__proto__" {
        return;
    }
    match scores.iter_mut().find(|(key, _)| key == name) {
        Some(entry) => entry.1 = value,
        None => scores.push((name.to_string(), value)),
    }
}

fn normalize_scores(
    raw: &FormatDocument<'_>,
    diagnostics: &mut Vec<ArrDiagnostic>,
    location: String,
) -> Vec<(String, f64)> {
    let mut result = Vec::new();
    // `a ?? b ?? c`: JSON `null` and a missing key both fall through.
    let table = [&raw.trash_scores, &raw.trash_scores_camel, &raw.scores]
        .into_iter()
        .find_map(Option::as_ref);
    if let Some(ScoreTable::Object(candidate)) = table {
        let entries = object_order(merge_repeated(
            candidate
                .iter()
                .map(|(key, value)| (key.to_string(), value)),
        ));
        for (name, score) in entries {
            if let Some(numeric) = number_value(score) {
                set_score(&mut result, &name, numeric);
            }
        }
    }
    if let Some(direct) = number_value(&raw.score) {
        let existing = result
            .iter()
            .find(|(key, _)| key == "default")
            .map(|(_, value)| *value);
        if existing.is_some_and(|existing| existing != direct) {
            diagnostics.push(ArrDiagnostic {
                severity: ArrDiagnosticSeverity::Warning,
                ..error(
                    codes::ArrDiagnosticCode::ScoreConflict,
                    "The exported score conflicts with trash_scores.default; choose a score explicitly.",
                    location,
                )
            });
            set_score(&mut result, "exported score", direct);
        } else {
            set_score(&mut result, "default", direct);
        }
    }
    object_order(result)
}

enum Normalized {
    Format(ImportedFormat),
    Refused(ArrDiagnostic),
}

fn normalize_format(
    raw: &OptionalObject<FormatDocument<'_>>,
    source: ArrSourceApplication,
    location: &str,
) -> Normalized {
    let Some(raw) = raw.0.as_ref() else {
        return Normalized::Refused(error(
            codes::ArrDiagnosticCode::FormatInvalid,
            "A custom format must be an object.",
            location.to_string(),
        ));
    };
    let Some(name) = string_value(&raw.name) else {
        return Normalized::Refused(error(
            codes::ArrDiagnosticCode::FormatNameMissing,
            "Custom format is missing a name.",
            format!("{location}.name"),
        ));
    };
    let raw_specifications = match &raw.specifications {
        Some(Array::Items(items)) if !items.is_empty() => items,
        _ => {
            return Normalized::Refused(error(
                codes::ArrDiagnosticCode::FormatSpecificationsMissing,
                "Custom format is missing its specifications array.",
                format!("{location}.specifications"),
            ));
        }
    };
    let mut diagnostics = Vec::new();
    if raw_specifications.len() > MAX_SPECIFICATIONS {
        diagnostics.push(error(
            codes::ArrDiagnosticCode::SpecificationsTooMany,
            format!("A format may contain at most {MAX_SPECIFICATIONS} specifications."),
            format!("{location}.specifications"),
        ));
    }
    let mut specifications = Vec::new();
    for (index, value) in raw_specifications
        .iter()
        .take(MAX_SPECIFICATIONS)
        .enumerate()
    {
        let spec_location = format!("{location}.specifications[{index}]");
        let Some(value) = value.0.as_ref() else {
            diagnostics.push(error(
                codes::ArrDiagnosticCode::SpecificationInvalid,
                "Specification must be an object.",
                spec_location,
            ));
            continue;
        };
        let implementation = string_value(&value.implementation);
        let spec_name = string_value(&value.name).or_else(|| implementation.clone());
        let fields = normalize_fields(value.fields.as_ref());
        // A present flag, `null` included, must be a boolean.
        let flag_invalid =
            |flag: &Option<Field<'_>>| flag.as_ref().is_some_and(|flag| flag_value(flag).is_none());
        let (Some(implementation), Some(spec_name), Some(fields)) =
            (implementation, spec_name, fields)
        else {
            diagnostics.push(error(
                codes::ArrDiagnosticCode::SpecificationInvalid,
                "Specification needs implementation, name, and unique fields.",
                spec_location,
            ));
            continue;
        };
        if flag_invalid(&value.negate) || flag_invalid(&value.required) {
            diagnostics.push(error(
                codes::ArrDiagnosticCode::SpecificationInvalid,
                "Specification needs implementation, name, and unique fields.",
                spec_location,
            ));
            continue;
        }
        specifications.push(Specification {
            implementation,
            name: spec_name,
            fields,
            negate: value.negate.as_ref().and_then(flag_value) == Some(true),
            required: value.required.as_ref().and_then(flag_value) == Some(true),
            index,
        });
    }
    // `trash_id ?? id ?? uuid ?? name`: `null` and a missing key fall through.
    let source_id = match [&raw.trash_id, &raw.id, &raw.uuid, &raw.name]
        .into_iter()
        .find_map(Option::as_ref)
    {
        Some(Scalar::Str(text)) => text.to_string(),
        Some(number @ (Scalar::Int(_) | Scalar::UInt(_) | Scalar::Float(_))) => {
            js_number_to_string(number.as_f64().unwrap_or(f64::NAN))
        }
        Some(Scalar::Bool(_) | Scalar::Null | Scalar::Composite) | None => name.clone(),
    };
    let id = format!("{location}:{source_id}");
    let suggested_scores = normalize_scores(raw, &mut diagnostics, format!("{location}.score"));
    for diagnostic in &mut diagnostics {
        diagnostic.format_id = Some(id.clone());
    }
    Normalized::Format(ImportedFormat {
        id,
        name,
        source,
        specifications,
        suggested_scores,
        description: string_value(&raw.description),
        inspection_diagnostics: diagnostics,
    })
}

/// Inspects one format read on its own, located at `$`.
pub(super) fn inspect_format(
    format: &OptionalObject<FormatDocument<'_>>,
    source: ArrSourceApplication,
) -> Result<Inspection, ArrImportRefusal> {
    inspect_formats(vec![format], false, source)
}

/// Inspects a single decoded document.
fn inspect_document(
    document: &PastedDocument<'_>,
    source: ArrSourceApplication,
) -> Result<Inspection, ArrImportRefusal> {
    match document {
        PastedDocument::List(items) => inspect_formats(items.iter().collect(), true, source),
        PastedDocument::One(item) => inspect_formats(vec![item], false, source),
    }
}

fn inspect_formats(
    raw_formats: Vec<&OptionalObject<FormatDocument<'_>>>,
    is_array: bool,
    source: ArrSourceApplication,
) -> Result<Inspection, ArrImportRefusal> {
    if raw_formats.is_empty() {
        return Err(ArrImportRefusal::FormatsEmpty);
    }
    if raw_formats.len() > MAX_FORMATS {
        return Err(ArrImportRefusal::FormatsTooMany);
    }
    let mut formats = Vec::new();
    let mut diagnostics = Vec::new();
    for (index, raw) in raw_formats.into_iter().enumerate() {
        let location = if is_array {
            format!("[{index}]")
        } else {
            "$".to_string()
        };
        match normalize_format(raw, source, &location) {
            Normalized::Format(format) => {
                diagnostics.extend(format.inspection_diagnostics.iter().cloned());
                formats.push(format);
            }
            Normalized::Refused(diagnostic) => diagnostics.push(diagnostic),
        }
    }
    Ok(Inspection {
        formats,
        diagnostics,
    })
}

/// Size-checks, parses, and inspects pasted JSON.
pub(super) fn inspect(
    json: &str,
    source: ArrSourceApplication,
) -> Result<Inspection, ArrImportRefusal> {
    if json.len() > MAX_PASTED_JSON_BYTES {
        return Err(ArrImportRefusal::JsonTooLarge);
    }
    // Every shape decodes, so only invalid JSON fails here.
    let document: PastedDocument<'_> =
        scryer_codec::json::from_str(json).map_err(|_| ArrImportRefusal::JsonInvalid)?;
    inspect_document(&document, source)
}
