use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::Utc;
use scryer_application::{AppResult, TitleExternalRating, TitleRatingSummary};
use scryer_domain::{CanonicalMediaTag, Title};

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, SqlTx};

#[derive(Clone, Copy)]
struct MetadataTables {
    owner_column: &'static str,
    tags: &'static str,
    tag_sources: &'static str,
    tag_source_keys: &'static str,
    rating_summaries: &'static str,
    rating_sources: &'static str,
    external_ratings: &'static str,
}

#[derive(Clone, Copy)]
struct MetadataRatingTables {
    owner_column: &'static str,
    rating_summaries: &'static str,
    rating_sources: &'static str,
    external_ratings: &'static str,
}

#[derive(Clone, Copy)]
enum MetadataRatingOwner {
    Title,
    MovieEntity,
    DiscoveryTitle,
}

impl MetadataRatingOwner {
    const fn tables(self) -> MetadataRatingTables {
        match self {
            Self::Title => TITLE_METADATA_TABLES.ratings(),
            Self::MovieEntity => MOVIE_ENTITY_METADATA_RATING_TABLES,
            Self::DiscoveryTitle => DISCOVERY_TITLE_METADATA_TABLES.ratings(),
        }
    }
}

impl MetadataTables {
    const fn ratings(self) -> MetadataRatingTables {
        MetadataRatingTables {
            owner_column: self.owner_column,
            rating_summaries: self.rating_summaries,
            rating_sources: self.rating_sources,
            external_ratings: self.external_ratings,
        }
    }
}

const TITLE_METADATA_TABLES: MetadataTables = MetadataTables {
    owner_column: "title_id",
    tags: "title_metadata_tags",
    tag_sources: "title_metadata_tag_sources",
    tag_source_keys: "title_metadata_tag_source_keys",
    rating_summaries: "title_metadata_rating_summaries",
    rating_sources: "title_metadata_rating_sources",
    external_ratings: "title_metadata_external_ratings",
};

const DISCOVERY_TITLE_METADATA_TABLES: MetadataTables = MetadataTables {
    owner_column: "discovery_title_id",
    tags: "discovery_title_metadata_tags",
    tag_sources: "discovery_title_metadata_tag_sources",
    tag_source_keys: "discovery_title_metadata_tag_source_keys",
    rating_summaries: "discovery_title_metadata_rating_summaries",
    rating_sources: "discovery_title_metadata_rating_sources",
    external_ratings: "discovery_title_metadata_external_ratings",
};

const MOVIE_ENTITY_METADATA_RATING_TABLES: MetadataRatingTables = MetadataRatingTables {
    owner_column: "movie_entity_id",
    rating_summaries: "title_metadata_rating_summaries",
    rating_sources: "title_metadata_rating_sources",
    external_ratings: "title_metadata_external_ratings",
};

pub async fn replace_title_metadata_tags_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    tags: &[CanonicalMediaTag],
) -> AppResult<()> {
    replace_metadata_tags_tx(tx, TITLE_METADATA_TABLES, title_id, tags).await
}

pub async fn replace_discovery_title_metadata_tags_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_id: &str,
    tags: &[CanonicalMediaTag],
) -> AppResult<()> {
    replace_metadata_tags_tx(
        tx,
        DISCOVERY_TITLE_METADATA_TABLES,
        discovery_title_id,
        tags,
    )
    .await
}

