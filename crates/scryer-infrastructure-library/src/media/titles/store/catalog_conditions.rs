//! SQL for the catalog filter's finer conditions.
//!
//! Every predicate is correlated on `titles.id` or reads an indexed range, so
//! the page, its total and its counts keep one WHERE clause. Title columns
//! (language, country, studio, network, availability, runtime, name, folder
//! path, the release date columns) are residual tests on the rows the library
//! and facet scope already reads. Rating, tag, content rating, collection,
//! episode and file predicates are `EXISTS` or aggregates keyed on the title
//! id, each served by an index that starts with `title_id`. The two date kinds
//! read through an index range instead: release days through
//! `(release_day, title_id)` and episode air dates through `episodes.air_date`.
//!
//! Text matching is `LIKE` with the value escaped. SQLite's `LIKE` ignores
//! case for ASCII letters only; Postgres uses `ILIKE`, which ignores case for
//! every letter. Contains and ends-with patterns start with a wildcard, so no
//! index can serve them: they are residual tests too.

use chrono::{Days, NaiveDate};
use scryer_application::{
    CERTIFICATION_LADDER, TitleCatalogConditions, TitleCatalogDateCondition, TitleCatalogDateKind,
    TitleCatalogMonitoredShare, TitleCatalogNumberComparison, TitleCatalogNumberCondition,
    TitleCatalogNumberField, TitleCatalogRatingCondition, TitleCatalogTextCondition,
    TitleCatalogTextField, TitleCatalogTextOperator, TitleCatalogValueCondition,
    TitleCatalogValueField,
};

use super::{
    TitleCatalogSqlDialect, sql_string_literal, title_catalog_bool_column_is_true,
    title_catalog_content_status_values, title_catalog_live_media_file_predicate,
    title_catalog_movie_media_resolution_expression,
    title_catalog_normalized_rating_source_expression, title_catalog_profile_name_expression,
    title_catalog_quality_facts, title_catalog_quality_profile_expression,
    title_catalog_tag_filter_clause, title_catalog_user_tag_filter_clause,
};
use crate::media::episode_air::episode_aired_by_sql;
use crate::queries::sql_runtime::SqlArg;

/// Absorbs float noise when a native-scale bound is moved to the 0-10 scale.
const RATING_EPSILON: f64 = 1e-9;

/// The country spellings a US content rating row may carry. Mirrors the
/// request rules' choice of the certification a title shows.
const US_COUNTRY_CODES: [&str; 4] = ["us", "usa", "united states", "united states of america"];

/// What the HDR condition calls a file without an HDR format.
pub(super) const SDR_VALUE: &str = "SDR";

fn placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Appends one clause per active condition to `clauses`, binding in the order
/// the placeholders appear.
pub(super) fn push_condition_clauses(
    conditions: &TitleCatalogConditions,
    dialect: TitleCatalogSqlDialect,
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
) {
    if let Some(clause) =
        title_catalog_tag_filter_clause("genre", &conditions.exclude_genre_tag_keys, args)
    {
        clauses.push(format!("NOT {clause}"));
    }
    if let Some(clause) =
        title_catalog_tag_filter_clause("theme", &conditions.exclude_theme_tag_keys, args)
    {
        clauses.push(format!("NOT {clause}"));
    }
    if let Some(clause) =
        title_catalog_user_tag_filter_clause(dialect, &conditions.exclude_user_tags, args)
    {
        clauses.push(format!("NOT {clause}"));
    }
    let excluded_statuses =
        title_catalog_content_status_values(&conditions.exclude_content_statuses);
    if !excluded_statuses.is_empty() {
        clauses.push(format!(
            "LOWER(TRIM(COALESCE(titles.content_status, ''))) NOT IN ({})",
            placeholders(excluded_statuses.len())
        ));
        args.extend(excluded_statuses.into_iter().map(SqlArg::Text));
    }

    if !conditions.ratings.is_empty() {
        clauses.push(ratings_clause(
            &conditions.ratings,
            conditions.ratings_match_any,
            conditions.ratings_keep_unrated,
            TITLE_RATINGS,
            args,
        ));
    }

    for condition in &conditions.values {
        push_value_condition(condition, conditions, dialect, clauses, args);
    }

    let today = conditions.today.unwrap_or_else(|| {
        chrono::Utc::now()
            .with_timezone(&conditions.viewer_offset())
            .date_naive()
    });
    for condition in &conditions.dates {
        if let Some(clause) = date_clause(condition, conditions, today, dialect, args) {
            clauses.push(clause);
        }
    }

    for condition in &conditions.texts {
        clauses.push(text_clause(condition, dialect, args));
    }

    for condition in &conditions.numbers {
        clauses.push(number_clause(condition, today, dialect, args));
    }

    if !conditions.seasons_monitored.is_empty() {
        clauses.push(monitored_share_clause(
            &conditions.seasons_monitored,
            &season_exists(dialect, Some(true)),
            &season_exists(dialect, Some(false)),
        ));
    }
    if !conditions.episodes_monitored.is_empty() {
        clauses.push(monitored_share_clause(
            &conditions.episodes_monitored,
            &numbered_episode_exists(dialect, Some(true)),
            &numbered_episode_exists(dialect, Some(false)),
        ));
    }
    if let Some(has_missing_season) = conditions.has_missing_season {
        let missing = missing_season_exists(dialect, today, args);
        clauses.push(if has_missing_season {
            missing
        } else {
            format!("NOT {missing}")
        });
    }
}

/// Where a row's external ratings are stored: the table, the column naming
/// the rated row, and the rated row's id in the outer query. The table has the
/// `source`, `value`, `score`, `normalized` and `votes` columns of
/// `title_metadata_external_ratings`, and an index that starts with the owner
/// column.
#[derive(Clone, Copy, Debug)]
pub struct RatingTable {
    pub table: &'static str,
    pub owner_column: &'static str,
    pub owner_id: &'static str,
}

