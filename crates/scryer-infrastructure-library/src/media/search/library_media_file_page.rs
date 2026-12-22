//! The media file page: one paged, filtered and ordered read of the files of
//! a library facet or of one title, its totals, and its filter options.
//!
//! A page is two reads: the ids of the window in order, then the columns of
//! those files. The first carries no wide column through a sort, and walks an
//! index in the page's order where migration 0398 gives it one.

use scryer_application::{
    AppResult, LibraryMediaFileFilterOptions, LibraryMediaFilePage, LibraryMediaFilePageRequest,
    LibraryMediaFileRow, LibraryMediaFileScope, LibraryMediaFileSortKey, LibraryMediaFileTotals,
    MediaFileRole, SortDirection, TitleCatalogTextOperator, derive_primary_quality_label,
};
use scryer_domain::{MediaFacet, ProfileSlot};
use std::collections::HashMap;

use super::media_file_store::{live_media_file_predicate_for, parse_stored_video_codec};
use crate::media::shows::store::calendar_number;
use crate::media::titles::store::catalog_conditions::{file_name_expression, text_like_test};
use crate::media::titles::store::title_catalog_dialect_for_datastore;
use crate::queries::sql_runtime::{SqlArg, SqlRow, SqlRuntime, StoreDatastore, repo_err};

/// Sorts a file with no season or episode number after every numbered one.
const UNNUMBERED: &str = "2147483647";

fn is_postgres(datastore: &StoreDatastore) -> bool {
    matches!(datastore, StoreDatastore::Postgres { .. })
}

fn collation(postgres: bool) -> &'static str {
    if postgres { "\"C\"" } else { "BINARY" }
}

fn direction_sql(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
    }
}

fn bind_all(values: &[String], args: &mut Vec<SqlArg>) -> String {
    args.extend(values.iter().cloned().map(SqlArg::Text));
    vec!["{}"; values.len()].join(", ")
}

/// The quality label a file shows, empty when nothing tells its quality: the
/// SQL form of `derive_primary_quality_label`, which the rows are labelled by.
/// The order, the filter and the filter options all read this one expression.
/// The text is an index expression of migration 0398 and must stay in step
/// with it.
// Mirrors `quality_from_video_dimensions` in scryer-application; the two must change together.
fn quality_label_expression(alias: &str) -> String {
    format!(
        "CASE WHEN {alias}.video_width >= 7680 OR {alias}.video_height >= 4200 THEN '4320p' \
         WHEN {alias}.video_width >= 3200 OR {alias}.video_height >= 2100 THEN '4K' \
         WHEN {alias}.video_width >= 2400 OR {alias}.video_height >= 1300 THEN '1440p' \
         WHEN {alias}.video_width >= 1800 OR {alias}.video_height >= 1000 THEN '1080p' \
         WHEN {alias}.video_width >= 1200 OR {alias}.video_height >= 700 THEN '720p' \
         WHEN {alias}.video_width >= 1000 OR {alias}.video_height >= 560 THEN '576p' \
         WHEN {alias}.video_width > 0 AND {alias}.video_height > 0 THEN '480p' \
         WHEN TRIM(COALESCE({alias}.quality_id, '')) <> '' THEN TRIM({alias}.quality_id) \
         ELSE TRIM(COALESCE({alias}.resolution, '')) END"
    )
}

/// Ranks a file's quality label, higher is better; 0 for a label outside the
/// known ladder. The text is an index expression of migration 0398 and must
/// stay in step with it.
fn quality_rank_expression(alias: &str) -> String {
    format!(
        "CASE UPPER({label}) \
         WHEN '4320P' THEN 9 WHEN '4K' THEN 8 WHEN '2160P' THEN 8 WHEN '1440P' THEN 7 \
         WHEN '1080P' THEN 6 WHEN '1080I' THEN 5 WHEN '720P' THEN 4 WHEN '576P' THEN 3 \
         WHEN '480P' THEN 2 WHEN '360P' THEN 1 ELSE 0 END",
        label = quality_label_expression(alias)
    )
}