async fn replace_metadata_tags_tx(
    tx: &mut SqlTx<'_>,
    tables: MetadataTables,
    owner_id: &str,
    tags: &[CanonicalMediaTag],
) -> AppResult<()> {
    tx.execute(
        &format!(
            "DELETE FROM {} WHERE {} = {{}}",
            tables.tags, tables.owner_column
        ),
        &[SqlArg::Text(owner_id.to_string())],
    )
    .await?;

    let mut seen = HashSet::new();
    for (sort_index, tag) in tags.iter().enumerate() {
        let key = tag.key.trim();
        let category = tag.category.trim();
        let name = tag.name.trim();
        if key.is_empty() || category.is_empty() || name.is_empty() || !seen.insert(key.to_string())
        {
            continue;
        }

        tx.execute(
            &format!(
                "INSERT INTO {} (
                    {}, tag_key, category, name, confidence, is_adult, is_spoiler, sort_index, affinity_signals_json
                ) VALUES ({{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}})",
                tables.tags, tables.owner_column
            ),
            &[
                SqlArg::Text(owner_id.to_string()),
                SqlArg::Text(key.to_string()),
                SqlArg::Text(category.to_string()),
                SqlArg::Text(name.to_string()),
                SqlArg::OptF64(tag.confidence.filter(|value| value.is_finite())),
                SqlArg::Bool(tag.is_adult),
                SqlArg::Bool(tag.is_spoiler),
                SqlArg::I32(sort_index as i32),
                SqlArg::Text(scryer_codec::json::to_string(&tag.affinity_signals).map_err(|error| scryer_application::AppError::Repository(error.to_string()))?),
            ],
        )
        .await?;

        insert_tag_values_tx(
            tx,
            tables,
            tables.tag_sources,
            "source",
            owner_id,
            key,
            &tag.sources,
        )
        .await?;
        insert_tag_values_tx(
            tx,
            tables,
            tables.tag_source_keys,
            "source_tag_key",
            owner_id,
            key,
            &tag.source_tag_keys,
        )
        .await?;
    }

    Ok(())
}

pub async fn attach_metadata_tags_to_titles(
    exec: SqlExec<'_, '_>,
    titles: &mut [Title],
) -> AppResult<()> {
    if titles.is_empty() {
        return Ok(());
    }

    let title_ids = titles
        .iter()
        .map(|title| title.id.clone())
        .collect::<Vec<_>>();
    let tags_by_title = load_title_metadata_tags(exec, &title_ids).await?;
    for title in titles {
        if let Some(tags) = tags_by_title.get(&title.id) {
            title.canonical_tags = tags.clone();
        }
    }
    Ok(())
}

pub async fn load_title_metadata_tags(
    exec: SqlExec<'_, '_>,
    title_ids: &[String],
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    load_metadata_tags(exec, TITLE_METADATA_TABLES, Owners::Ids(title_ids), None).await
}

/// Load a title's tags whose `LOWER(category)` is one of `lowered_categories`
/// (already lowercase), with their sources and source keys. Owners are read in
/// bounded chunks, so any number of ids is bind-safe.
pub async fn load_title_metadata_tags_in_lowered_categories(
    exec: SqlExec<'_, '_>,
    title_ids: &[String],
    lowered_categories: &[&str],
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    load_metadata_tags(
        exec,
        TITLE_METADATA_TABLES,
        Owners::Ids(title_ids),
        Some(CategoryFilter::LoweredIn(lowered_categories)),
    )
    .await
}

/// Load a title's tags whose key starts with `key_prefix`, without regard to
/// ASCII case, with their sources and source keys. Owners are read in bounded
/// chunks, so any number of ids is bind-safe. `key_prefix` must not contain
/// `%` or `_`.
pub async fn load_title_metadata_tags_with_key_prefix(
    exec: SqlExec<'_, '_>,
    title_ids: &[String],
    key_prefix: &str,
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    load_metadata_tags(
        exec,
        TITLE_METADATA_TABLES,
        Owners::Ids(title_ids),
        Some(CategoryFilter::KeyPrefix(key_prefix)),
    )
    .await
}

/// Owners chosen by a `WITH` clause instead of a bound id list, so a read
/// over a whole selection costs the same statements at any selection size.
#[derive(Clone, Copy)]
pub struct OwnerSelection<'a> {
    /// A `WITH ...` clause; its placeholders take `args`, in order.
    pub with_clause: &'a str,
    /// A table expression in `with_clause` with one `id` row per owner.
    pub cte: &'a str,
    pub args: &'a [SqlArg],
}

