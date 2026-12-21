//! SQL for the discovery filter builder's finer conditions.
//!
//! Every clause reads alias `t` (`discovery_titles`) of a row the run, media
//! kind and library scope already selected. Language, country and the two
//! titles are residual tests on that row. Ratings and excluded tags are
//! `EXISTS` probes keyed on the title id, served by the primary keys of
//! `discovery_title_metadata_external_ratings` and
//! `discovery_title_metadata_tags`. Age ratings read the certification index
//! of `discovery_title_content_certifications`; the minimum age and the
//! certification level walk that table's and
//! `discovery_title_content_ratings`' primary keys. Nothing here orders rows: the conditions only
//! narrow what a read returns.

use scryer_application::{
    DiscoveryConditions, DiscoveryNumberCondition, DiscoveryNumberField, DiscoveryTextCondition,
    DiscoveryTextField, DiscoveryValueCondition, DiscoveryValueField, TitleCatalogNumberComparison,
};
use scryer_infrastructure_library::media::titles::store::TitleCatalogSqlDialect;
use scryer_infrastructure_library::media::titles::store::catalog_conditions::{
    CERTIFICATION_VALUE, ContentRatingTables, RatingTable, certification_level_expression,
    fold_case, minimum_age_expression, ratings_clause, text_like_test, us_certification_rows,
    us_certification_test,
};

use crate::queries::sql_runtime::SqlArg;

/// A discovery title's content ratings.
pub(super) const DISCOVERY_CONTENT_RATINGS: ContentRatingTables = ContentRatingTables {
    ratings: "discovery_title_content_ratings",
    certifications: "discovery_title_content_certifications",
    owner_column: "discovery_title_id",
    owner_id: "t.id",
};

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
        DiscoveryNumberField::MinimumAge => minimum_age_expression(&DISCOVERY_CONTENT_RATINGS),
        DiscoveryNumberField::CertificationLevel => {
            certification_level_expression(&DISCOVERY_CONTENT_RATINGS)
        }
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
            us_certification_test(&DISCOVERY_CONTENT_RATINGS, values.len())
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

/// The distinct values of `field` over the titles `entitled_sql` lists in
/// its `discovery_title_id` column, sorted and at most `limit`. Spellings
/// that differ only in case are one value; the first in byte order is shown.
pub(super) fn value_options_sql(
    field: DiscoveryValueField,
    entitled_sql: &str,
    limit: usize,
) -> String {
    let value = match field {
        DiscoveryValueField::OriginalLanguage | DiscoveryValueField::Country => {
            format!("TRIM(COALESCE({}, ''))", title_value_column(field))
        }
        DiscoveryValueField::AgeRating => CERTIFICATION_VALUE.to_string(),
    };
    let from = match field {
        DiscoveryValueField::OriginalLanguage | DiscoveryValueField::Country => {
            "discovery_titles t WHERE t.id IN (SELECT discovery_title_id FROM entitled_titles)"
                .to_string()
        }
        DiscoveryValueField::AgeRating => format!(
            "{} AND catalog_certification.discovery_title_id IN \
             (SELECT discovery_title_id FROM entitled_titles)",
            us_certification_rows(&DISCOVERY_CONTENT_RATINGS)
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
