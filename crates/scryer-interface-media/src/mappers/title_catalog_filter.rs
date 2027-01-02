//! Maps the catalog filter from GraphQL to the application. The catalog, the
//! Wanted page and the calendar all take it.
//!
//! Every list and text has a ceiling far above anything a person builds in
//! the filter panel, so a client sending more is refused by name instead of
//! growing one statement without bound.

use crate::mappers::condition_inputs::*;
use crate::types::*;
use chrono::NaiveDate;
use scryer_application::{
    AppError, CalendarEntryKind, CalendarFilter, CalendarTextCondition, TitleCatalogConditions,
    TitleCatalogContentStatus, TitleCatalogDateCondition, TitleCatalogDateKind,
    TitleCatalogDateRange, TitleCatalogFilter, TitleCatalogMonitoredShare,
    TitleCatalogNumberCondition, TitleCatalogNumberField, TitleCatalogPresence,
    TitleCatalogTextCondition, TitleCatalogTextField, TitleCatalogValueCondition,
    TitleCatalogValueField, TitleHistoryOccurred,
};
use scryer_domain::DomainEventActorKind;
use scryer_interface_core::refusal;

/// Largest day count a relative date condition accepts: about a century.
pub const MAX_RELATIVE_DAYS: i32 = 36_500;

/// Largest viewer clock offset a day range accepts, either way.
const MAX_UTC_OFFSET_MINUTES: i32 = 24 * 60 - 1;

/// The viewer's clock offset from UTC a filter sent; none reads UTC.
fn utc_offset_minutes(value: Option<i32>) -> Result<i32, AppError> {
    let minutes = value.unwrap_or(0);
    if (-MAX_UTC_OFFSET_MINUTES..=MAX_UTC_OFFSET_MINUTES).contains(&minutes) {
        Ok(minutes)
    } else {
        Err(date_invalid("needs a UTC offset of less than a day"))
    }
}

pub fn content_status(value: TitleCatalogContentStatusValue) -> TitleCatalogContentStatus {
    match value {
        TitleCatalogContentStatusValue::Continuing => TitleCatalogContentStatus::Continuing,
        TitleCatalogContentStatusValue::Ended => TitleCatalogContentStatus::Ended,
    }
}

pub fn value_field(value: TitleCatalogValueFieldValue) -> TitleCatalogValueField {
    match value {
        TitleCatalogValueFieldValue::OriginalLanguage => TitleCatalogValueField::OriginalLanguage,
        TitleCatalogValueFieldValue::Country => TitleCatalogValueField::Country,
        TitleCatalogValueFieldValue::Studio => TitleCatalogValueField::Studio,
        TitleCatalogValueFieldValue::Network => TitleCatalogValueField::Network,
        TitleCatalogValueFieldValue::AgeRating => TitleCatalogValueField::AgeRating,
        TitleCatalogValueFieldValue::MinimumAvailability => {
            TitleCatalogValueField::MinimumAvailability
        }
        TitleCatalogValueFieldValue::QualityProfile => TitleCatalogValueField::QualityProfile,
        TitleCatalogValueFieldValue::ReleaseGroup => TitleCatalogValueField::ReleaseGroup,
        TitleCatalogValueFieldValue::Resolution => TitleCatalogValueField::Resolution,
        TitleCatalogValueFieldValue::HdrFormat => TitleCatalogValueField::HdrFormat,
        TitleCatalogValueFieldValue::AudioCodec => TitleCatalogValueField::AudioCodec,
    }
}

fn date_invalid(message: &str) -> AppError {
    AppError::validation_refused(
        refusal::InterfaceReason::FilterDateInvalid,
        format!("title catalog date condition {message}"),
    )
}

fn parse_day(value: Option<&str>) -> Result<NaiveDate, AppError> {
    let value = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| date_invalid("needs a date"))?;
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| date_invalid("dates must be written YYYY-MM-DD"))
}

