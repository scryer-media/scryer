//! SQL for the discovery filter builder's finer conditions.
//!
//! Every clause reads alias `t` (`discovery_titles`) of a row the run, media
//! kind and library scope already selected. Language, country and the two
//! titles are residual tests on that row. Ratings and excluded tags are
//! `EXISTS` probes keyed on the title id, served by the primary keys of
//! `discovery_title_metadata_external_ratings` and
//! `discovery_title_metadata_tags`. Age ratings read the title's own
//! `content_ratings_json`. Nothing here orders rows: the conditions only
//! narrow what a read returns.

use scryer_application::{
    DiscoveryConditions, DiscoveryNumberCondition, DiscoveryNumberField, DiscoveryTextCondition,
    DiscoveryTextField, DiscoveryValueCondition, DiscoveryValueField,
    TitleCatalogNumberComparison,
};
use scryer_infrastructure_library::media::titles::store::TitleCatalogSqlDialect;
use scryer_infrastructure_library::media::titles::store::catalog_conditions::{
    RatingTable, certification_level_case, fold_case, ratings_clause, text_like_test,
    us_country_literals,
};

use crate::queries::sql_runtime::SqlArg;

/// A discovery title's ratings.
const DISCOVERY_RATINGS: RatingTable = RatingTable {
    table: "discovery_title_metadata_external_ratings",
    owner_column: "discovery_title_id",
    owner_id: "t.id",
};

fn placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Appends one clause per active condition, binding in placeholder order.
pub(super) fn push_discovery_condition_clauses(
    conditions: &DiscoveryConditions,
    dialect: TitleCatalogSqlDialect,
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
) {
    for (category, keys) in [
        ("genre", &conditions.exclude_genre_tag_keys),
        ("theme", &conditions.exclude_theme_tag_keys),
    ] {
        if keys.is_empty() {
            continue;
        }
        args.push(SqlArg::Text(category.to_string()));
        args.extend(keys.iter().cloned().map(SqlArg::Text));
        clauses.push(format!(
            "NOT EXISTS (SELECT 1 FROM discovery_title_metadata_tags discovery_excluded_tag \
              WHERE discovery_excluded_tag.discovery_title_id = t.id \
                AND LOWER(discovery_excluded_tag.category) = {{}} \
                AND discovery_excluded_tag.tag_key IN ({}))",
            placeholders(keys.len())
        ));
    }

    if !conditions.ratings.is_empty() {
        clauses.push(ratings_clause(
            &conditions.ratings,
            conditions.ratings_match_any,
            conditions.ratings_keep_unrated,
            DISCOVERY_RATINGS,
            args,
        ));
    }

    for condition in &conditions.values {
        push_value_condition(condition, dialect, clauses, args);
    }

    for condition in &conditions.texts {
        clauses.push(text_clause(condition, dialect, args));
    }

    for condition in &conditions.numbers {
        clauses.push(number_clause(condition, dialect, args));
    }
}

fn number_clause(
    condition: &DiscoveryNumberCondition,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    let subject = match condition.field {
        DiscoveryNumberField::MinimumAge => minimum_age_expression(dialect),
        DiscoveryNumberField::CertificationLevel => certification_level_expression(dialect),
    };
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
            args.push(SqlArg::F64(low));
            args.push(SqlArg::F64(high));
            format!("{subject} BETWEEN {{}} AND {{}}")
        }
    }
}

/// `t.content_ratings_json` as a JSON array SQLite can walk; anything else
/// reads as an empty one.
const SQLITE_RATINGS_ARRAY: &str = "CASE WHEN json_valid(t.content_ratings_json) \
     THEN CASE WHEN json_type(t.content_ratings_json) = 'array' \
               THEN t.content_ratings_json ELSE '[]' END \
     ELSE '[]' END";