/// A library title's ratings.
const TITLE_RATINGS: RatingTable = RatingTable {
    table: "title_metadata_external_ratings",
    owner_column: "title_id",
    owner_id: "titles.id",
};

/// A rating on the catalog's 0-10 scale, in the form the rating sorts read.
fn scaled_rating(alias: &str) -> String {
    format!(
        "(CASE WHEN {alias}.normalized <= 1.0 THEN {alias}.normalized * 10.0 \
              ELSE {alias}.normalized END)"
    )
}

/// A stored rating that says something: on the scale, and not a default zero
/// standing in for a missing score.
fn usable_rating(alias: &str) -> String {
    format!(
        "({alias}.normalized >= 0 AND {alias}.normalized <= 10 \
          AND ({alias}.normalized > 0 OR {alias}.value IS NOT NULL OR {alias}.score IS NOT NULL))"
    )
}

fn rating_source_test(alias: &str, condition: &TitleCatalogRatingCondition) -> String {
    let sources = condition
        .source_aliases
        .iter()
        .map(|source| sql_string_literal(source))
        .collect::<Vec<_>>()
        .join(", ");
    if sources.is_empty() {
        return "1 = 0".to_string();
    }
    format!(
        "{} IN ({sources})",
        title_catalog_normalized_rating_source_expression(alias)
    )
}

/// The rating conditions together, for the rows `target` rates. Under all-of,
/// "keep unrated" keeps a row on each condition whose source it has no usable
/// rating from. Under any-of, it keeps a row only when none of the listed
/// sources rates it: a row rated by one source and failing that bound is not
/// kept because another source is silent. `ratings` must not be empty.
pub fn ratings_clause(
    ratings: &[TitleCatalogRatingCondition],
    match_any: bool,
    keep_unrated: bool,
    target: RatingTable,
    args: &mut Vec<SqlArg>,
) -> String {
    if !match_any {
        let joined = ratings
            .iter()
            .enumerate()
            .map(|(index, condition)| {
                let passes = rating_passes(condition, index, target, args);
                if keep_unrated {
                    format!(
                        "({passes} OR NOT {})",
                        rated_exists(condition, index, target)
                    )
                } else {
                    passes
                }
            })
            .collect::<Vec<_>>()
            .join(" AND ");
        return format!("({joined})");
    }
    let mut any_of = ratings
        .iter()
        .enumerate()
        .map(|(index, condition)| rating_passes(condition, index, target, args))
        .collect::<Vec<_>>();
    if keep_unrated {
        let unrated = ratings
            .iter()
            .enumerate()
            .map(|(index, condition)| format!("NOT {}", rated_exists(condition, index, target)))
            .collect::<Vec<_>>()
            .join(" AND ");
        any_of.push(format!("({unrated})"));
    }
    format!("({})", any_of.join(" OR "))
}

/// Whether the row has a usable rating from the condition's source.
fn rated_exists(
    condition: &TitleCatalogRatingCondition,
    index: usize,
    target: RatingTable,
) -> String {
    let RatingTable {
        table,
        owner_column,
        owner_id,
    } = target;
    let rated_alias = format!("catalog_rated_{index}");
    let rated_source = rating_source_test(&rated_alias, condition);
    let rated_usable = usable_rating(&rated_alias);
    format!(
        "EXISTS (SELECT 1 FROM {table} {rated_alias} \
          WHERE {rated_alias}.{owner_column} = {owner_id} AND {rated_source} AND {rated_usable})"
    )
}

fn rating_passes(
    condition: &TitleCatalogRatingCondition,
    index: usize,
    target: RatingTable,
    args: &mut Vec<SqlArg>,
) -> String {
    let alias = format!("catalog_rating_{index}");
    let to_catalog_scale = |native: f64| native * 10.0 / condition.scale;
    let scaled = scaled_rating(&alias);
    let comparison = match condition.comparison {
        TitleCatalogNumberComparison::AtLeast(value) => {
            args.push(SqlArg::F64(to_catalog_scale(value) - RATING_EPSILON));
            format!("{scaled} >= {{}}")
        }
        TitleCatalogNumberComparison::AtMost(value) => {
            args.push(SqlArg::F64(to_catalog_scale(value) + RATING_EPSILON));
            format!("{scaled} <= {{}}")
        }
        TitleCatalogNumberComparison::Exactly(value) => {
            args.push(SqlArg::F64(to_catalog_scale(value) - RATING_EPSILON));
            args.push(SqlArg::F64(to_catalog_scale(value) + RATING_EPSILON));
            format!("{scaled} >= {{}} AND {scaled} <= {{}}")
        }
        TitleCatalogNumberComparison::Between(low, high) => {
            args.push(SqlArg::F64(to_catalog_scale(low) - RATING_EPSILON));
            args.push(SqlArg::F64(to_catalog_scale(high) + RATING_EPSILON));
            format!("{scaled} >= {{}} AND {scaled} <= {{}}")
        }
    };
    let votes = match condition.minimum_votes {
        Some(votes) => {
            args.push(SqlArg::I64(votes));
            format!(" AND COALESCE({alias}.votes, 0) >= {{}}")
        }
        None => String::new(),
    };
    let source = rating_source_test(&alias, condition);
    let usable = usable_rating(&alias);
    let RatingTable {
        table,
        owner_column,
        owner_id,
    } = target;
    format!(
        "EXISTS (SELECT 1 FROM {table} {alias} \
          WHERE {alias}.{owner_column} = {owner_id} AND {source} AND {usable} \
            AND {comparison}{votes})"
    )
}