/// The day range and negation a date operator picks. Shared by every date
/// condition a filter takes.
pub fn date_range_from_input(
    operator: TitleCatalogDateOperatorValue,
    days: Option<i32>,
    date: Option<&str>,
    end_date: Option<&str>,
) -> Result<(TitleCatalogDateRange, bool), AppError> {
    let days = || -> Result<u32, AppError> {
        match days {
            Some(days) if (0..=MAX_RELATIVE_DAYS).contains(&days) => Ok(days as u32),
            _ => Err(date_invalid("needs a day count between 0 and 36500")),
        }
    };
    Ok(match operator {
        TitleCatalogDateOperatorValue::InNext => (TitleCatalogDateRange::Next(days()?), false),
        TitleCatalogDateOperatorValue::InLast => (TitleCatalogDateRange::Last(days()?), false),
        TitleCatalogDateOperatorValue::NotInNext => (TitleCatalogDateRange::Next(days()?), true),
        TitleCatalogDateOperatorValue::NotInLast => (TitleCatalogDateRange::Last(days()?), true),
        TitleCatalogDateOperatorValue::Before => {
            (TitleCatalogDateRange::Before(parse_day(date)?), false)
        }
        TitleCatalogDateOperatorValue::After => {
            (TitleCatalogDateRange::After(parse_day(date)?), false)
        }
        TitleCatalogDateOperatorValue::Between => {
            let first = parse_day(date)?;
            let last = parse_day(end_date)?;
            if last < first {
                return Err(date_invalid("ends before it starts"));
            }
            (TitleCatalogDateRange::Between(first, last), false)
        }
    })
}

fn date_condition(
    input: TitleCatalogDateConditionInput,
) -> Result<TitleCatalogDateCondition, AppError> {
    let (range, negate) = date_range_from_input(
        input.operator,
        input.days,
        input.date.as_deref(),
        input.end_date.as_deref(),
    )?;
    Ok(TitleCatalogDateCondition {
        kind: match input.kind {
            TitleCatalogDateKindValue::Release => TitleCatalogDateKind::Release,
            TitleCatalogDateKindValue::DigitalRelease => TitleCatalogDateKind::DigitalRelease,
            TitleCatalogDateKindValue::FirstAired => TitleCatalogDateKind::FirstAired,
            TitleCatalogDateKindValue::EpisodeAired => TitleCatalogDateKind::EpisodeAired,
            TitleCatalogDateKindValue::Added => TitleCatalogDateKind::Added,
        },
        range,
        negate,
    })
}

fn text_condition(
    input: TitleCatalogTextConditionInput,
    blank: refusal::InterfaceReason,
) -> Result<TitleCatalogTextCondition, AppError> {
    let value = text_value(&input.value, blank)?;
    let (operator, negate) = text_operator(input.operator);
    Ok(TitleCatalogTextCondition {
        field: match input.field {
            TitleCatalogTextFieldValue::Title => TitleCatalogTextField::Title,
            TitleCatalogTextFieldValue::Path => TitleCatalogTextField::Path,
            TitleCatalogTextFieldValue::ReleaseGroup => TitleCatalogTextField::ReleaseGroup,
            TitleCatalogTextFieldValue::FileName => TitleCatalogTextField::FileName,
        },
        operator,
        value,
        negate,
    })
}

fn number_condition(
    input: TitleCatalogNumberConditionInput,
) -> Result<TitleCatalogNumberCondition, AppError> {
    let (field, ceiling) = match input.field {
        // Petabytes are far past any library; the ceiling only keeps the bind
        // inside the integer range both engines compare with.
        TitleCatalogNumberFieldValue::SizeOnDisk => (TitleCatalogNumberField::SizeOnDisk, 1e18),
        TitleCatalogNumberFieldValue::Runtime => (TitleCatalogNumberField::RuntimeMinutes, 1e6),
        TitleCatalogNumberFieldValue::SeasonCount => (TitleCatalogNumberField::SeasonCount, 1e6),
        TitleCatalogNumberFieldValue::EpisodeProgress => {
            (TitleCatalogNumberField::EpisodeProgress, 100.0)
        }
        TitleCatalogNumberFieldValue::AverageEpisodeSize => {
            (TitleCatalogNumberField::AverageEpisodeSize, 1e18)
        }
        TitleCatalogNumberFieldValue::MinimumAge => (TitleCatalogNumberField::MinimumAge, 1e6),
        TitleCatalogNumberFieldValue::CertificationLevel => {
            (TitleCatalogNumberField::CertificationLevel, 1e6)
        }
    };
    Ok(TitleCatalogNumberCondition {
        field,
        comparison: comparison(
            "number condition",
            input.operator,
            input.value,
            input.maximum,
            ceiling,
        )?,
    })
}