/// The minimum age a discovery title's content ratings imply, read as
/// `content_ratings_age_rating` reads a library title's: the first US row's
/// age, else the first row that gives one.
fn minimum_age_expression(dialect: TitleCatalogSqlDialect) -> String {
    let countries = us_country_literals();
    match dialect {
        // Each JSON read sits behind a CASE proving the row is an object.
        TitleCatalogSqlDialect::Sqlite => {
            let age = "CASE WHEN discovery_age_row.type = 'object' \
                       THEN CASE WHEN json_type(discovery_age_row.value, '$.age_rating') IN ('integer', 'real') \
                                 THEN json_extract(discovery_age_row.value, '$.age_rating') END END";
            let country = "LOWER(TRIM(COALESCE(CASE WHEN discovery_age_row.type = 'object' \
                               THEN json_extract(discovery_age_row.value, '$.country') END, '')))";
            format!(
                "COALESCE(\
                   (SELECT {age} FROM json_each({SQLITE_RATINGS_ARRAY}) AS discovery_age_row \
                     WHERE {country} IN ({countries}) \
                     ORDER BY discovery_age_row.key LIMIT 1), \
                   (SELECT {age} FROM json_each({SQLITE_RATINGS_ARRAY}) AS discovery_age_row \
                     WHERE ({age}) IS NOT NULL \
                     ORDER BY discovery_age_row.key LIMIT 1))"
            )
        }
        TitleCatalogSqlDialect::Postgres => {
            let age = "CASE WHEN jsonb_typeof(discovery_age_row.value -> 'age_rating') = 'number' \
                       THEN CAST(discovery_age_row.value ->> 'age_rating' AS double precision) END";
            let rows = "(SELECT CAST(t.content_ratings_json AS jsonb) AS doc) AS discovery_age_doc \
                 CROSS JOIN LATERAL jsonb_array_elements( \
                     CASE WHEN jsonb_typeof(discovery_age_doc.doc) = 'array' \
                          THEN discovery_age_doc.doc ELSE CAST('[]' AS jsonb) END) \
                   WITH ORDINALITY AS discovery_age_row(value, position)";
            format!(
                "COALESCE(\
                   (SELECT {age} FROM {rows} \
                     WHERE LOWER(TRIM(COALESCE(discovery_age_row.value ->> 'country', ''))) IN ({countries}) \
                     ORDER BY discovery_age_row.position LIMIT 1), \
                   (SELECT {age} FROM {rows} \
                     WHERE ({age}) IS NOT NULL \
                     ORDER BY discovery_age_row.position LIMIT 1))"
            )
        }
    }
}

/// The level of a discovery title's US certification, chosen as a library
/// title's is: the first non-empty certification of the first US row.
fn certification_level_expression(dialect: TitleCatalogSqlDialect) -> String {
    let countries = us_country_literals();
    match dialect {
        TitleCatalogSqlDialect::Sqlite => {
            let country = |alias: &str| {
                format!(
                    "LOWER(TRIM(COALESCE(CASE WHEN {alias}.type = 'object' \
                         THEN json_extract({alias}.value, '$.country') END, '')))"
                )
            };
            let value = "UPPER(TRIM(COALESCE(CASE WHEN discovery_level_cert.type = 'object' \
                              THEN json_extract(discovery_level_cert.value, '$.value') END, '')))";
            format!(
                "(SELECT {case} \
                   FROM json_each({SQLITE_RATINGS_ARRAY}) AS discovery_level_row, \
                        json_each(CASE WHEN discovery_level_row.type = 'object' \
                                       THEN CASE WHEN json_type(discovery_level_row.value, '$.certifications') = 'array' \
                                                 THEN json_extract(discovery_level_row.value, '$.certifications') \
                                                 ELSE '[]' END \
                                       ELSE '[]' END) AS discovery_level_cert \
                  WHERE discovery_level_row.key = \
                        (SELECT MIN(discovery_level_us.key) \
                           FROM json_each({SQLITE_RATINGS_ARRAY}) AS discovery_level_us \
                          WHERE {us_country} IN ({countries})) \
                    AND {value} <> '' \
                  ORDER BY discovery_level_cert.key LIMIT 1)",
                case = certification_level_case(value),
                us_country = country("discovery_level_us"),
            )
        }
        TitleCatalogSqlDialect::Postgres => {
            let value = "UPPER(TRIM(COALESCE(discovery_level_cert.value ->> 'value', '')))";
            format!(
                "(SELECT {case} \
                   FROM (SELECT CAST(t.content_ratings_json AS jsonb) AS doc) AS discovery_level_doc \
                   CROSS JOIN LATERAL ( \
                       SELECT discovery_level_row.value \
                         FROM jsonb_array_elements( \
                                  CASE WHEN jsonb_typeof(discovery_level_doc.doc) = 'array' \
                                       THEN discovery_level_doc.doc ELSE CAST('[]' AS jsonb) END) \
                              WITH ORDINALITY AS discovery_level_row(value, position) \
                        WHERE LOWER(TRIM(COALESCE(discovery_level_row.value ->> 'country', ''))) IN ({countries}) \
                        ORDER BY discovery_level_row.position LIMIT 1) AS discovery_level_us \
                   CROSS JOIN LATERAL jsonb_array_elements( \
                       CASE WHEN jsonb_typeof(discovery_level_us.value -> 'certifications') = 'array' \
                            THEN discovery_level_us.value -> 'certifications' \
                            ELSE CAST('[]' AS jsonb) END) \
                     WITH ORDINALITY AS discovery_level_cert(value, position) \
                  WHERE {value} <> '' \
                  ORDER BY discovery_level_cert.position LIMIT 1)",
                case = certification_level_case(value),
            )
        }
    }
}

