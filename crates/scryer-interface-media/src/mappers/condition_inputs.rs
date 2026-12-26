//! Maps the filter condition inputs the catalog and discovery share.
//!
//! Every list and text has a ceiling far above anything a person builds in a
//! filter panel, so a client sending more is refused by name instead of
//! growing one statement without bound.

use scryer_application::{
    AppError, TitleCatalogNumberComparison, TitleCatalogRatingCondition, TitleCatalogTextOperator,
};
use scryer_interface_core::refusal;

use crate::types::{
    TitleCatalogNumberOperatorValue, TitleCatalogRatingConditionInput,
    TitleCatalogTextOperatorValue,
};

/// Most conditions of one kind (ratings, values, dates, texts or numbers).
pub const MAX_CONDITIONS_PER_KIND: usize = 64;
/// Most values one include or exclude list may hold.
pub const MAX_VALUES_PER_LIST: usize = 500;
/// Longest text or list value, in characters.
pub const MAX_VALUE_CHARS: usize = 512;

/// A refusal for a list past its ceiling.
pub fn too_many(what: &str, limit: usize) -> AppError {
    AppError::validation_refused(
        refusal::InterfaceReason::FilterConditionsTooMany,
        format!("filter {what} may hold at most {limit} entries"),
    )
}

/// Refuses `items` past `limit`.
pub fn check_count<T>(what: &str, items: &[T], limit: usize) -> Result<(), AppError> {
    if items.len() > limit {
        return Err(too_many(what, limit));
    }
    Ok(())
}

/// Trimmed, deduplicated, bounded values. A blank entry is refused with
/// `blank`, the reason code of the page's filter.
pub fn bounded_values(
    what: &str,
    values: Vec<String>,
    blank: refusal::InterfaceReason,
) -> Result<Vec<String>, AppError> {
    check_count(what, &values, MAX_VALUES_PER_LIST)?;
    let mut normalized: Vec<String> = Vec::with_capacity(values.len());
    for value in values {
        let value = value.trim();
        if value.is_empty() {
            return Err(AppError::validation_refused(
                blank,
                format!("filter {what} entries must not be blank"),
            ));
        }
        if value.chars().count() > MAX_VALUE_CHARS {
            return Err(value_too_long(what));
        }
        if !normalized.iter().any(|candidate| candidate == value) {
            normalized.push(value.to_string());
        }
    }
    Ok(normalized)
}

/// A refusal for a value past [`MAX_VALUE_CHARS`].
pub fn value_too_long(what: &str) -> AppError {
    AppError::validation_refused(
        refusal::InterfaceReason::FilterConditionValueTooLong,
        format!("filter {what} values may be at most {MAX_VALUE_CHARS} characters"),
    )
}

/// A refusal for bounds that are not finite, negative, or out of order.
pub fn range_invalid(what: &str) -> AppError {
    AppError::validation_refused(
        refusal::InterfaceReason::FilterConditionRangeInvalid,
        format!("filter {what} needs finite, non-negative bounds in order"),
    )
}

/// A comparison with bounds inside `0..=ceiling`.
pub fn comparison(
    what: &str,
    operator: TitleCatalogNumberOperatorValue,
    value: f64,
    maximum: Option<f64>,
    ceiling: f64,
) -> Result<TitleCatalogNumberComparison, AppError> {
    let in_range = |bound: f64| bound.is_finite() && (0.0..=ceiling).contains(&bound);
    if !in_range(value) {
        return Err(range_invalid(what));
    }
    Ok(match operator {
        TitleCatalogNumberOperatorValue::AtLeast => TitleCatalogNumberComparison::AtLeast(value),
        TitleCatalogNumberOperatorValue::AtMost => TitleCatalogNumberComparison::AtMost(value),
        TitleCatalogNumberOperatorValue::Exactly => TitleCatalogNumberComparison::Exactly(value),
        TitleCatalogNumberOperatorValue::Between => {
            let maximum = maximum
                .filter(|maximum| in_range(*maximum) && *maximum >= value)
                .ok_or_else(|| range_invalid(what))?;
            TitleCatalogNumberComparison::Between(value, maximum)
        }
    })
}

/// One rating condition, on its source's own scale.
pub fn rating_condition(
    input: TitleCatalogRatingConditionInput,
) -> Result<TitleCatalogRatingCondition, AppError> {
    // Spellings differ by client and provider ("Metacritic User",
    // "metacritic_user"), so compare in the form the store indexes.
    let spelled = input
        .source
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '_', '-'], "");
    let Some((source, scale)) = scryer_application::lists::evaluate::rating_source(&spelled) else {
        return Err(AppError::validation_refused(
            refusal::InterfaceReason::FilterRatingSourceUnknown,
            "filter rating condition names an unknown source".to_owned(),
        ));
    };
    if input.operator == TitleCatalogNumberOperatorValue::Exactly {
        return Err(range_invalid("rating condition"));
    }
    let comparison = comparison(
        "rating condition",
        input.operator,
        input.value,
        input.maximum,
        scale,
    )?;
    let minimum_votes = match input.minimum_votes {
        Some(votes) if votes < 0 => return Err(range_invalid("rating condition")),
        Some(0) | None => None,
        Some(votes) => Some(votes),
    };
    Ok(TitleCatalogRatingCondition {
        source: source.to_string(),
        source_aliases: scryer_application::lists::evaluate::rating_source_stored_aliases(source)
            .iter()
            .map(|alias| (*alias).to_string())
            .collect(),
        scale,
        comparison,
        minimum_votes,
    })
}

/// A text condition's value, trimmed and bounded. A blank value is refused
/// with `blank`, the reason code of the page's filter.
pub fn text_value(value: &str, blank: refusal::InterfaceReason) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::validation_refused(
            blank,
            "filter text conditions must not be blank".to_owned(),
        ));
    }
    if value.chars().count() > MAX_VALUE_CHARS {
        return Err(value_too_long("text condition"));
    }
    Ok(value.to_string())
}

/// The operator a text condition applies, and whether it is negated.
pub fn text_operator(value: TitleCatalogTextOperatorValue) -> (TitleCatalogTextOperator, bool) {
    match value {
        TitleCatalogTextOperatorValue::Contains => (TitleCatalogTextOperator::Contains, false),
        TitleCatalogTextOperatorValue::DoesNotContain => (TitleCatalogTextOperator::Contains, true),
        TitleCatalogTextOperatorValue::StartsWith => (TitleCatalogTextOperator::StartsWith, false),
        TitleCatalogTextOperatorValue::DoesNotStartWith => {
            (TitleCatalogTextOperator::StartsWith, true)
        }
        TitleCatalogTextOperatorValue::EndsWith => (TitleCatalogTextOperator::EndsWith, false),
        TitleCatalogTextOperatorValue::DoesNotEndWith => (TitleCatalogTextOperator::EndsWith, true),
        TitleCatalogTextOperatorValue::Is => (TitleCatalogTextOperator::Equals, false),
        TitleCatalogTextOperatorValue::IsNot => (TitleCatalogTextOperator::Equals, true),
    }
}