fn monitored_shares(
    values: Option<Vec<TitleCatalogMonitoredShareValue>>,
) -> Vec<TitleCatalogMonitoredShare> {
    let mut shares = Vec::new();
    for value in values.unwrap_or_default() {
        let share = match value {
            TitleCatalogMonitoredShareValue::All => TitleCatalogMonitoredShare::All,
            TitleCatalogMonitoredShareValue::Some => TitleCatalogMonitoredShare::Some,
            TitleCatalogMonitoredShareValue::None => TitleCatalogMonitoredShare::None,
        };
        if !shares.contains(&share) {
            shares.push(share);
        }
    }
    shares
}

/// Value conditions with their lists bounded. A condition with both lists
/// empty keeps every title, so it is dropped.
fn value_conditions(
    inputs: Vec<TitleCatalogValueConditionInput>,
    blank: refusal::InterfaceReason,
) -> Result<Vec<TitleCatalogValueCondition>, AppError> {
    let mut conditions = Vec::with_capacity(inputs.len());
    for input in inputs {
        let include = bounded_values("value include", input.include.unwrap_or_default(), blank)?;
        let exclude = bounded_values("value exclude", input.exclude.unwrap_or_default(), blank)?;
        if include.is_empty() && exclude.is_empty() {
            continue;
        }
        conditions.push(TitleCatalogValueCondition {
            field: value_field(input.field),
            include,
            exclude,
        });
    }
    Ok(conditions)
}

/// The finer conditions of a catalog filter input. Moves the fields it reads
/// out of `filter`. A blank entry is refused with `blank`.
pub fn conditions_from_input(
    filter: &mut TitleCatalogFilterInput,
    exclude_user_tags: Vec<String>,
    blank: refusal::InterfaceReason,
) -> Result<TitleCatalogConditions, AppError> {
    let ratings = filter.ratings.take().unwrap_or_default();
    check_count("ratings", &ratings, MAX_CONDITIONS_PER_KIND)?;
    let values = filter.values.take().unwrap_or_default();
    check_count("values", &values, MAX_CONDITIONS_PER_KIND)?;
    let dates = filter.dates.take().unwrap_or_default();
    check_count("dates", &dates, MAX_CONDITIONS_PER_KIND)?;
    let texts = filter.texts.take().unwrap_or_default();
    check_count("texts", &texts, MAX_CONDITIONS_PER_KIND)?;
    let numbers = filter.numbers.take().unwrap_or_default();
    check_count("numbers", &numbers, MAX_CONDITIONS_PER_KIND)?;

    let mut exclude_content_statuses = Vec::new();
    for status in filter.exclude_content_statuses.take().unwrap_or_default() {
        let status = content_status(status);
        if !exclude_content_statuses.contains(&status) {
            exclude_content_statuses.push(status);
        }
    }

    Ok(TitleCatalogConditions {
        exclude_genre_tag_keys: bounded_values(
            "excludeGenreTagKeys",
            filter.exclude_genre_tag_keys.take().unwrap_or_default(),
            blank,
        )?,
        exclude_theme_tag_keys: bounded_values(
            "excludeThemeTagKeys",
            filter.exclude_theme_tag_keys.take().unwrap_or_default(),
            blank,
        )?,
        exclude_user_tags,
        exclude_content_statuses,
        ratings: ratings
            .into_iter()
            .map(rating_condition)
            .collect::<Result<_, _>>()?,
        ratings_match_any: filter.ratings_match == Some(TitleCatalogMatchValue::Any),
        ratings_keep_unrated: filter.ratings_include_unrated.unwrap_or(false),
        values: value_conditions(values, blank)?,
        dates: dates
            .into_iter()
            .map(date_condition)
            .collect::<Result<_, _>>()?,
        texts: texts
            .into_iter()
            .map(|text| text_condition(text, blank))
            .collect::<Result<_, _>>()?,
        numbers: numbers
            .into_iter()
            .map(number_condition)
            .collect::<Result<_, _>>()?,
        seasons_monitored: monitored_shares(filter.seasons_monitored.take()),
        episodes_monitored: monitored_shares(filter.episodes_monitored.take()),
        has_missing_season: filter.has_missing_season.take(),
        today: None,
        utc_offset_minutes: utc_offset_minutes(filter.utc_offset_minutes.take())?,
        quality_profile_ids: None,
    })
}