fn text_clause(
    condition: &DiscoveryTextCondition,
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    let subject = match condition.field {
        DiscoveryTextField::Title => "t.display_title",
        DiscoveryTextField::OriginalTitle => "t.original_title",
    };
    let test = text_like_test(subject, condition.operator, &condition.value, dialect, args);
    if condition.negate {
        format!("NOT ({test})")
    } else {
        test
    }
}

fn push_value_condition(
    condition: &DiscoveryValueCondition,
    dialect: TitleCatalogSqlDialect,
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
) {
    if !condition.include.is_empty() {
        clauses.push(value_any_of(
            condition.field,
            &condition.include,
            dialect,
            args,
        ));
    }
    if !condition.exclude.is_empty() {
        let any_of = value_any_of(condition.field, &condition.exclude, dialect, args);
        clauses.push(format!("NOT ({any_of})"));
    }
}

/// The SQL test that a title holds any of `values` in `field`. A title
/// without the value fails it, so its negation keeps that title.
fn value_any_of(
    field: DiscoveryValueField,
    values: &[String],
    dialect: TitleCatalogSqlDialect,
    args: &mut Vec<SqlArg>,
) -> String {
    match field {
        DiscoveryValueField::OriginalLanguage | DiscoveryValueField::Country => {
            args.extend(
                values
                    .iter()
                    .map(|value| SqlArg::Text(fold_case(value, dialect, false))),
            );
            format!(
                "LOWER(TRIM(COALESCE({}, ''))) IN ({})",
                title_value_column(field),
                placeholders(values.len())
            )
        }
        DiscoveryValueField::AgeRating => {
            args.extend(
                values
                    .iter()
                    .map(|value| SqlArg::Text(fold_case(value, dialect, true))),
            );
            format!(
                "EXISTS (SELECT 1 FROM {} AND {} IN ({}))",
                us_certifications_from(dialect),
                certification_value_expression(dialect),
                placeholders(values.len())
            )
        }
    }
}

fn title_value_column(field: DiscoveryValueField) -> &'static str {
    match field {
        DiscoveryValueField::OriginalLanguage => "t.original_language",
        DiscoveryValueField::Country => "t.origin_country",
        DiscoveryValueField::AgeRating => unreachable!("age ratings read the content ratings"),
    }
}