/// The lowest episode a file covers: the one its row names and is ordered by.
fn lowest_episode_id_expression(postgres: bool) -> String {
    format!(
        "(SELECT le.id FROM file_episode_map lf \
            JOIN episodes le ON le.id = lf.episode_id \
           WHERE lf.file_id = mf.id \
           ORDER BY COALESCE({season}, {UNNUMBERED}), COALESCE({episode}, {UNNUMBERED}), le.id \
           LIMIT 1)",
        season = calendar_number(postgres, "le.season_number"),
        episode = calendar_number(postgres, "le.episode_number"),
    )
}

/// The file's role: primary when it is the primary of any episode it covers.
const ROLE: &str = "COALESCE((SELECT MAX(rf.role) FROM file_episode_map rf \
     WHERE rf.file_id = mf.id), mf.role)";

/// A file's release group as the caller may see it, binding the libraries
/// that show theirs when not all in scope do.
fn release_group_expression(scope: &LibraryMediaFileScope, args: &mut Vec<SqlArg>) -> String {
    if scope.shows_every_release_group() {
        "mf.release_group".to_string()
    } else if scope.release_group_library_ids.is_empty() {
        "CAST(NULL AS TEXT)".to_string()
    } else {
        format!(
            "(CASE WHEN t.library_id IN ({}) THEN mf.release_group END)",
            bind_all(&scope.release_group_library_ids, args)
        )
    }
}

/// Which table a read walks first.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Driver {
    Titles,
    Files,
}

/// The scope's titles and files joined, and its `WHERE` clauses.
///
/// SQLite keeps no reliable statistics, so its join order is fixed: `CROSS
/// JOIN` reads the left table first. `walks_title_order` keeps SQLite off the
/// library indexes when several libraries are read, whose ids would each be a
/// separate walk and leave the titles to be sorted.
fn scoped_source(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    driver: Driver,
    walks_title_order: bool,
    args: &mut Vec<SqlArg>,
) -> (String, String) {
    let postgres = is_postgres(datastore);
    let join = if postgres { "JOIN" } else { "CROSS JOIN" };
    let from = match driver {
        Driver::Titles => {
            format!("FROM titles t {join} media_files mf ON mf.title_id = t.id")
        }
        Driver::Files => {
            format!("FROM media_files mf {join} titles t ON t.id = mf.title_id")
        }
    };
    let unindexed = if walks_title_order && !postgres && scope.library_ids.len() > 1 {
        "+"
    } else {
        ""
    };
    let mut clauses = Vec::new();
    if let Some(title_id) = &scope.title_id {
        args.push(SqlArg::Text(title_id.clone()));
        clauses.push("t.id = {}".to_string());
    }
    clauses.push(format!(
        "{unindexed}t.library_id IN ({})",
        bind_all(&scope.library_ids, args)
    ));
    args.push(SqlArg::Text(scope.facet.as_str().to_string()));
    clauses.push(format!("{unindexed}t.facet = {{}}"));
    let live = live_media_file_predicate_for(datastore, "mf");
    // PostgreSQL takes each `POSITION(..) = 0` in the test to keep one file in
    // two hundred, expects next to none in all, and then sorts the whole scope
    // instead of walking an index in the page's order. Inside a CASE the test
    // is estimated to keep half the files.
    clauses.push(if postgres {
        format!("CASE WHEN {live} THEN TRUE ELSE FALSE END")
    } else {
        live
    });
    (from, clauses.join(" AND "))
}