/// `EXISTS` over the title's live primary files, testing `test` on alias `mf`
/// of `catalog_file`.
fn live_primary_file_exists(dialect: TitleCatalogSqlDialect, test: &str) -> String {
    live_primary_file_exists_joined(dialect, "", test)
}

/// [`live_primary_file_exists`] with `join` added after the file, for a test
/// that reads a joined table.
fn live_primary_file_exists_joined(
    dialect: TitleCatalogSqlDialect,
    join: &str,
    test: &str,
) -> String {
    format!(
        "EXISTS (SELECT 1 FROM media_files catalog_file{join} \
          WHERE catalog_file.title_id = titles.id \
            AND catalog_file.role = 'primary' \
            AND {} \
            AND {test})",
        title_catalog_live_media_file_predicate(dialect, "catalog_file")
    )
}

/// The audio codec a file shows: the parsed name when there is one.
pub(super) fn audio_codec_expression(alias: &str) -> String {
    format!(
        "UPPER(TRIM(COALESCE(NULLIF(TRIM({alias}.audio_codec_parsed), ''), {alias}.audio_codec, '')))"
    )
}

pub(super) fn hdr_format_expression(alias: &str) -> String {
    format!("UPPER(TRIM(COALESCE({alias}.video_hdr_format, '')))")
}

pub(super) fn release_group_expression(alias: &str) -> String {
    format!("TRIM(COALESCE({alias}.release_group, ''))")
}

/// The title column a plain value field compares, or `None` for a field
/// another predicate answers.
pub(super) fn value_field_title_column(field: TitleCatalogValueField) -> Option<&'static str> {
    match field {
        TitleCatalogValueField::OriginalLanguage => Some("titles.language"),
        TitleCatalogValueField::Country => Some("titles.country"),
        TitleCatalogValueField::Studio => Some("titles.studio"),
        TitleCatalogValueField::Network => Some("titles.network"),
        TitleCatalogValueField::MinimumAvailability => Some("titles.min_availability"),
        _ => None,
    }
}

/// The certification values of a title's US content rating rows, as rows
/// named `catalog_certification` with a `value` column, joined to alias
/// `catalog_content_rating`.
/// The US country spellings as a SQL list of literals, for `IN (...)`.
pub fn us_country_literals() -> String {
    US_COUNTRY_CODES
        .iter()
        .map(|country| sql_string_literal(country))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn us_certifications_from(dialect: TitleCatalogSqlDialect) -> String {
    let countries = us_country_literals();
    match dialect {
        TitleCatalogSqlDialect::Sqlite => format!(
            "title_content_ratings catalog_content_rating, \
             json_each(CASE WHEN json_valid(catalog_content_rating.certifications_json) \
                            THEN CASE WHEN json_type(catalog_content_rating.certifications_json) = 'array' \
                                      THEN catalog_content_rating.certifications_json ELSE '[]' END \
                            ELSE '[]' END) \
               AS catalog_certification_row \
             WHERE LOWER(TRIM(catalog_content_rating.country)) IN ({countries})"
        ),
        TitleCatalogSqlDialect::Postgres => format!(
            "title_content_ratings catalog_content_rating \
             CROSS JOIN LATERAL (SELECT CAST(catalog_content_rating.certifications_json AS jsonb) AS doc) \
               AS catalog_certifications \
             CROSS JOIN LATERAL jsonb_array_elements( \
                 CASE WHEN jsonb_typeof(catalog_certifications.doc) = 'array' \
                      THEN catalog_certifications.doc \
                      ELSE CAST('[]' AS jsonb) END) \
               AS catalog_certification_row(value) \
             WHERE LOWER(TRIM(catalog_content_rating.country)) IN ({countries})"
        ),
    }
}

pub(super) fn certification_value_expression(dialect: TitleCatalogSqlDialect) -> &'static str {
    match dialect {
        TitleCatalogSqlDialect::Sqlite => {
            "UPPER(TRIM(COALESCE(json_extract(catalog_certification_row.value, '$.value'), '')))"
        }
        TitleCatalogSqlDialect::Postgres => {
            "UPPER(TRIM(COALESCE(catalog_certification_row.value ->> 'value', '')))"
        }
    }
}

/// Folds `value` the way the dialect's `LOWER` or `UPPER` folds a column:
/// SQLite changes ASCII letters only, Postgres every letter.
pub fn fold_case(value: &str, dialect: TitleCatalogSqlDialect, upper: bool) -> String {
    match (dialect, upper) {
        (TitleCatalogSqlDialect::Sqlite, false) => value.to_ascii_lowercase(),
        (TitleCatalogSqlDialect::Sqlite, true) => value.to_ascii_uppercase(),
        (TitleCatalogSqlDialect::Postgres, false) => value.to_lowercase(),
        (TitleCatalogSqlDialect::Postgres, true) => value.to_uppercase(),
    }
}