pub fn title_catalog_tag_filter_keys(
    field_name: &str,
    keys: Option<Vec<String>>,
    blank: refusal::InterfaceReason,
) -> Result<Vec<String>, AppError> {
    let keys = keys.unwrap_or_default();
    if keys.iter().any(|key| key.trim().is_empty()) {
        return Err(AppError::validation_refused(
            blank,
            format!("filter {field_name} entries must not be blank"),
        ));
    }
    Ok(keys)
}

/// Normalize the requested user-tag labels the way the registry stores them,
/// so a filter typed as `Needs  Review` finds the titles carrying
/// `needs review`. Anything the registry could never hold — a blank label, the
/// reserved namespace, an over-long label — is refused by name rather than
/// silently matching nothing.
pub fn title_catalog_user_tags(tags: Option<Vec<String>>) -> Result<Vec<String>, AppError> {
    let tags = tags.unwrap_or_default();
    if tags.is_empty() {
        return Ok(Vec::new());
    }
    scryer_application::normalize_user_title_tags(&tags).map_err(|error| {
        AppError::validation_refused(
            refusal::InterfaceReason::CatalogTagFilterInvalid,
            format!("title catalog tags entries are invalid: {error}"),
        )
    })
}

/// The catalog filter a client sent, checked and normalized. A blank entry
/// is refused with `blank`, the reason code of the page the filter is on.
pub fn title_catalog_filter_from_input(
    filter: Option<TitleCatalogFilterInput>,
    blank: refusal::InterfaceReason,
) -> Result<TitleCatalogFilter, AppError> {
    let Some(mut filter) = filter else {
        return Ok(TitleCatalogFilter::default());
    };
    if let (Some(minimum_year), Some(maximum_year)) = (filter.minimum_year, filter.maximum_year)
        && minimum_year > maximum_year
    {
        return Err(AppError::validation_refused(
            refusal::InterfaceReason::CatalogYearsInvalid,
            "title catalog minimumYear must not exceed maximumYear".to_owned(),
        ));
    }
    let minimum_rating = filter.minimum_rating;
    if minimum_rating.is_some_and(|rating| !rating.is_finite() || !(0.0..=10.0).contains(&rating)) {
        return Err(AppError::validation_refused(
            refusal::InterfaceReason::CatalogRatingInvalid,
            "title catalog minimumRating must be a finite value between 0 and 10".to_owned(),
        ));
    }
    let exclude_user_tags = title_catalog_user_tags(filter.exclude_tags.take())?;
    let conditions = conditions_from_input(&mut filter, exclude_user_tags, blank)?;

    Ok(TitleCatalogFilter {
        monitored: filter.monitored,
        content_statuses: filter
            .content_statuses
            .unwrap_or_default()
            .into_iter()
            .map(content_status)
            .collect(),
        root_folder_ids: normalize_catalog_filter_values(
            filter
                .root_folder_ids
                .unwrap_or_default()
                .into_iter()
                .map(String::from),
        ),
        genre_tag_keys: title_catalog_tag_filter_keys(
            "genreTagKeys",
            filter.genre_tag_keys,
            blank,
        )?,
        theme_tag_keys: title_catalog_tag_filter_keys(
            "themeTagKeys",
            filter.theme_tag_keys,
            blank,
        )?,
        user_tags: title_catalog_user_tags(filter.tags)?,
        minimum_year: filter.minimum_year,
        maximum_year: filter.maximum_year,
        minimum_rating,
        presences: filter
            .presences
            .unwrap_or_default()
            .into_iter()
            .map(|presence| match presence {
                TitleCatalogPresenceValue::Missing => TitleCatalogPresence::Missing,
                TitleCatalogPresenceValue::Partial => TitleCatalogPresence::Partial,
                TitleCatalogPresenceValue::Complete => TitleCatalogPresence::Complete,
            })
            .collect(),
        needs_attention: filter.needs_attention,
        title_ids: normalize_catalog_filter_values(
            filter
                .title_ids
                .unwrap_or_default()
                .into_iter()
                .map(String::from),
        ),
        // Not offered to clients: only the calendar narrows by release date.
        release_date_window: None,
        conditions,
    })
}