/// The filter's clauses, each led by ` AND `.
fn filter_sql(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    args: &mut Vec<SqlArg>,
) -> String {
    let postgres = is_postgres(datastore);
    let dialect = title_catalog_dialect_for_datastore(datastore);
    let filter = &request.filter;
    let mut clauses = Vec::new();
    if let Some(season) = filter.season_number {
        args.push(SqlArg::I64(i64::from(season)));
        clauses.push(format!(
            "EXISTS (SELECT 1 FROM file_episode_map sf \
                       JOIN episodes se ON se.id = sf.episode_id \
                      WHERE sf.file_id = mf.id AND {} = {{}})",
            calendar_number(postgres, "se.season_number")
        ));
    }
    if let Some(search) = &filter.search {
        let contains = TitleCatalogTextOperator::Contains;
        let title = text_like_test("t.name", contains, search, dialect, args);
        let file = text_like_test(&file_name_expression("mf"), contains, search, dialect, args);
        clauses.push(format!("({title} OR {file})"));
    }
    if !filter.quality_labels.is_empty() {
        clauses.push(format!(
            "({}) IN ({})",
            quality_label_expression("mf"),
            bind_all(&filter.quality_labels, args)
        ));
    }
    if !filter.release_groups.is_empty() {
        let release_group = release_group_expression(&request.scope, args);
        clauses.push(format!(
            "{release_group} IN ({})",
            bind_all(&filter.release_groups, args)
        ));
    }
    if !filter.roles.is_empty() {
        let roles = filter
            .roles
            .iter()
            .map(|role| role.as_str().to_string())
            .collect::<Vec<_>>();
        clauses.push(format!("{ROLE} IN ({})", bind_all(&roles, args)));
    }
    if filter.unassigned_only {
        clauses.push(format!(
            "t.facet <> '{}' \
             AND NOT EXISTS (SELECT 1 FROM file_episode_map uf WHERE uf.file_id = mf.id) \
             AND NOT EXISTS (SELECT 1 FROM file_series_movie_link_map ul \
                              WHERE ul.file_id = mf.id)",
            MediaFacet::Movie.as_str()
        ));
    }
    clauses
        .into_iter()
        .map(|clause| format!(" AND {clause}"))
        .collect()
}

/// The statement that reads a window's file ids in page order.
pub(super) fn page_ids_statement(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
) -> (String, Vec<SqlArg>) {
    let postgres = is_postgres(datastore);
    let collation = collation(postgres);
    let direction = direction_sql(request.direction);
    let by_title = request.sort == LibraryMediaFileSortKey::Title;
    let driver = if by_title || request.scope.title_id.is_some() {
        Driver::Titles
    } else {
        Driver::Files
    };
    let mut args = Vec::new();
    let (from, scope) = scoped_source(datastore, &request.scope, driver, by_title, &mut args);
    let filter = filter_sql(datastore, request, &mut args);
    let mut episode_join = String::new();
    let order = match request.sort {
        LibraryMediaFileSortKey::Title => {
            episode_join = format!(
                " LEFT JOIN episodes pe ON pe.id = {}",
                lowest_episode_id_expression(postgres)
            );
            format!(
                "t.catalog_sort_key COLLATE {collation} {direction}, \
                 t.catalog_name_tie_key COLLATE {collation} {direction}, \
                 CASE WHEN t.year IS NULL THEN 1 ELSE 0 END ASC, t.year {direction}, \
                 t.id COLLATE {collation} {direction}, \
                 COALESCE({season}, {UNNUMBERED}) {direction}, \
                 COALESCE({episode}, {UNNUMBERED}) {direction}, \
                 mf.file_path COLLATE {collation} {direction}, mf.id {direction}",
                season = calendar_number(postgres, "pe.season_number"),
                episode = calendar_number(postgres, "pe.episode_number"),
            )
        }
        LibraryMediaFileSortKey::Size => {
            format!("mf.size_bytes {direction}, mf.id {direction}")
        }
        LibraryMediaFileSortKey::Quality => format!(
            "{} {direction}, ({}) COLLATE {collation} {direction}, mf.id {direction}",
            quality_rank_expression("mf"),
            quality_label_expression("mf")
        ),
        LibraryMediaFileSortKey::ReleaseGroup => {
            let release_group = release_group_expression(&request.scope, &mut args);
            format!(
                "LOWER(COALESCE({release_group}, '')) COLLATE {collation} {direction}, \
                 mf.id {direction}"
            )
        }
        LibraryMediaFileSortKey::Added => {
            format!("mf.created_at {direction}, mf.id {direction}")
        }
    };
    args.push(SqlArg::I64(
        i64::try_from(request.limit).unwrap_or(i64::MAX),
    ));
    args.push(SqlArg::I64(
        i64::try_from(request.offset).unwrap_or(i64::MAX),
    ));
    (
        format!(
            "SELECT mf.id AS id {from}{episode_join} WHERE {scope}{filter} \
             ORDER BY {order} LIMIT {{}} OFFSET {{}}"
        ),
        args,
    )
}