/// The SQL test that a title holds any of `values` in `field`. Values arrive
/// trimmed; case is folded here, as the column is.
fn value_any_of(
    field: TitleCatalogValueField,
    values: &[String],
    conditions: &TitleCatalogConditions,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    let lower = || values.iter().map(|value| fold_case(value, dialect, false));
    let upper = || values.iter().map(|value| fold_case(value, dialect, true));
    if let Some(column) = value_field_title_column(field) {
        args.extend(lower().map(SqlArg::Text));
        return format!(
            "LOWER(TRIM(COALESCE({column}, ''))) IN ({})",
            placeholders(values.len())
        );
    }
    match field {
        TitleCatalogValueField::AgeRating => {
            args.extend(upper().map(SqlArg::Text));
            format!(
                "EXISTS (SELECT 1 FROM {} \
                   AND catalog_content_rating.title_id = titles.id \
                   AND {} IN ({}))",
                us_certifications_from(dialect),
                certification_value_expression(dialect),
                placeholders(values.len())
            )
        }
        TitleCatalogValueField::QualityProfile => {
            let Some(scopes) = conditions.quality_profile_ids.as_ref() else {
                return "1 = 0".to_string();
            };
            let expression = title_catalog_profile_name_expression(Some(scopes), dialect, args);
            // Profile ids are folded ASCII-only where the scopes are built.
            args.extend(
                values
                    .iter()
                    .map(|value| SqlArg::Text(value.to_ascii_lowercase())),
            );
            format!(
                "COALESCE({expression}, '') IN ({})",
                placeholders(values.len())
            )
        }
        TitleCatalogValueField::ReleaseGroup => {
            args.extend(lower().map(SqlArg::Text));
            live_primary_file_exists(
                dialect,
                &format!(
                    "LOWER({}) IN ({})",
                    release_group_expression("catalog_file"),
                    placeholders(values.len())
                ),
            )
        }
        TitleCatalogValueField::Resolution => {
            args.extend(upper().map(SqlArg::Text));
            let facts = title_catalog_quality_facts("catalog_file");
            live_primary_file_exists_joined(
                dialect,
                &facts.source_join("catalog_file"),
                &format!(
                    "({}) IN ({})",
                    title_catalog_movie_media_resolution_expression(facts),
                    placeholders(values.len())
                ),
            )
        }
        TitleCatalogValueField::HdrFormat => {
            let wants_sdr = values
                .iter()
                .any(|value| value.eq_ignore_ascii_case(SDR_VALUE));
            let formats = upper()
                .filter(|value| value != SDR_VALUE)
                .collect::<Vec<_>>();
            let hdr = hdr_format_expression("catalog_file");
            let mut tests = Vec::new();
            if !formats.is_empty() {
                tests.push(format!("{hdr} IN ({})", placeholders(formats.len())));
                args.extend(formats.into_iter().map(SqlArg::Text));
            }
            if wants_sdr {
                tests.push(format!("{hdr} = ''"));
            }
            live_primary_file_exists(dialect, &format!("({})", tests.join(" OR ")))
        }
        TitleCatalogValueField::AudioCodec => {
            args.extend(upper().map(SqlArg::Text));
            live_primary_file_exists(
                dialect,
                &format!(
                    "{} IN ({})",
                    audio_codec_expression("catalog_file"),
                    placeholders(values.len())
                ),
            )
        }
        TitleCatalogValueField::OriginalLanguage
        | TitleCatalogValueField::Country
        | TitleCatalogValueField::Studio
        | TitleCatalogValueField::Network
        | TitleCatalogValueField::MinimumAvailability => unreachable!("title columns return above"),
    }
}

fn push_value_condition(
    condition: &TitleCatalogValueCondition,
    conditions: &TitleCatalogConditions,
    dialect: TitleCatalogSqlDialect,
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
) {
    if !condition.include.is_empty() {
        clauses.push(value_any_of(
            condition.field,
            &condition.include,
            conditions,
            dialect,
            args,
        ));
    }
    if !condition.exclude.is_empty() {
        let any_of = value_any_of(
            condition.field,
            &condition.exclude,
            conditions,
            dialect,
            args,
        );
        clauses.push(format!("NOT ({any_of})"));
    }
}

fn day_text(day: NaiveDate) -> String {
    day.format("%Y-%m-%d").to_string()
}

fn next_day_text(day: NaiveDate) -> Option<String> {
    day.checked_add_days(Days::new(1)).map(day_text)
}

/// A test that the text date column holds a full day inside the bounds.
/// `NULL` and partial dates fail it rather than reading as unknown, so its
/// negation keeps them.
fn text_day_in_range(
    column: &str,
    first: Option<NaiveDate>,
    last: Option<NaiveDate>,
    args: &mut Vec<SqlArg>,
) -> String {
    let mut tests = vec![
        format!("{column} IS NOT NULL"),
        format!("LENGTH(TRIM({column})) >= 10"),
    ];
    if let Some(first) = first {
        tests.push(format!("{column} >= {{}}"));
        args.push(SqlArg::Text(day_text(first)));
    }
    if let Some(after_last) = last.and_then(next_day_text) {
        tests.push(format!("{column} < {{}}"));
        args.push(SqlArg::Text(after_last));
    }
    format!("({})", tests.join(" AND "))
}

/// The bind for the instant the viewer's `day` starts at, compared with a
/// stored creation instant. SQLite stores RFC 3339 text in UTC, so the bind
/// is UTC text: just the day at UTC midnight, the same text the filter bound
/// before offsets, and the day and time otherwise. Either is a prefix of
/// every stored form of that instant, `Z` or `+00:00`, with or without
/// fractions, so text order is time order. Postgres compares instants.
fn day_start_arg(
    conditions: &TitleCatalogConditions,
    day: NaiveDate,
    dialect: TitleCatalogSqlDialect,
) -> SqlArg {
    let start = conditions.viewer_day_start(day);
    match dialect {
        TitleCatalogSqlDialect::Sqlite if start.time() == chrono::NaiveTime::MIN => {
            SqlArg::Text(day_text(start.date_naive()))
        }
        TitleCatalogSqlDialect::Sqlite => {
            SqlArg::Text(start.format("%Y-%m-%dT%H:%M:%S").to_string())
        }
        TitleCatalogSqlDialect::Postgres => SqlArg::Timestamp(start),
    }
}