/// Load the tags whose `LOWER(category)` is one of `lowered_categories`
/// (already lowercase), with their sources and source keys, for the titles a
/// selection names: the same tags, in the same order, as reading those
/// titles' ids, but as three statements whatever the selection's size.
pub async fn load_selected_title_metadata_tags_in_lowered_categories(
    exec: SqlExec<'_, '_>,
    selection: OwnerSelection<'_>,
    lowered_categories: &[&str],
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    load_metadata_tags(
        exec,
        TITLE_METADATA_TABLES,
        Owners::Selected(selection),
        Some(CategoryFilter::LoweredIn(lowered_categories)),
    )
    .await
}

pub async fn load_discovery_title_metadata_tags(
    exec: SqlExec<'_, '_>,
    discovery_title_ids: &[String],
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    load_metadata_tags(
        exec,
        DISCOVERY_TITLE_METADATA_TABLES,
        Owners::Ids(discovery_title_ids),
        None,
    )
    .await
}

/// Load one canonical tag category with its full provenance (confidence,
/// sources, source tag keys).
///
/// Discovery home composition needs genre provenance for up to a couple of
/// thousand pool candidates in order to tell a provider-asserted genre from an
/// AniList tag that was promoted into one. Loading every category for that many
/// titles would multiply the source/source-key joins across ~30 tags per title
/// for no gain, so the category is pushed into the query.
pub async fn load_discovery_title_metadata_tags_in_category(
    exec: SqlExec<'_, '_>,
    discovery_title_ids: &[String],
    category: &str,
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    load_metadata_tags(
        exec,
        DISCOVERY_TITLE_METADATA_TABLES,
        Owners::Ids(discovery_title_ids),
        Some(CategoryFilter::Trimmed(category)),
    )
    .await
}

/// Which tag categories a read keeps.
#[derive(Clone, Copy)]
enum CategoryFilter<'a> {
    /// `LOWER(TRIM(category))` equals this value trimmed and lowercased.
    Trimmed(&'a str),
    /// `LOWER(category)` is one of these lowercase values.
    LoweredIn(&'a [&'a str]),
    /// `LOWER(tag_key)` starts with this value lowercased. Not a category
    /// filter: it keeps tags by key, whatever their category.
    KeyPrefix(&'a str),
}

/// The tag read's condition for [`CategoryFilter::KeyPrefix`]; its one
/// placeholder takes the lowercased prefix followed by `%`.
const KEY_PREFIX_CLAUSE: &str = " AND LOWER(t.tag_key) LIKE {}";

/// The statement that reads `tables`' tags for the owners in `owner_set`,
/// after `with_clause`, kept to `category_clause`.
fn tag_rows_sql(
    tables: MetadataTables,
    with_clause: &str,
    owner_set: &str,
    category_clause: &str,
) -> String {
    let owner_column = tables.owner_column;
    format!(
        "{with_clause}SELECT
            t.{owner_column} AS owner_id,
            t.tag_key AS tag_key,
            t.category AS category,
            t.name AS name,
            t.confidence AS confidence,
            t.affinity_signals_json AS affinity_signals_json,
            t.is_adult AS is_adult,
            t.is_spoiler AS is_spoiler
         FROM {tags} t
         WHERE t.{owner_column} IN {owner_set}{category_clause}
         ORDER BY t.{owner_column}, t.sort_index, t.category, t.name, t.tag_key",
        tags = tables.tags,
    )
}

/// The statement [`load_title_metadata_tags_with_key_prefix`] runs for
/// `title_count` titles, with `{}` placeholders: the title ids, then the
/// key pattern.
#[cfg(test)]
pub(crate) fn title_tags_with_key_prefix_sql(title_count: usize) -> String {
    tag_rows_sql(
        TITLE_METADATA_TABLES,
        "",
        &format!("({})", bind_placeholders(title_count)),
        KEY_PREFIX_CLAUSE,
    )
}

/// Owner ids bound into one tag read statement. Each statement binds one value
/// per owner plus at most one category, which keeps every statement well under
/// the sqlite and postgres bind ceilings.
const METADATA_TAG_OWNER_CHUNK: usize = 900;