/// The statement that counts and sums every file the filter keeps.
pub(super) fn totals_statement(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
) -> (String, Vec<SqlArg>) {
    let mut args = Vec::new();
    let (from, scope) = scoped_source(datastore, &request.scope, Driver::Titles, false, &mut args);
    let filter = filter_sql(datastore, request, &mut args);
    let cast = if is_postgres(datastore) {
        "::BIGINT"
    } else {
        ""
    };
    (
        format!(
            "SELECT COUNT(*) AS file_count, COALESCE(SUM(mf.size_bytes), 0){cast} AS total_size \
             {from} WHERE {scope}{filter}"
        ),
        args,
    )
}

fn rows_statement(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    ids: &[String],
) -> (String, Vec<SqlArg>) {
    let mut args = Vec::new();
    let release_group = release_group_expression(&request.scope, &mut args);
    let tags = if request.projection.quality_profile_names {
        "t.tags"
    } else {
        "NULL"
    };
    let ids = bind_all(ids, &mut args);
    (
        format!(
            "SELECT mf.id AS id, mf.title_id AS title_id, t.name AS title_name, \
                    t.year AS title_year, {tags} AS title_tags, t.library_id AS library_id, \
                    mf.profile_slot AS profile_slot, pe.id AS episode_id, \
                    pe.season_number AS season_number, pe.episode_number AS episode_number, \
                    pe.title AS episode_title, \
                    (SELECT COUNT(*) FROM file_episode_map cf WHERE cf.file_id = mf.id) \
                      AS episode_count, \
                    {ROLE} AS role, mf.file_path AS file_path, mf.size_bytes AS size_bytes, \
                    mf.quality_id AS quality_id, mf.resolution AS resolution, {release_group} AS release_group, \
                    mf.audio_languages AS audio_languages, mf.video_codec AS video_codec, \
                    mf.video_width AS video_width, mf.video_height AS video_height, \
                    mf.video_hdr_format AS video_hdr_format, mf.audio_codec AS audio_codec, \
                    mf.audio_channels AS audio_channels, mf.created_at AS created_at \
               FROM media_files mf \
               JOIN titles t ON t.id = mf.title_id \
               LEFT JOIN episodes pe ON pe.id = {episode} \
              WHERE mf.id IN ({ids})",
            episode = lowest_episode_id_expression(is_postgres(datastore)),
        ),
        args,
    )
}

fn row_from_sql(row: &SqlRow, facet: &MediaFacet) -> AppResult<LibraryMediaFileRow> {
    let video_width = row.opt_i32("video_width")?;
    let video_height = row.opt_i32("video_height")?;
    Ok(LibraryMediaFileRow {
        id: row.text("id")?,
        title_id: row.text("title_id")?,
        title_name: row.text("title_name")?,
        title_year: row.opt_i32("title_year")?,
        title_tags: row
            .opt_json("title_tags")?
            .map(serde_json::from_value)
            .transpose()
            .map_err(repo_err)?
            .unwrap_or_default(),
        library_id: row.text("library_id")?,
        facet: facet.clone(),
        profile_slot: ProfileSlot::from_stored(row.text("profile_slot")?),
        episode_id: row.opt_text("episode_id")?,
        season_number: row.opt_text("season_number")?,
        episode_number: row.opt_text("episode_number")?,
        episode_title: row.opt_text("episode_title")?,
        episode_count: i32::try_from(row.i64("episode_count")?).unwrap_or(i32::MAX),
        role: MediaFileRole::from_label(&row.text("role")?),
        file_path: row.text("file_path")?,
        size_bytes: row.i64("size_bytes")?,
        quality_label: derive_primary_quality_label(
            video_width,
            video_height,
            row.opt_text("quality_id")?.as_deref(),
            row.opt_text("resolution")?.as_deref(),
        ),
        release_group: row.opt_text("release_group")?,
        audio_languages: scryer_application::audio_languages_from_stored(
            row.opt_text("audio_languages")?.as_deref(),
        ),
        video_codec: parse_stored_video_codec(row.opt_text("video_codec")?)?,
        video_width,
        video_height,
        video_hdr_format: row.opt_text("video_hdr_format")?,
        audio_codec: row.opt_text("audio_codec")?,
        audio_channels: row.opt_i32("audio_channels")?,
        quality_profile_name: None,
        created_at: row.timestamp_text("created_at")?,
    })
}