fn date_clause(
    condition: &TitleCatalogDateCondition,
    conditions: &TitleCatalogConditions,
    today: NaiveDate,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> Option<String> {
    let (first, last) = condition.range.bounds(today);
    if let (Some(first), Some(last)) = (first, last)
        && last < first
    {
        // An empty range matches nothing; its negation keeps everything.
        return Some(if condition.negate { "1 = 1" } else { "1 = 0" }.to_string());
    }
    let positive = match condition.kind {
        TitleCatalogDateKind::Release => {
            // `release_day = ''` marks a value the store cannot read; it is
            // never inside a range.
            let mut bounds = vec!["release_day <> ''".to_string()];
            if let Some(first) = first {
                bounds.push("release_day >= {}".to_string());
                args.push(SqlArg::Text(day_text(first)));
            }
            if let Some(last) = last {
                bounds.push("release_day <= {}".to_string());
                args.push(SqlArg::Text(day_text(last)));
            }
            format!(
                "titles.id IN (SELECT title_id FROM title_release_days WHERE {})",
                bounds.join(" AND ")
            )
        }
        TitleCatalogDateKind::DigitalRelease => {
            text_day_in_range("titles.digital_release_date", first, last, args)
        }
        TitleCatalogDateKind::FirstAired => {
            text_day_in_range("titles.first_aired", first, last, args)
        }
        TitleCatalogDateKind::EpisodeAired => {
            let range = text_day_in_range("catalog_air.air_date", first, last, args);
            format!(
                "titles.id IN (SELECT catalog_air.title_id FROM episodes catalog_air WHERE {range})"
            )
        }
        TitleCatalogDateKind::Added => {
            // A stored instant: the viewer's days start at their own instants.
            // The column is compared bare so its index serves the range.
            let mut tests = Vec::new();
            if let Some(first) = first {
                tests.push("titles.created_at >= {}".to_string());
                args.push(day_start_arg(conditions, first, dialect));
            }
            if let Some(after_last) = last.and_then(|last| last.checked_add_days(Days::new(1))) {
                tests.push("titles.created_at < {}".to_string());
                args.push(day_start_arg(conditions, after_last, dialect));
            }
            if tests.is_empty() {
                "1 = 1".to_string()
            } else {
                format!("({})", tests.join(" AND "))
            }
        }
    };
    Some(if condition.negate {
        format!("NOT {positive}")
    } else {
        positive
    })
}

/// Escapes `LIKE` wildcards so a value matches literally under `ESCAPE '\'`.
fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(character, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// A file's name: the path after its last separator, either kind.
pub(crate) fn file_name_expression(alias: &str) -> String {
    let path = format!("REPLACE({alias}.file_path, '\\', '/')");
    format!("SUBSTR({path}, LENGTH(RTRIM({path}, REPLACE({path}, '/', ''))) + 1)")
}

/// A case-blind `LIKE` test of `subject` against `value` under `operator`,
/// binding the escaped pattern. A `NULL` subject reads as empty text.
pub fn text_like_test(
    subject: &str,
    operator: TitleCatalogTextOperator,
    value: &str,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    args.push(SqlArg::Text(text_like_pattern(operator, value)));
    text_like_sql(subject, dialect)
}

fn text_like_pattern(operator: TitleCatalogTextOperator, value: &str) -> String {
    let escaped = escape_like(value);
    match operator {
        TitleCatalogTextOperator::Contains => format!("%{escaped}%"),
        TitleCatalogTextOperator::StartsWith => format!("{escaped}%"),
        TitleCatalogTextOperator::EndsWith => format!("%{escaped}"),
        TitleCatalogTextOperator::Equals => escaped,
    }
}

fn text_like_sql(subject: &str, dialect: TitleCatalogSqlDialect) -> String {
    let like = match dialect {
        TitleCatalogSqlDialect::Sqlite => "LIKE",
        TitleCatalogSqlDialect::Postgres => "ILIKE",
    };
    format!("COALESCE({subject}, '') {like} {{}} ESCAPE '\\'")
}

fn text_clause(
    condition: &TitleCatalogTextCondition,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    args.push(SqlArg::Text(text_like_pattern(
        condition.operator,
        &condition.value,
    )));
    let test = |subject: String| text_like_sql(&subject, dialect);
    let positive = match condition.field {
        TitleCatalogTextField::Title => test("titles.name".to_string()),
        TitleCatalogTextField::Path => test("titles.folder_path".to_string()),
        TitleCatalogTextField::ReleaseGroup => {
            live_primary_file_exists(dialect, &test("catalog_file.release_group".to_string()))
        }
        TitleCatalogTextField::FileName => {
            live_primary_file_exists(dialect, &test(file_name_expression("catalog_file")))
        }
    };
    if condition.negate {
        format!("NOT ({positive})")
    } else {
        positive
    }
}

/// Bytes of the title's live files linked to an episode, a collection's
/// ordered path or a series-movie link: what the size column shows.
fn size_on_disk_expression(dialect: TitleCatalogSqlDialect) -> String {
    format!(
        "(SELECT COALESCE(SUM(CASE WHEN catalog_size.size_bytes > 0 \
                                  THEN catalog_size.size_bytes ELSE 0 END), 0) \
            FROM media_files catalog_size \
           WHERE catalog_size.title_id = titles.id \
             AND {} \
             AND (EXISTS (SELECT 1 FROM file_episode_map catalog_size_episode \
                           WHERE catalog_size_episode.file_id = catalog_size.id) \
                  OR EXISTS (SELECT 1 FROM collections catalog_size_collection \
                              WHERE catalog_size_collection.title_id = catalog_size.title_id \
                                AND catalog_size_collection.ordered_path = catalog_size.file_path) \
                  OR EXISTS (SELECT 1 FROM file_series_movie_link_map catalog_size_link \
                              WHERE catalog_size_link.file_id = catalog_size.id)))",
        title_catalog_live_media_file_predicate(dialect, "catalog_size")
    )
}

/// Whether an episode of alias `catalog_progress` holds a live primary file,
/// by the rule the episode progress uses.
fn progress_episode_has_file(dialect: TitleCatalogSqlDialect) -> String {
    format!(
        "EXISTS (SELECT 1 FROM file_episode_map catalog_progress_link \
                   JOIN media_files catalog_progress_file \
                     ON catalog_progress_file.id = catalog_progress_link.file_id \
                  WHERE catalog_progress_link.episode_id = catalog_progress.id \
                    AND {} \
                    AND catalog_progress_link.role = 'primary' \
                    AND catalog_progress_file.scan_status <> 'review_required')",
        title_catalog_live_media_file_predicate(dialect, "catalog_progress_file")
    )
}

/// Episodes on disk over episodes expected as a percentage, `NULL` when no
/// episode is expected: the progress the card shows.
fn episode_progress_expression(
    dialect: TitleCatalogSqlDialect,
    today: NaiveDate,
    args: &mut Vec<SqlArg>,
) -> String {
    let has_file = progress_episode_has_file(dialect);
    let monitored = title_catalog_bool_column_is_true(dialect, "catalog_progress.monitored");
    let aired = episode_aired_by_sql("catalog_progress", "{}");
    let expected = format!("({has_file} OR ({monitored} AND {aired}))");
    // `expected` appears twice, each with one aired-through bind.
    args.push(SqlArg::Text(day_text(today)));
    args.push(SqlArg::Text(day_text(today)));
    format!(
        "(SELECT CASE WHEN COUNT(CASE WHEN {expected} THEN 1 END) > 0 \
                      THEN COUNT(CASE WHEN {has_file} THEN 1 END) * 100.0 \
                           / COUNT(CASE WHEN {expected} THEN 1 END) END \
            FROM episodes catalog_progress \
           WHERE catalog_progress.title_id = titles.id)"
    )
}

/// Bytes of live primary episode files over the episodes they cover, `NULL`
/// when no episode holds one.
fn average_episode_size_expression(dialect: TitleCatalogSqlDialect) -> String {
    let live_file = title_catalog_live_media_file_predicate(dialect, "catalog_average_file");
    let live_episode_file =
        title_catalog_live_media_file_predicate(dialect, "catalog_average_episode_file");
    format!(
        "((SELECT SUM(CASE WHEN catalog_average_file.size_bytes > 0 \
                          THEN catalog_average_file.size_bytes ELSE 0 END) \
             FROM media_files catalog_average_file \
            WHERE catalog_average_file.title_id = titles.id \
              AND catalog_average_file.role = 'primary' \
              AND {live_file} \
              AND EXISTS (SELECT 1 FROM file_episode_map catalog_average_link \
                           WHERE catalog_average_link.file_id = catalog_average_file.id)) \
          * 1.0 / NULLIF((SELECT COUNT(*) FROM episodes catalog_average_episode \
                           WHERE catalog_average_episode.title_id = titles.id \
                             AND EXISTS (SELECT 1 FROM file_episode_map catalog_average_episode_link \
                                           JOIN media_files catalog_average_episode_file \
                                             ON catalog_average_episode_file.id = catalog_average_episode_link.file_id \
                                          WHERE catalog_average_episode_link.episode_id = catalog_average_episode.id \
                                            AND catalog_average_episode_file.role = 'primary' \
                                            AND {live_episode_file})), 0))"
    )
}

/// `value_sql`, an upper-cased certification, placed on the certification
/// ladder; NULL for a label the ladder does not place.
pub fn certification_level_case(value_sql: &str) -> String {
    let arms = CERTIFICATION_LADDER
        .iter()
        .map(|(label, rank)| format!("WHEN {} THEN {rank}", sql_string_literal(label)))
        .collect::<Vec<_>>()
        .join(" ");
    format!("CASE {value_sql} {arms} END")
}

/// The minimum age a title's content ratings imply, read as
/// `content_ratings_age_rating` reads it: the first US row's age, else the
/// first row that gives one. Both probes walk the `(title_id, sort_index)`
/// primary key.
fn minimum_age_expression() -> String {
    let countries = us_country_literals();
    format!(
        "COALESCE(\
           (SELECT catalog_age_us.age_rating FROM title_content_ratings catalog_age_us \
             WHERE catalog_age_us.title_id = titles.id \
               AND LOWER(TRIM(catalog_age_us.country)) IN ({countries}) \
             ORDER BY catalog_age_us.sort_index LIMIT 1), \
           (SELECT catalog_age_any.age_rating FROM title_content_ratings catalog_age_any \
             WHERE catalog_age_any.title_id = titles.id \
               AND catalog_age_any.age_rating IS NOT NULL \
             ORDER BY catalog_age_any.sort_index LIMIT 1))"
    )
}

/// The level of a title's US certification, chosen as
/// `content_ratings_us_certification_label` chooses it: the first non-empty
/// certification of the first US row. NULL when there is none or the ladder
/// does not place it.
fn certification_level_expression(dialect: TitleCatalogSqlDialect) -> String {
    let countries = us_country_literals();
    let first_us_row = format!(
        "catalog_level_rating.title_id = titles.id \
         AND catalog_level_rating.sort_index = \
             (SELECT MIN(catalog_level_us.sort_index) FROM title_content_ratings catalog_level_us \
               WHERE catalog_level_us.title_id = titles.id \
                 AND LOWER(TRIM(catalog_level_us.country)) IN ({countries}))"
    );
    match dialect {
        TitleCatalogSqlDialect::Sqlite => {
            let value =
                "UPPER(TRIM(COALESCE(json_extract(catalog_level_cert.value, '$.value'), '')))";
            format!(
                "(SELECT {} FROM title_content_ratings catalog_level_rating, \
                   json_each(CASE WHEN json_valid(catalog_level_rating.certifications_json) \
                                  THEN CASE WHEN json_type(catalog_level_rating.certifications_json) = 'array' \
                                            THEN catalog_level_rating.certifications_json ELSE '[]' END \
                                  ELSE '[]' END) AS catalog_level_cert \
                  WHERE {first_us_row} AND {value} <> '' \
                  ORDER BY catalog_level_cert.key LIMIT 1)",
                certification_level_case(value)
            )
        }
        TitleCatalogSqlDialect::Postgres => {
            let value = "UPPER(TRIM(COALESCE(catalog_level_cert.value ->> 'value', '')))";
            format!(
                "(SELECT {} FROM title_content_ratings catalog_level_rating \
                   CROSS JOIN LATERAL (SELECT CAST(catalog_level_rating.certifications_json AS jsonb) AS doc) \
                     AS catalog_level_certs \
                   CROSS JOIN LATERAL jsonb_array_elements( \
                       CASE WHEN jsonb_typeof(catalog_level_certs.doc) = 'array' \
                            THEN catalog_level_certs.doc \
                            ELSE CAST('[]' AS jsonb) END) \
                     WITH ORDINALITY AS catalog_level_cert(value, position) \
                  WHERE {first_us_row} AND {value} <> '' \
                  ORDER BY catalog_level_cert.position LIMIT 1)",
                certification_level_case(value)
            )
        }
    }
}

const SEASON_COUNT_EXPRESSION: &str = "(SELECT COUNT(*) FROM collections catalog_season_count \
      WHERE catalog_season_count.title_id = titles.id \
        AND catalog_season_count.collection_type = 'season' \
        AND catalog_season_count.collection_index <> '0')";

fn number_clause(
    condition: &TitleCatalogNumberCondition,
    today: NaiveDate,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    let subject = match condition.field {
        TitleCatalogNumberField::SizeOnDisk => size_on_disk_expression(dialect),
        TitleCatalogNumberField::RuntimeMinutes => "titles.runtime_minutes".to_string(),
        TitleCatalogNumberField::SeasonCount => SEASON_COUNT_EXPRESSION.to_string(),
        TitleCatalogNumberField::EpisodeProgress => {
            episode_progress_expression(dialect, today, args)
        }
        TitleCatalogNumberField::AverageEpisodeSize => average_episode_size_expression(dialect),
        TitleCatalogNumberField::MinimumAge => minimum_age_expression(),
        TitleCatalogNumberField::CertificationLevel => certification_level_expression(dialect),
    };
    // Bounds bind after the subject's own binds, as their placeholders follow it.
    match condition.comparison {
        TitleCatalogNumberComparison::AtLeast(value) => {
            args.push(SqlArg::F64(value));
            format!("{subject} >= {{}}")
        }
        TitleCatalogNumberComparison::AtMost(value) => {
            args.push(SqlArg::F64(value));
            format!("{subject} <= {{}}")
        }
        TitleCatalogNumberComparison::Exactly(value) => {
            args.push(SqlArg::F64(value));
            format!("{subject} = {{}}")
        }
        TitleCatalogNumberComparison::Between(low, high) => {
            // The subject is spelled once, so its binds stay in order.
            args.push(SqlArg::F64(low));
            args.push(SqlArg::F64(high));
            format!("{subject} BETWEEN {{}} AND {{}}")
        }
    }
}

/// A numbered season of the title, monitored or not when `monitored` says.
fn season_exists(dialect: TitleCatalogSqlDialect, monitored: Option<bool>) -> String {
    let monitored_test = match monitored {
        Some(true) => format!(
            " AND {}",
            title_catalog_bool_column_is_true(dialect, "catalog_season.monitored")
        ),
        Some(false) => format!(
            " AND NOT {}",
            title_catalog_bool_column_is_true(dialect, "catalog_season.monitored")
        ),
        None => String::new(),
    };
    format!(
        "EXISTS (SELECT 1 FROM collections catalog_season \
          WHERE catalog_season.title_id = titles.id \
            AND catalog_season.collection_type = 'season' \
            AND catalog_season.collection_index <> '0'{monitored_test})"
    )
}

/// An episode of a numbered season of the title, monitored or not when
/// `monitored` says.
fn numbered_episode_exists(dialect: TitleCatalogSqlDialect, monitored: Option<bool>) -> String {
    let monitored_test = match monitored {
        Some(true) => format!(
            " AND {}",
            title_catalog_bool_column_is_true(dialect, "catalog_monitored_episode.monitored")
        ),
        Some(false) => format!(
            " AND NOT {}",
            title_catalog_bool_column_is_true(dialect, "catalog_monitored_episode.monitored")
        ),
        None => String::new(),
    };
    format!(
        "EXISTS (SELECT 1 FROM episodes catalog_monitored_episode \
           JOIN collections catalog_monitored_season \
             ON catalog_monitored_season.id = catalog_monitored_episode.collection_id \
          WHERE catalog_monitored_episode.title_id = titles.id \
            AND catalog_monitored_season.collection_type = 'season' \
            AND catalog_monitored_season.collection_index <> '0'{monitored_test})"
    )
}

/// Any-of over the chosen shares. A title with nothing to monitor matches
/// none of them.
fn monitored_share_clause(
    shares: &[TitleCatalogMonitoredShare],
    monitored_exists: &str,
    unmonitored_exists: &str,
) -> String {
    let any_of = shares
        .iter()
        .map(|share| match share {
            TitleCatalogMonitoredShare::All => {
                format!("({monitored_exists} AND NOT {unmonitored_exists})")
            }
            TitleCatalogMonitoredShare::Some => {
                format!("({monitored_exists} AND {unmonitored_exists})")
            }
            TitleCatalogMonitoredShare::None => {
                format!("({unmonitored_exists} AND NOT {monitored_exists})")
            }
        })
        .collect::<Vec<_>>()
        .join(" OR ");
    format!("({any_of})")
}

/// A monitored, numbered season with an episode that has aired and no episode
/// holding a live primary file.
fn missing_season_exists(
    dialect: TitleCatalogSqlDialect,
    today: NaiveDate,
    args: &mut Vec<SqlArg>,
) -> String {
    args.push(SqlArg::Text(day_text(today)));
    format!(
        "EXISTS (SELECT 1 FROM collections catalog_missing_season \
          WHERE catalog_missing_season.title_id = titles.id \
            AND catalog_missing_season.collection_type = 'season' \
            AND catalog_missing_season.collection_index <> '0' \
            AND {} \
            AND EXISTS (SELECT 1 FROM episodes catalog_missing_aired \
                         WHERE catalog_missing_aired.collection_id = catalog_missing_season.id \
                           AND {}) \
            AND NOT EXISTS (SELECT 1 FROM episodes catalog_missing_episode \
                              JOIN file_episode_map catalog_missing_link \
                                ON catalog_missing_link.episode_id = catalog_missing_episode.id \
                              JOIN media_files catalog_missing_file \
                                ON catalog_missing_file.id = catalog_missing_link.file_id \
                             WHERE catalog_missing_episode.collection_id = catalog_missing_season.id \
                               AND catalog_missing_file.role = 'primary' \
                               AND {}))",
        title_catalog_bool_column_is_true(dialect, "catalog_missing_season.monitored"),
        episode_aired_by_sql("catalog_missing_aired", "{}"),
        title_catalog_live_media_file_predicate(dialect, "catalog_missing_file")
    )
}

/// The distinct values titles in scope hold in `field`, as `SELECT value`,
/// sorted case-blind and capped at `limit`. For quality profiles these are
/// the lowercased profile ids titles choose for themselves; the application
/// adds the library, facet and global defaults and the profile names.
///
/// Spellings that differ only in case are one value; the first in byte order
/// is shown. `scope_sql` is a test on `titles` and binds before anything here.
pub(super) fn value_options_sql(
    field: TitleCatalogValueField,
    dialect: TitleCatalogSqlDialect,
    scope_sql: &str,
    limit: usize,
) -> String {
    let grouped = |from: String, value: String| {
        format!(
            "SELECT MIN(catalog_option.value) AS value \
               FROM (SELECT {value} AS value FROM {from}) catalog_option \
              WHERE catalog_option.value <> '' \
              GROUP BY LOWER(catalog_option.value) \
              ORDER BY LOWER(MIN(catalog_option.value)) \
              LIMIT {limit}"
        )
    };
    let file_from = |join: &str| {
        format!(
            "titles JOIN media_files catalog_file ON catalog_file.title_id = titles.id{join} \
              WHERE {scope_sql} AND catalog_file.role = 'primary' AND {}",
            title_catalog_live_media_file_predicate(dialect, "catalog_file")
        )
    };
    if let Some(column) = value_field_title_column(field) {
        return grouped(
            format!("titles WHERE {scope_sql}"),
            format!("TRIM(COALESCE({column}, ''))"),
        );
    }
    match field {
        TitleCatalogValueField::AgeRating => grouped(
            format!(
                "{} AND catalog_content_rating.title_id IN (SELECT titles.id FROM titles WHERE {scope_sql})",
                us_certifications_from(dialect)
            ),
            certification_value_expression(dialect).to_string(),
        ),
        TitleCatalogValueField::QualityProfile => grouped(
            format!("titles WHERE {scope_sql}"),
            title_catalog_quality_profile_expression(dialect),
        ),
        TitleCatalogValueField::ReleaseGroup => {
            grouped(file_from(""), release_group_expression("catalog_file"))
        }
        TitleCatalogValueField::Resolution => {
            let facts = title_catalog_quality_facts("catalog_file");
            grouped(
                file_from(&facts.source_join("catalog_file")),
                format!(
                    "COALESCE({}, '')",
                    title_catalog_movie_media_resolution_expression(facts)
                ),
            )
        }
        TitleCatalogValueField::HdrFormat => grouped(
            file_from(""),
            format!(
                "CASE WHEN {hdr} = '' THEN '{SDR_VALUE}' ELSE {hdr} END",
                hdr = hdr_format_expression("catalog_file")
            ),
        ),
        TitleCatalogValueField::AudioCodec => {
            grouped(file_from(""), audio_codec_expression("catalog_file"))
        }
        TitleCatalogValueField::OriginalLanguage
        | TitleCatalogValueField::Country
        | TitleCatalogValueField::Studio
        | TitleCatalogValueField::Network
        | TitleCatalogValueField::MinimumAvailability => unreachable!("title columns return above"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postgres_reads_the_certifications_document_once() {
        let from = us_certifications_from(TitleCatalogSqlDialect::Postgres);
        assert_eq!(
            from.matches("certifications_json AS jsonb").count(),
            1,
            "{from}"
        );
        assert_eq!(from.matches("CAST('[]' AS jsonb)").count(), 1, "{from}");
    }

    #[test]
    fn binds_fold_case_as_each_dialect_folds_columns() {
        assert_eq!(
            fold_case("Éclair DTS-Ü", TitleCatalogSqlDialect::Sqlite, false),
            "Éclair dts-Ü"
        );
        assert_eq!(
            fold_case("éclair dts-ü", TitleCatalogSqlDialect::Sqlite, true),
            "éCLAIR DTS-ü"
        );
        assert_eq!(
            fold_case("Éclair DTS-Ü", TitleCatalogSqlDialect::Postgres, false),
            "éclair dts-ü"
        );
        assert_eq!(
            fold_case("éclair dts-ü", TitleCatalogSqlDialect::Postgres, true),
            "ÉCLAIR DTS-Ü"
        );
    }

    #[test]
    fn like_escaping_keeps_wildcards_literal() {
        assert_eq!(escape_like(r"50%_off\x"), r"50\%\_off\\x");
    }
}