/// Whose tags a read loads.
#[derive(Clone, Copy)]
enum Owners<'a> {
    Ids(&'a [String]),
    Selected(OwnerSelection<'a>),
}

/// One tag read's owners as SQL: `owner_column IN {owner_set}`, after an
/// optional `with_clause`. `args` bind the placeholders of both, which come
/// before any category placeholder.
#[derive(Clone, Copy)]
struct OwnerFilter<'a> {
    with_clause: &'a str,
    owner_set: &'a str,
    args: &'a [SqlArg],
}

/// Reads tags, their sources and their source keys as three statements per
/// chunk of owners and merges them in Rust. Joining the three tables in one
/// statement returns tags x sources x keys rows per tag.
///
/// The merged lists match what one joined read ordered by tag
/// `(sort_index, category, name)`, then source `(sort_index, source)`, then
/// source key `(sort_index, source_tag_key)` produces: tags in that order,
/// sources and source keys each in their own order, trimmed, blank values
/// dropped and repeats kept only at their first position.
///
/// An id list is read [`METADATA_TAG_OWNER_CHUNK`] owners at a time; a
/// selection is read in one set of three statements, each restating the
/// selection's `WITH` clause.
async fn load_metadata_tags(
    mut exec: SqlExec<'_, '_>,
    tables: MetadataTables,
    owners: Owners<'_>,
    category: Option<CategoryFilter<'_>>,
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    let (category_clause, category_args) = match category {
        None => (String::new(), Vec::new()),
        Some(CategoryFilter::Trimmed(category)) => (
            " AND LOWER(TRIM(t.category)) = {}".to_string(),
            vec![SqlArg::Text(category.trim().to_ascii_lowercase())],
        ),
        Some(CategoryFilter::LoweredIn(categories)) => (
            format!(
                " AND LOWER(t.category) IN ({})",
                bind_placeholders(categories.len())
            ),
            categories
                .iter()
                .map(|category| SqlArg::Text((*category).to_string()))
                .collect(),
        ),
        Some(CategoryFilter::KeyPrefix(prefix)) => {
            debug_assert!(!prefix.contains(['%', '_']), "{prefix}");
            (
                KEY_PREFIX_CLAUSE.to_string(),
                vec![SqlArg::Text(format!("{}%", prefix.to_ascii_lowercase()))],
            )
        }
    };
    let category = category.map(|_| (category_clause.as_str(), category_args.as_slice()));
    let mut merged = BTreeMap::<String, OwnerTags>::new();
    match owners {
        Owners::Ids(owner_ids) => {
            for chunk in owner_ids.chunks(METADATA_TAG_OWNER_CHUNK) {
                let owner_set = format!("({})", bind_placeholders(chunk.len()));
                let owner_args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
                load_metadata_tags_chunk(
                    reborrow_exec(&mut exec),
                    tables,
                    OwnerFilter {
                        with_clause: "",
                        owner_set: &owner_set,
                        args: &owner_args,
                    },
                    category,
                    &mut merged,
                )
                .await?;
            }
        }
        Owners::Selected(selection) => {
            let with_clause = format!("{} ", selection.with_clause.trim_end());
            let owner_set = format!("(SELECT id FROM {})", selection.cte);
            load_metadata_tags_chunk(
                reborrow_exec(&mut exec),
                tables,
                OwnerFilter {
                    with_clause: &with_clause,
                    owner_set: &owner_set,
                    args: selection.args,
                },
                category,
                &mut merged,
            )
            .await?;
        }
    }
    Ok(merged
        .into_iter()
        .map(|(owner_id, owner_tags)| (owner_id, owner_tags.tags))
        .collect())
}

#[derive(Default)]
struct OwnerTags {
    tags: Vec<CanonicalMediaTag>,
    index_by_key: HashMap<String, usize>,
}

fn reborrow_exec<'a, 'db>(exec: &'a mut SqlExec<'_, 'db>) -> SqlExec<'a, 'db> {
    match exec {
        SqlExec::Target(target) => SqlExec::Target(*target),
        SqlExec::Tx(tx) => SqlExec::Tx(tx),
    }
}