pub(super) async fn page(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
) -> AppResult<LibraryMediaFilePage> {
    if request.scope.library_ids.is_empty() {
        return Ok(LibraryMediaFilePage::default());
    }
    let mut page = LibraryMediaFilePage::default();
    if request.projection.items && request.limit > 0 {
        let (sql, args) = page_ids_statement(datastore, request);
        let ids = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("id"))
            .collect::<AppResult<Vec<_>>>()?;
        if !ids.is_empty() {
            let (sql, args) = rows_statement(datastore, request, &ids);
            let mut rows = HashMap::with_capacity(ids.len());
            for row in SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await? {
                let row = row_from_sql(&row, &request.scope.facet)?;
                rows.insert(row.id.clone(), row);
            }
            // A file removed between the two reads is left out.
            page.items = ids.iter().filter_map(|id| rows.remove(id)).collect();
        }
    }
    if request.projection.totals {
        let (sql, args) = totals_statement(datastore, request);
        if let Some(row) = SqlRuntime::fetch_optional(datastore.read_exec(), &sql, &args).await? {
            page.totals = LibraryMediaFileTotals {
                count: row.i64("file_count")?,
                size_bytes: row.i64("total_size")?,
            };
        }
    }
    Ok(page)
}

pub(super) async fn filter_options(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limit: usize,
) -> AppResult<LibraryMediaFileFilterOptions> {
    if scope.library_ids.is_empty() {
        return Ok(LibraryMediaFileFilterOptions::default());
    }
    let collation = collation(is_postgres(datastore));
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);

    let mut args = Vec::new();
    let (from, scoped) = scoped_source(datastore, scope, Driver::Titles, false, &mut args);
    args.push(SqlArg::I64(limit));
    let label = quality_label_expression("mf");
    let sql = format!(
        "SELECT value FROM ( \
            SELECT {label} AS value, {rank} AS quality_rank {from} WHERE {scoped} \
         ) labelled \
          WHERE value <> '' \
          GROUP BY value, quality_rank \
          ORDER BY quality_rank DESC, value COLLATE {collation} ASC LIMIT {{}}",
        rank = quality_rank_expression("mf")
    );
    let quality_labels = values(datastore, &sql, &args).await?;

    if scope.release_group_library_ids.is_empty() {
        return Ok(LibraryMediaFileFilterOptions {
            quality_labels,
            release_groups: Vec::new(),
        });
    }
    // Only the libraries whose release groups the caller may see.
    let shown = LibraryMediaFileScope {
        library_ids: scope.release_group_library_ids.clone(),
        ..scope.clone()
    };
    let mut args = Vec::new();
    let (from, scoped) = scoped_source(datastore, &shown, Driver::Titles, false, &mut args);
    args.push(SqlArg::I64(limit));
    let sql = format!(
        "SELECT mf.release_group AS value {from} \
          WHERE {scoped} AND TRIM(COALESCE(mf.release_group, '')) <> '' \
          GROUP BY mf.release_group \
          ORDER BY LOWER(mf.release_group) COLLATE {collation} ASC, \
                   mf.release_group COLLATE {collation} ASC LIMIT {{}}"
    );
    Ok(LibraryMediaFileFilterOptions {
        quality_labels,
        release_groups: values(datastore, &sql, &args).await?,
    })
}

async fn values(datastore: &StoreDatastore, sql: &str, args: &[SqlArg]) -> AppResult<Vec<String>> {
    SqlRuntime::fetch_all(datastore.read_exec(), sql, args)
        .await?
        .iter()
        .map(|row| row.text("value"))
        .collect()
}

#[cfg(test)]
#[path = "library_media_file_page_tests.rs"]
mod tests;