pub fn normalize_catalog_filter_values(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut normalized = Vec::new();
    for value in values {
        let value = value.trim();
        if !value.is_empty() && !normalized.iter().any(|candidate| candidate == value) {
            normalized.push(value.to_string());
        }
    }
    normalized
}

/// The calendar filter a client sent, checked and normalized. Blank entries
/// are refused with [`refusal::InterfaceReason::FilterBlank`].
pub fn calendar_filter_from_input(
    filter: Option<CalendarFilterInput>,
) -> Result<CalendarFilter, AppError> {
    let Some(filter) = filter else {
        return Ok(CalendarFilter::default());
    };
    let blank = refusal::InterfaceReason::FilterBlank;
    let kinds = calendar_entry_kinds(filter.kinds.unwrap_or_default());
    let exclude_kinds = calendar_entry_kinds(filter.exclude_kinds.unwrap_or_default());
    let texts = filter.episode_title.unwrap_or_default();
    check_count("episodeTitle", &texts, MAX_CONDITIONS_PER_KIND)?;
    let episode_title = texts
        .into_iter()
        .map(|input| {
            let (operator, negate) = text_operator(input.operator);
            Ok(CalendarTextCondition {
                operator,
                value: text_value(&input.value, blank)?,
                negate,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    Ok(CalendarFilter {
        title: title_catalog_filter_from_input(filter.title_filter, blank)?,
        kinds,
        exclude_kinds,
        episode_title,
    })
}

fn calendar_entry_kinds(values: Vec<CalendarEntryKindValue>) -> Vec<CalendarEntryKind> {
    let mut kinds = Vec::new();
    for value in values {
        let kind = match value {
            CalendarEntryKindValue::SeriesPremiere => CalendarEntryKind::SeriesPremiere,
            CalendarEntryKindValue::SeasonPremiere => CalendarEntryKind::SeasonPremiere,
            CalendarEntryKindValue::SeasonFinale => CalendarEntryKind::SeasonFinale,
            CalendarEntryKindValue::Special => CalendarEntryKind::Special,
        };
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds
}

fn actor_kind(value: ActorKindValue) -> DomainEventActorKind {
    match value {
        ActorKindValue::User => DomainEventActorKind::User,
        ActorKindValue::Anonymous => DomainEventActorKind::Anonymous,
        ActorKindValue::System => DomainEventActorKind::System,
    }
}

fn actor_kinds(values: Option<Vec<ActorKindValue>>) -> Vec<DomainEventActorKind> {
    let mut kinds = Vec::new();
    for value in values.unwrap_or_default() {
        let kind = actor_kind(value);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds
}

/// The history page's own conditions: when the event happened and who
/// started it. The rest of the history filter maps where it always has.
pub struct TitleHistoryConditionInputs {
    pub occurred: Option<TitleHistoryOccurred>,
    pub actor_kinds: Vec<DomainEventActorKind>,
    pub exclude_actor_kinds: Vec<DomainEventActorKind>,
}

pub fn title_history_conditions_from_input(
    event_time: Option<TitleHistoryEventTimeInput>,
    include_actor_kinds: Option<Vec<ActorKindValue>>,
    exclude_actor_kinds: Option<Vec<ActorKindValue>>,
) -> Result<TitleHistoryConditionInputs, AppError> {
    let occurred = match event_time {
        Some(input) => {
            let (range, negate) = date_range_from_input(
                input.operator,
                input.days,
                input.date.as_deref(),
                input.end_date.as_deref(),
            )?;
            Some(TitleHistoryOccurred {
                range,
                negate,
                utc_offset_minutes: utc_offset_minutes(input.utc_offset_minutes)?,
            })
        }
        None => None,
    };
    Ok(TitleHistoryConditionInputs {
        occurred,
        actor_kinds: actor_kinds(include_actor_kinds),
        exclude_actor_kinds: actor_kinds(exclude_actor_kinds),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_application::{TitleCatalogNumberComparison, TitleCatalogTextOperator};

    fn calendar_text(
        operator: TitleCatalogTextOperatorValue,
        value: &str,
    ) -> CalendarTextConditionInput {
        CalendarTextConditionInput {
            operator,
            value: value.to_string(),
        }
    }

    #[test]
    fn calendar_filter_maps_kinds_once_and_texts_with_negation() {
        assert_eq!(
            calendar_filter_from_input(None).unwrap(),
            CalendarFilter::default()
        );
        let filter = calendar_filter_from_input(Some(CalendarFilterInput {
            title_filter: None,
            kinds: Some(vec![
                CalendarEntryKindValue::SeasonFinale,
                CalendarEntryKindValue::SeasonFinale,
                CalendarEntryKindValue::Special,
            ]),
            exclude_kinds: Some(vec![CalendarEntryKindValue::SeriesPremiere]),
            episode_title: Some(vec![calendar_text(
                TitleCatalogTextOperatorValue::DoesNotContain,
                "  pilot  ",
            )]),
        }))
        .unwrap();
        assert_eq!(
            filter.kinds,
            vec![CalendarEntryKind::SeasonFinale, CalendarEntryKind::Special]
        );
        assert_eq!(
            filter.exclude_kinds,
            vec![CalendarEntryKind::SeriesPremiere]
        );
        assert_eq!(filter.episode_title.len(), 1);
        assert_eq!(
            filter.episode_title[0].operator,
            TitleCatalogTextOperator::Contains
        );
        assert!(filter.episode_title[0].negate);
        assert!(!filter.keeps_movie_entries());
    }

    #[test]
    fn calendar_filter_refuses_a_blank_text_with_the_neutral_code() {
        let error = calendar_filter_from_input(Some(CalendarFilterInput {
            title_filter: None,
            kinds: None,
            exclude_kinds: None,
            episode_title: Some(vec![calendar_text(
                TitleCatalogTextOperatorValue::Contains,
                "   ",
            )]),
        }))
        .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(refusal::InterfaceReason::FilterBlank.code())
        );
    }

    #[test]
    fn history_conditions_map_event_time_and_actor_kinds() {
        let none = title_history_conditions_from_input(None, None, None).unwrap();
        assert!(none.occurred.is_none());
        assert!(none.actor_kinds.is_empty() && none.exclude_actor_kinds.is_empty());

        let mapped = title_history_conditions_from_input(
            Some(TitleHistoryEventTimeInput {
                operator: TitleCatalogDateOperatorValue::NotInLast,
                days: Some(7),
                date: None,
                end_date: None,
                utc_offset_minutes: Some(-420),
            }),
            Some(vec![ActorKindValue::User, ActorKindValue::User]),
            Some(vec![ActorKindValue::System]),
        )
        .unwrap();
        assert_eq!(
            mapped.occurred,
            Some(TitleHistoryOccurred {
                range: TitleCatalogDateRange::Last(7),
                negate: true,
                utc_offset_minutes: -420,
            })
        );
        assert_eq!(mapped.actor_kinds, vec![DomainEventActorKind::User]);
        assert_eq!(
            mapped.exclude_actor_kinds,
            vec![DomainEventActorKind::System]
        );

        for (operator, days, date, end_date, offset) in [
            (
                TitleCatalogDateOperatorValue::InLast,
                None,
                None,
                None,
                None,
            ),
            (
                TitleCatalogDateOperatorValue::InLast,
                Some(-1),
                None,
                None,
                None,
            ),
            (
                TitleCatalogDateOperatorValue::Before,
                None,
                Some("2031-13-01"),
                None,
                None,
            ),
            (
                TitleCatalogDateOperatorValue::Between,
                None,
                Some("2031-04-02"),
                Some("2031-04-01"),
                None,
            ),
            // A clock a whole day or more from UTC is not a clock.
            (
                TitleCatalogDateOperatorValue::InLast,
                Some(1),
                None,
                None,
                Some(1440),
            ),
            (
                TitleCatalogDateOperatorValue::InLast,
                Some(1),
                None,
                None,
                Some(-1440),
            ),
        ] {
            let error = title_history_conditions_from_input(
                Some(TitleHistoryEventTimeInput {
                    operator,
                    days,
                    date: date.map(str::to_string),
                    end_date: end_date.map(str::to_string),
                    utc_offset_minutes: offset,
                }),
                None,
                None,
            )
            .err()
            .expect("an unreadable event time is refused");
            assert_eq!(
                error.validation_reason(),
                Some(refusal::InterfaceReason::FilterDateInvalid.code())
            );
        }
    }

    fn rating(
        source: &str,
        operator: TitleCatalogNumberOperatorValue,
        value: f64,
    ) -> TitleCatalogRatingConditionInput {
        TitleCatalogRatingConditionInput {
            source: source.to_string(),
            operator,
            value,
            maximum: None,
            minimum_votes: None,
        }
    }

    fn reason(error: AppError) -> Option<&'static str> {
        error.validation_reason()
    }

    #[test]
    fn rating_sources_accept_client_spellings_and_keep_their_scale() {
        let condition = rating_condition(rating(
            "Metacritic_User",
            TitleCatalogNumberOperatorValue::AtLeast,
            7.0,
        ))
        .expect("a known source should map");
        assert_eq!(condition.source, "mcuser");
        assert_eq!(condition.scale, 10.0);
        assert_eq!(condition.source_aliases, vec!["metacriticuser", "mcuser"]);

        let tomatoes = rating_condition(rating(
            "tomatoes",
            TitleCatalogNumberOperatorValue::AtLeast,
            90.0,
        ))
        .expect("a value on the source's own scale should map");
        assert_eq!(
            tomatoes.comparison,
            TitleCatalogNumberComparison::AtLeast(90.0)
        );
    }

    #[test]
    fn rating_refusals_carry_reasons() {
        let unknown = rating_condition(rating(
            "example-source",
            TitleCatalogNumberOperatorValue::AtLeast,
            1.0,
        ))
        .expect_err("an unknown source is refused");
        assert_eq!(
            reason(unknown),
            Some(refusal::InterfaceReason::FilterRatingSourceUnknown.code())
        );
        let over_scale = rating_condition(rating(
            "imdb",
            TitleCatalogNumberOperatorValue::AtLeast,
            11.0,
        ))
        .expect_err("a value past the scale is refused");
        assert_eq!(
            reason(over_scale),
            Some(refusal::InterfaceReason::FilterConditionRangeInvalid.code())
        );
        let mut inverted = rating("imdb", TitleCatalogNumberOperatorValue::Between, 8.0);
        inverted.maximum = Some(6.0);
        assert_eq!(
            reason(rating_condition(inverted).expect_err("an inverted range is refused")),
            Some(refusal::InterfaceReason::FilterConditionRangeInvalid.code())
        );
    }

    #[test]
    fn list_and_text_bounds_are_refused_by_name() {
        let many = (0..=MAX_VALUES_PER_LIST)
            .map(|index| format!("v{index}"))
            .collect();
        assert_eq!(
            reason(
                bounded_values("values", many, refusal::InterfaceReason::CatalogFilterBlank)
                    .expect_err("too many values")
            ),
            Some(refusal::InterfaceReason::FilterConditionsTooMany.code())
        );
        let long = vec!["x".repeat(MAX_VALUE_CHARS + 1)];
        assert_eq!(
            reason(
                bounded_values("values", long, refusal::InterfaceReason::CatalogFilterBlank)
                    .expect_err("too long")
            ),
            Some(refusal::InterfaceReason::FilterConditionValueTooLong.code())
        );
        assert_eq!(
            bounded_values(
                "values",
                vec![" eng ".into(), "eng".into()],
                refusal::InterfaceReason::CatalogFilterBlank
            )
            .expect("dedupes"),
            vec!["eng".to_string()]
        );
    }

    #[test]
    fn date_operators_map_to_ranges_and_refuse_bad_input() {
        let input = |operator, days, date: Option<&str>, end_date: Option<&str>| {
            TitleCatalogDateConditionInput {
                kind: TitleCatalogDateKindValue::Release,
                operator,
                days,
                date: date.map(str::to_string),
                end_date: end_date.map(str::to_string),
            }
        };
        let next = date_condition(input(
            TitleCatalogDateOperatorValue::NotInNext,
            Some(30),
            None,
            None,
        ))
        .expect("relative days map");
        assert_eq!(next.range, TitleCatalogDateRange::Next(30));
        assert!(next.negate);
        let between = date_condition(input(
            TitleCatalogDateOperatorValue::Between,
            None,
            Some("2026-01-01"),
            Some("2026-02-01"),
        ))
        .expect("a range in order maps");
        assert!(!between.negate);
        for bad in [
            input(TitleCatalogDateOperatorValue::InLast, None, None, None),
            input(TitleCatalogDateOperatorValue::InLast, Some(-1), None, None),
            input(
                TitleCatalogDateOperatorValue::Before,
                None,
                Some("01/02/2026"),
                None,
            ),
            input(
                TitleCatalogDateOperatorValue::Between,
                None,
                Some("2026-02-01"),
                Some("2026-01-01"),
            ),
        ] {
            assert_eq!(
                reason(date_condition(bad).expect_err("bad date input is refused")),
                Some(refusal::InterfaceReason::FilterDateInvalid.code())
            );
        }
    }

    #[test]
    fn catalog_filter_carries_the_viewers_utc_offset() {
        let offset = |utc_offset_minutes| {
            title_catalog_filter_from_input(
                Some(TitleCatalogFilterInput {
                    utc_offset_minutes,
                    ..Default::default()
                }),
                refusal::InterfaceReason::FilterBlank,
            )
        };
        for (sent, kept) in [(None, 0), (Some(-420), -420), (Some(1439), 1439)] {
            assert_eq!(
                offset(sent).unwrap().conditions.utc_offset_minutes,
                kept,
                "{sent:?}"
            );
        }
        // A clock a whole day or more from UTC is not a clock.
        for sent in [1440, -1440] {
            assert_eq!(
                reason(offset(Some(sent)).expect_err("refused")),
                Some(refusal::InterfaceReason::FilterDateInvalid.code()),
                "{sent}"
            );
        }
    }

    #[test]
    fn negated_text_operators_keep_the_positive_operator() {
        let condition = text_condition(
            TitleCatalogTextConditionInput {
                field: TitleCatalogTextFieldValue::ReleaseGroup,
                operator: TitleCatalogTextOperatorValue::DoesNotEndWith,
                value: " GRP ".to_string(),
            },
            refusal::InterfaceReason::CatalogFilterBlank,
        )
        .expect("a text condition maps");
        assert_eq!(condition.operator, TitleCatalogTextOperator::EndsWith);
        assert!(condition.negate);
        assert_eq!(condition.value, "GRP");
    }
}