async fn load_metadata_tags_chunk(
    mut exec: SqlExec<'_, '_>,
    tables: MetadataTables,
    owners: OwnerFilter<'_>,
    category: Option<(&str, &[SqlArg])>,
    merged: &mut BTreeMap<String, OwnerTags>,
) -> AppResult<()> {
    let OwnerFilter {
        with_clause,
        owner_set,
        args: owner_args,
    } = owners;
    let mut args = owner_args.to_vec();
    let category_clause = match category {
        Some((clause, category_args)) => {
            args.extend(category_args.iter().cloned());
            clause
        }
        None => "",
    };
    let owner_column = tables.owner_column;

    let tag_rows = SqlRuntime::fetch_all(
        reborrow_exec(&mut exec),
        &tag_rows_sql(tables, with_clause, owner_set, category_clause),
        &args,
    )
    .await?;
    if tag_rows.is_empty() {
        return Ok(());
    }
    for row in &tag_rows {
        let owner_id = row.text("owner_id")?;
        let tag_key = row.text("tag_key")?;
        let owner_tags = merged.entry(owner_id).or_default();
        if owner_tags.index_by_key.contains_key(&tag_key) {
            continue;
        }
        owner_tags
            .index_by_key
            .insert(tag_key.clone(), owner_tags.tags.len());
        owner_tags.tags.push(CanonicalMediaTag {
            affinity_signals: scryer_codec::json::from_str(&row.text("affinity_signals_json")?)
                .map_err(|error| scryer_application::AppError::Repository(error.to_string()))?,
            key: tag_key,
            category: row.text("category")?,
            name: row.text("name")?,
            confidence: row.opt_f64("confidence")?,
            sources: Vec::new(),
            source_tag_keys: Vec::new(),
            is_adult: row.bool("is_adult")?,
            is_spoiler: row.bool("is_spoiler")?,
        });
    }

    // With a category, only values of tags in that category are wanted; the
    // join is on the tag's primary key, so it adds no rows.
    let category_join = if category.is_some() {
        format!(
            " JOIN {tags} t ON t.{owner_column} = v.{owner_column} AND t.tag_key = v.tag_key",
            tags = tables.tags,
        )
    } else {
        String::new()
    };
    type ValuesOf = fn(&mut CanonicalMediaTag) -> &mut Vec<String>;
    let tag_values: [(&str, &str, ValuesOf); 2] = [
        (tables.tag_sources, "source", |tag| &mut tag.sources),
        (tables.tag_source_keys, "source_tag_key", |tag| {
            &mut tag.source_tag_keys
        }),
    ];
    for (table, column, values_of) in tag_values {
        let rows = SqlRuntime::fetch_all(
            reborrow_exec(&mut exec),
            &format!(
                "{with_clause}SELECT v.{owner_column} AS owner_id, v.tag_key AS tag_key, v.{column} AS tag_value
                 FROM {table} v{category_join}
                 WHERE v.{owner_column} IN {owner_set}{category_clause}
                 ORDER BY v.{owner_column}, v.tag_key, v.sort_index, v.{column}"
            ),
            &args,
        )
        .await?;
        for row in &rows {
            let owner_id = row.text("owner_id")?;
            let tag_key = row.text("tag_key")?;
            let Some(owner_tags) = merged.get_mut(&owner_id) else {
                continue;
            };
            let Some(&index) = owner_tags.index_by_key.get(&tag_key) else {
                continue;
            };
            push_unique_opt(
                values_of(&mut owner_tags.tags[index]),
                row.opt_text("tag_value")?,
            );
        }
    }
    Ok(())
}

pub async fn replace_title_metadata_ratings_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    ratings: &TitleRatingSummary,
) -> AppResult<()> {
    replace_metadata_ratings_tx(tx, MetadataRatingOwner::Title, title_id, ratings).await
}

pub async fn replace_movie_entity_metadata_ratings_tx(
    tx: &mut SqlTx<'_>,
    movie_entity_id: &str,
    ratings: &TitleRatingSummary,
) -> AppResult<()> {
    replace_metadata_ratings_tx(
        tx,
        MetadataRatingOwner::MovieEntity,
        movie_entity_id,
        ratings,
    )
    .await
}