/// The certifications of the US rows of `t.content_ratings_json`, as rows
/// `discovery_certification` beside the rating rows `discovery_rating`,
/// ending in an open `WHERE` the caller extends with `AND`. A column that is
/// not an array, an entry that is not an object, and a `certifications` that
/// is not an array all read as no rows rather than failing the query.
fn us_certifications_from(dialect: TitleCatalogSqlDialect) -> String {
    let countries = us_country_literals();
    match dialect {
        // SQLite evaluates every operand of AND, so each JSON read sits
        // behind a CASE that proves its input first.
        TitleCatalogSqlDialect::Sqlite => format!(
            "json_each(CASE WHEN json_valid(t.content_ratings_json) \
                            THEN CASE WHEN json_type(t.content_ratings_json) = 'array' \
                                      THEN t.content_ratings_json ELSE '[]' END \
                            ELSE '[]' END) AS discovery_rating, \
             json_each(CASE WHEN discovery_rating.type = 'object' \
                            THEN CASE WHEN json_type(discovery_rating.value, '$.certifications') = 'array' \
                                      THEN json_extract(discovery_rating.value, '$.certifications') \
                                      ELSE '[]' END \
                            ELSE '[]' END) AS discovery_certification \
             WHERE LOWER(TRIM(COALESCE(CASE WHEN discovery_rating.type = 'object' \
                                            THEN json_extract(discovery_rating.value, '$.country') END, ''))) \
                   IN ({countries})"
        ),
        TitleCatalogSqlDialect::Postgres => format!(
            "LATERAL (SELECT CAST(t.content_ratings_json AS jsonb) AS doc) AS discovery_ratings \
             CROSS JOIN LATERAL jsonb_array_elements( \
                 CASE WHEN jsonb_typeof(discovery_ratings.doc) = 'array' \
                      THEN discovery_ratings.doc \
                      ELSE CAST('[]' AS jsonb) END) AS discovery_rating(value) \
             CROSS JOIN LATERAL jsonb_array_elements( \
                 CASE WHEN jsonb_typeof(discovery_rating.value -> 'certifications') = 'array' \
                      THEN discovery_rating.value -> 'certifications' \
                      ELSE CAST('[]' AS jsonb) END) AS discovery_certification(value) \
             WHERE LOWER(TRIM(COALESCE(discovery_rating.value ->> 'country', ''))) IN ({countries})"
        ),
    }
}

fn certification_value_expression(dialect: TitleCatalogSqlDialect) -> &'static str {
    match dialect {
        TitleCatalogSqlDialect::Sqlite => {
            "UPPER(TRIM(COALESCE(CASE WHEN discovery_certification.type = 'object' \
                                      THEN json_extract(discovery_certification.value, '$.value') END, '')))"
        }
        TitleCatalogSqlDialect::Postgres => {
            "UPPER(TRIM(COALESCE(discovery_certification.value ->> 'value', '')))"
        }
    }
}

/// The distinct values of `field` over the titles `entitled_sql` lists in
/// its `discovery_title_id` column, sorted and at most `limit`. Spellings
/// that differ only in case are one value; the first in byte order is shown.
pub(super) fn value_options_sql(
    field: DiscoveryValueField,
    dialect: TitleCatalogSqlDialect,
    entitled_sql: &str,
    limit: usize,
) -> String {
    let value = match field {
        DiscoveryValueField::OriginalLanguage | DiscoveryValueField::Country => {
            format!("TRIM(COALESCE({}, ''))", title_value_column(field))
        }
        DiscoveryValueField::AgeRating => certification_value_expression(dialect).to_string(),
    };
    let from = match field {
        DiscoveryValueField::OriginalLanguage | DiscoveryValueField::Country => {
            "discovery_titles t WHERE t.id IN (SELECT discovery_title_id FROM entitled_titles)"
                .to_string()
        }
        DiscoveryValueField::AgeRating => format!(
            "discovery_titles t, {} AND t.id IN (SELECT discovery_title_id FROM entitled_titles)",
            us_certifications_from(dialect)
        ),
    };
    format!(
        "WITH entitled_titles AS ({entitled_sql}) \
         SELECT MIN(discovery_option.value) AS value \
           FROM (SELECT {value} AS value FROM {from}) discovery_option \
          WHERE discovery_option.value <> '' \
          GROUP BY LOWER(discovery_option.value) \
          ORDER BY LOWER(MIN(discovery_option.value)) \
          LIMIT {limit}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postgres_reads_the_content_ratings_document_once() {
        let from = us_certifications_from(TitleCatalogSqlDialect::Postgres);
        assert_eq!(
            from.matches("CAST(t.content_ratings_json AS jsonb)")
                .count(),
            1,
            "{from}"
        );
    }
}