pub async fn replace_discovery_title_metadata_ratings_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_id: &str,
    ratings: &TitleRatingSummary,
) -> AppResult<()> {
    replace_metadata_ratings_tx(
        tx,
        MetadataRatingOwner::DiscoveryTitle,
        discovery_title_id,
        ratings,
    )
    .await
}

async fn replace_metadata_ratings_tx(
    tx: &mut SqlTx<'_>,
    owner: MetadataRatingOwner,
    owner_id: &str,
    ratings: &TitleRatingSummary,
) -> AppResult<()> {
    let tables = owner.tables();
    for table in [
        tables.external_ratings,
        tables.rating_sources,
        tables.rating_summaries,
    ] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE {} = {{}}", tables.owner_column),
            &[SqlArg::Text(owner_id.to_string())],
        )
        .await?;
    }

    let now = Utc::now();
    if ratings.rating.is_some() {
        tx.execute(
            &format!(
                "INSERT INTO {} ({}, rating, created_at, updated_at)
                 VALUES ({{}}, {{}}, {{}}, {{}})",
                tables.rating_summaries, tables.owner_column
            ),
            &[
                SqlArg::Text(owner_id.to_string()),
                SqlArg::OptF64(ratings.rating),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }

    let mut seen_sources = HashSet::new();
    for (sort_index, source) in ratings.rating_sources.iter().enumerate() {
        let source = source.trim();
        if source.is_empty() || !seen_sources.insert(source.to_ascii_lowercase()) {
            continue;
        }
        tx.execute(
            &format!(
                "INSERT INTO {} ({}, source, sort_index, created_at, updated_at)
                 VALUES ({{}}, {{}}, {{}}, {{}}, {{}})",
                tables.rating_sources, tables.owner_column
            ),
            &[
                SqlArg::Text(owner_id.to_string()),
                SqlArg::Text(source.to_string()),
                SqlArg::I32(sort_index as i32),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }

    let mut seen_external = HashSet::new();
    for (sort_index, rating) in ratings.external_ratings.iter().enumerate() {
        let source = rating.source.trim();
        if source.is_empty() || !seen_external.insert(source.to_ascii_lowercase()) {
            continue;
        }
        tx.execute(
            &format!(
                "INSERT INTO {} (
                    {}, source, sort_index, value, score, normalized, votes, url,
                    created_at, updated_at
                ) VALUES ({{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}})",
                tables.external_ratings, tables.owner_column
            ),
            &[
                SqlArg::Text(owner_id.to_string()),
                SqlArg::Text(source.to_string()),
                SqlArg::I32(sort_index as i32),
                SqlArg::OptF64(rating.value.filter(|value| value.is_finite())),
                SqlArg::OptF64(rating.score.filter(|value| value.is_finite())),
                SqlArg::OptF64(Some(rating.normalized).filter(|value| value.is_finite())),
                SqlArg::OptI32(rating.votes),
                SqlArg::Text(rating.url.trim().to_string()),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }

    Ok(())
}

pub async fn load_title_metadata_ratings(
    exec: SqlExec<'_, '_>,
    title_ids: &[String],
) -> AppResult<BTreeMap<String, TitleRatingSummary>> {
    load_metadata_ratings(exec, MetadataRatingOwner::Title, title_ids).await
}

pub async fn load_movie_entity_metadata_ratings(
    exec: SqlExec<'_, '_>,
    movie_entity_ids: &[String],
) -> AppResult<BTreeMap<String, TitleRatingSummary>> {
    load_metadata_ratings(exec, MetadataRatingOwner::MovieEntity, movie_entity_ids).await
}

pub async fn load_discovery_title_metadata_ratings(
    exec: SqlExec<'_, '_>,
    discovery_title_ids: &[String],
) -> AppResult<BTreeMap<String, TitleRatingSummary>> {
    load_metadata_ratings(
        exec,
        MetadataRatingOwner::DiscoveryTitle,
        discovery_title_ids,
    )
    .await
}

/// Reads every owner's ratings in one statement, which binds each owner three
/// times. Only a list too long for one statement is read a third of
/// [`METADATA_TAG_OWNER_CHUNK`] distinct owners at a time; an owner's rows
/// always come from one statement.
async fn load_metadata_ratings(
    mut exec: SqlExec<'_, '_>,
    owner: MetadataRatingOwner,
    owner_ids: &[String],
) -> AppResult<BTreeMap<String, TitleRatingSummary>> {
    let (owner_ids, per_statement) = id_list_statements(
        owner_ids,
        3,
        0,
        max_binds(&exec),
        METADATA_TAG_OWNER_CHUNK / 3,
    );
    let mut ratings = BTreeMap::new();
    for chunk in owner_ids.chunks(per_statement) {
        ratings.extend(load_metadata_ratings_chunk(reborrow_exec(&mut exec), owner, chunk).await?);
    }
    Ok(ratings)
}

async fn load_metadata_ratings_chunk(
    exec: SqlExec<'_, '_>,
    owner: MetadataRatingOwner,
    owner_ids: &[String],
) -> AppResult<BTreeMap<String, TitleRatingSummary>> {
    if owner_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let tables = owner.tables();
    let placeholders = bind_placeholders(owner_ids.len());
    let sql = format!(
        "WITH metadata_ratings(
            owner_id,
            row_kind,
            rating,
            rating_source,
            external_source,
            external_value,
            external_score,
            external_normalized,
            external_votes,
            external_url,
            sort_index,
            source_name
         ) AS (
            SELECT
                summary.{owner_column},
                0,
                summary.rating,
                CAST(NULL AS TEXT),
                CAST(NULL AS TEXT),
                CAST(NULL AS DOUBLE PRECISION),
                CAST(NULL AS DOUBLE PRECISION),
                CAST(NULL AS DOUBLE PRECISION),
                CAST(NULL AS INTEGER),
                CAST(NULL AS TEXT),
                CAST(NULL AS INTEGER),
                CAST(NULL AS TEXT)
              FROM {rating_summaries} summary
             WHERE summary.{owner_column} IN ({placeholders})
            UNION ALL
            SELECT
                source.{owner_column},
                1,
                CAST(NULL AS DOUBLE PRECISION),
                source.source,
                CAST(NULL AS TEXT),
                CAST(NULL AS DOUBLE PRECISION),
                CAST(NULL AS DOUBLE PRECISION),
                CAST(NULL AS DOUBLE PRECISION),
                CAST(NULL AS INTEGER),
                CAST(NULL AS TEXT),
                source.sort_index,
                source.source
              FROM {rating_sources} source
             WHERE source.{owner_column} IN ({placeholders})
            UNION ALL
            SELECT
                external.{owner_column},
                2,
                CAST(NULL AS DOUBLE PRECISION),
                CAST(NULL AS TEXT),
                external.source,
                external.value,
                external.score,
                external.normalized,
                external.votes,
                external.url,
                external.sort_index,
                external.source
              FROM {external_ratings} external
             WHERE external.{owner_column} IN ({placeholders})
         )
         SELECT
            owner_id,
            rating,
            rating_source,
            external_source,
            external_value,
            external_score,
            external_normalized,
            external_votes,
            external_url
           FROM metadata_ratings
          ORDER BY owner_id, row_kind, sort_index, source_name",
        owner_column = tables.owner_column,
        rating_summaries = tables.rating_summaries,
        rating_sources = tables.rating_sources,
        external_ratings = tables.external_ratings,
    );
    let args = (0..3)
        .flat_map(|_| owner_ids.iter().cloned().map(SqlArg::Text))
        .collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(exec, &sql, &args).await?;
    rows_to_ratings_by_owner(&rows)
}

async fn insert_tag_values_tx(
    tx: &mut SqlTx<'_>,
    tables: MetadataTables,
    table: &str,
    column: &str,
    owner_id: &str,
    tag_key: &str,
    values: &[String],
) -> AppResult<()> {
    let mut seen = HashSet::new();
    for (sort_index, value) in values.iter().enumerate() {
        let value = value.trim();
        if value.is_empty() || !seen.insert(value.to_string()) {
            continue;
        }
        tx.execute(
            &format!(
                "INSERT INTO {table} ({}, tag_key, {column}, sort_index)
                 VALUES ({{}}, {{}}, {{}}, {{}})",
                tables.owner_column
            ),
            &[
                SqlArg::Text(owner_id.to_string()),
                SqlArg::Text(tag_key.to_string()),
                SqlArg::Text(value.to_string()),
                SqlArg::I32(sort_index as i32),
            ],
        )
        .await?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn rows_to_tags_by_owner<'a>(
    rows: impl IntoIterator<Item = &'a crate::queries::sql_runtime::SqlRow>,
) -> AppResult<BTreeMap<String, Vec<CanonicalMediaTag>>> {
    #[derive(Default)]
    struct OrderedOwnerTags {
        tag_order: Vec<String>,
        tags: BTreeMap<String, CanonicalMediaTag>,
    }

    let mut tags = BTreeMap::<String, OrderedOwnerTags>::new();
    for row in rows {
        let owner_id = row.text("owner_id")?;
        let tag_key = row.text("tag_key")?;
        let owner_tags = tags.entry(owner_id).or_default();
        if !owner_tags.tags.contains_key(&tag_key) {
            owner_tags.tag_order.push(tag_key.clone());
            owner_tags.tags.insert(
                tag_key.clone(),
                CanonicalMediaTag {
                    affinity_signals: scryer_codec::json::from_str(
                        &row.text("affinity_signals_json")?,
                    )
                    .map_err(|error| scryer_application::AppError::Repository(error.to_string()))?,
                    key: tag_key.clone(),
                    category: row.text("category")?,
                    name: row.text("name")?,
                    confidence: row.opt_f64("confidence")?,
                    sources: Vec::new(),
                    source_tag_keys: Vec::new(),
                    is_adult: row.bool("is_adult")?,
                    is_spoiler: row.bool("is_spoiler")?,
                },
            );
        }
        let tag = owner_tags
            .tags
            .get_mut(&tag_key)
            .expect("metadata tag was inserted before lookup");
        push_unique_opt(&mut tag.sources, row.opt_text("source")?);
        push_unique_opt(&mut tag.source_tag_keys, row.opt_text("source_tag_key")?);
    }
    Ok(tags
        .into_iter()
        .map(|(owner_id, tags)| {
            let values = tags
                .tag_order
                .into_iter()
                .filter_map(|tag_key| tags.tags.get(&tag_key).cloned())
                .collect();
            (owner_id, values)
        })
        .collect())
}

fn rows_to_ratings_by_owner(
    rows: &[crate::queries::sql_runtime::SqlRow],
) -> AppResult<BTreeMap<String, TitleRatingSummary>> {
    let mut ratings_by_owner = BTreeMap::<String, TitleRatingSummary>::new();
    for row in rows {
        let owner_id = row.text("owner_id")?;
        let ratings = ratings_by_owner.entry(owner_id).or_default();
        if ratings.rating.is_none() {
            ratings.rating = row.opt_f64("rating")?;
        }
        push_unique_opt(&mut ratings.rating_sources, row.opt_text("rating_source")?);
        let Some(source) = row.opt_text("external_source")? else {
            continue;
        };
        if source.trim().is_empty()
            || ratings
                .external_ratings
                .iter()
                .any(|rating| rating.source == source)
        {
            continue;
        }
        ratings.external_ratings.push(TitleExternalRating {
            source,
            value: row.opt_f64("external_value")?,
            score: row.opt_f64("external_score")?,
            normalized: row.opt_f64("external_normalized")?.unwrap_or_default(),
            votes: row
                .opt_i64("external_votes")?
                .and_then(|value| i32::try_from(value).ok()),
            url: row.opt_text("external_url")?.unwrap_or_default(),
        });
    }
    Ok(ratings_by_owner)
}

fn push_unique_opt(values: &mut Vec<String>, value: Option<String>) {
    let Some(value) = value else {
        return;
    };
    let value = value.trim();
    if !value.is_empty() && !values.iter().any(|existing| existing == value) {
        values.push(value.to_string());
    }
}

fn bind_placeholders(count: usize) -> String {
    Vec::from_fn(count, |_| "{}").join(", ")
}
