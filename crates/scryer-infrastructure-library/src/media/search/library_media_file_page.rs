//! The media file page: one paged, filtered and ordered read of the files of
//! a library facet or of one title, its totals, and its filter options.
//!
//! A page is two reads: the ids of the window in order, then the columns of
//! those files. The first carries no wide column through a sort. In a large
//! scope it walks an index in the page's order (migrations 0399 and 0401); in
//! a small one it reads the scope and sorts it. A page of a large scope whose
//! filter no index answers walks a bounded part of the order, and reads the
//! files the filter keeps when that does not fill it. A page far into the
//! title order first finds the titles it falls on.

use scryer_application::{
    AppResult, LibraryMediaFileFilter, LibraryMediaFileFilterOptions, LibraryMediaFilePage,
    LibraryMediaFilePageRequest, LibraryMediaFileRow, LibraryMediaFileScope,
    LibraryMediaFileSortKey, LibraryMediaFileTotals, MediaFileRole, SortDirection,
    TitleCatalogTextOperator, derive_primary_quality_label,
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

/// Where one way of reading a page gives over to another.
#[derive(Clone, Copy, Debug)]
struct ReadLimits {
    /// The most files read whole and sorted: of a scope, or of what a filter
    /// keeps of a larger one. Past it a page is read through an index in its
    /// order, which passes over the files of every other scope.
    sorted_files: usize,
    /// The most files of an order walked for a filter no index answers before
    /// the files it keeps are counted.
    walked_files: usize,
    /// The first files of an order looked at for a page a common filter fills at
    /// once, and to tell whether most files are of the scope.
    sampled_files: usize,
    /// The first offset at which it is worth counting a scope's titles, to
    /// tell whether listing them costs less than looking up the title of each
    /// file passed over.
    listed_titles_offset: usize,
    /// The first offset at which a page of the title order is found by its
    /// titles. See `title_window_statement`.
    title_window_offset: usize,
}

impl ReadLimits {
    fn of(datastore: &StoreDatastore) -> Self {
        Self {
            sorted_files: 5_000,
            walked_files: 50_000,
            sampled_files: 500,
            listed_titles_offset: 1_000,
            // SQLite stops the whole read at the page. Finding the titles
            // first walks as many of them, and gains only where the files it
            // counts in an index are many. PostgreSQL reads and sorts the
            // whole scope for a page past the first few.
            title_window_offset: if is_postgres(datastore) { 100 } else { 10_000 },
        }
    }
}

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
/// The text is an index expression of migration 0401 and must stay in step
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

/// Ranks a file's quality label. The text is an index expression of migration
/// 0401 and must stay in step with it.
fn quality_rank_expression(alias: &str) -> String {
    quality_rank_of(&quality_label_expression(alias))
}

/// Ranks a quality label, higher is better; 0 for one outside the known ladder.
fn quality_rank_of(label: &str) -> String {
    format!(
        "CASE UPPER({label}) \
         WHEN '4320P' THEN 9 WHEN '4K' THEN 8 WHEN '2160P' THEN 8 WHEN '1440P' THEN 7 \
         WHEN '1080P' THEN 6 WHEN '1080I' THEN 5 WHEN '720P' THEN 4 WHEN '576P' THEN 3 \
         WHEN '480P' THEN 2 WHEN '360P' THEN 1 ELSE 0 END"
    )
}

/// What the release group order sorts a file by. Over `mf.release_group` it is
/// an index expression of migration 0401 and must stay in step with it.
fn release_group_order_term(release_group: &str, collation: &str) -> String {
    format!("LOWER(COALESCE({release_group}, '')) COLLATE {collation}")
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Driver {
    Titles,
    Files,
    /// The files alone, their titles read once as a list. No column of the
    /// title can be named, and an index that holds the title id answers for a
    /// file without its row.
    FilesOfListedTitles,
}

/// How the ids of a window are read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum PageRead {
    /// The scope's titles, then their files, sorted into the page's order.
    Titles,
    /// The files in the page's order, keeping those of the scope.
    Files,
    /// The same, with the scope's titles read once as a list. Only for a
    /// request that names no column of the title.
    FilesOfListedTitles,
    /// The page's order a part at a time. See `walked_page_ids`.
    Walk,
    /// Only these titles of the title order, the window starting `offset` of
    /// their files in.
    TitleWindow {
        title_ids: Vec<String>,
        offset: usize,
    },
}

/// The clauses that keep the scope's titles.
fn title_clauses(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    walks_title_order: bool,
    args: &mut Vec<SqlArg>,
) -> String {
    // Keeps SQLite off the library indexes when several libraries are read in
    // title order, whose ids would each be a separate walk and leave the
    // titles to be sorted.
    let unindexed = if walks_title_order && !is_postgres(datastore) && scope.library_ids.len() > 1 {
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
    // A library's titles are all of its facet. PostgreSQL does not know that,
    // and would expect as few titles as two unrelated tests keep. Inside a CASE
    // the test is estimated to keep half.
    clauses.push(if is_postgres(datastore) {
        "CASE WHEN t.facet = {} THEN TRUE ELSE FALSE END".to_string()
    } else {
        format!("{unindexed}t.facet = {{}}")
    });
    clauses.join(" AND ")
}

/// The clause that keeps library files, leaving out recycled files and those
/// an upgrade is replacing.
fn live_file_clause(datastore: &StoreDatastore) -> String {
    live_file_clause_of(datastore, "mf")
}

fn live_file_clause_of(datastore: &StoreDatastore, alias: &str) -> String {
    if is_postgres(datastore) {
        // PostgreSQL takes each `POSITION(..) = 0` in the test to keep one file
        // in two hundred, expects next to none in all, and then sorts the whole
        // scope instead of walking an index in the page's order. Inside a CASE
        // the test is estimated to keep half the files. The order indexes of
        // migration 0401 hold only the files this same text keeps, so it must
        // stay in step with them.
        format!(
            "CASE WHEN {} THEN TRUE ELSE FALSE END",
            live_media_file_predicate_for(datastore, alias)
        )
    } else {
        // The few files that are not live are listed from their own index of
        // migration 0401, so no file's row is read for its path. The test must
        // stay in step with that index's.
        format!(
            "{alias}.id NOT IN (SELECT id FROM media_files WHERE NOT {})",
            live_media_file_predicate_for(datastore, "media_files")
        )
    }
}

/// The scope's titles and files joined, and its `WHERE` clauses.
///
/// SQLite keeps no reliable statistics, so its join order is fixed: `CROSS
/// JOIN` reads the left table first.
fn scoped_source(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    driver: Driver,
    walks_title_order: bool,
    args: &mut Vec<SqlArg>,
) -> (String, String) {
    let postgres = is_postgres(datastore);
    let join = if postgres { "JOIN" } else { "CROSS JOIN" };
    let titles = title_clauses(datastore, scope, walks_title_order, args);
    let live = live_file_clause(datastore);
    match driver {
        Driver::Titles => (
            format!("FROM titles t {join} media_files mf ON mf.title_id = t.id"),
            format!("{titles} AND {live}"),
        ),
        Driver::Files => (
            format!("FROM media_files mf {join} titles t ON t.id = mf.title_id"),
            format!("{titles} AND {live}"),
        ),
        // Kept from being read as a join, which would look each title's files
        // up and sort them.
        Driver::FilesOfListedTitles => (
            "FROM media_files mf".to_string(),
            if postgres {
                format!(
                    "(EXISTS (SELECT 1 FROM titles t WHERE t.id = mf.title_id AND {titles})) \
                     IS TRUE AND {live}"
                )
            } else {
                format!("+mf.title_id IN (SELECT t.id FROM titles t WHERE {titles}) AND {live}")
            },
        ),
    }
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
        // A file's name is part of its path, so a path without the text rules
        // its file out before the name is cut from it, which costs far more.
        let path = text_like_test("mf.file_path", contains, search, dialect, args);
        let file = text_like_test(&file_name_expression("mf"), contains, search, dialect, args);
        clauses.push(format!("({title} OR ({path} AND {file}))"));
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
        // Keeps SQLite from starting at every file of the group, whose index
        // serves the filter options, instead of reading in the page's order or
        // from a title's files.
        let unindexed = if postgres { "" } else { "+" };
        clauses.push(format!(
            "{unindexed}{release_group} IN ({})",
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

/// What the filter already asks of the column the page is ordered by, said of
/// the order's own first term, so a read goes straight to those files in the
/// order's index. Led by ` AND `, and empty when it asks nothing of it.
fn order_seek_sql(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    args: &mut Vec<SqlArg>,
) -> String {
    let (term, value, wanted) = match request.sort {
        LibraryMediaFileSortKey::Quality => (
            quality_rank_expression("mf"),
            quality_rank_of("{}"),
            &request.filter.quality_labels,
        ),
        // A group hidden for some files is not what the index holds.
        LibraryMediaFileSortKey::ReleaseGroup if request.scope.shows_every_release_group() => (
            release_group_order_term("mf.release_group", collation(is_postgres(datastore))),
            "LOWER({})".to_string(),
            &request.filter.release_groups,
        ),
        LibraryMediaFileSortKey::ReleaseGroup
        | LibraryMediaFileSortKey::Title
        | LibraryMediaFileSortKey::Size
        | LibraryMediaFileSortKey::Added => return String::new(),
    };
    match wanted.as_slice() {
        [] => String::new(),
        // SQLite sorts what an equality on an indexed expression finds, though
        // it is in order already. A range it reads in order.
        [only] => {
            args.extend([SqlArg::Text(only.clone()), SqlArg::Text(only.clone())]);
            format!(" AND {term} BETWEEN {value} AND {value}")
        }
        several => {
            args.extend(several.iter().cloned().map(SqlArg::Text));
            format!(
                " AND {term} IN ({})",
                vec![value.as_str(); several.len()].join(", ")
            )
        }
    }
}

/// The order of the titles `t` in the title order, without their files.
fn title_order(collation: &str, direction: &str) -> String {
    format!(
        "t.catalog_sort_key COLLATE {collation} {direction}, \
         t.catalog_name_tie_key COLLATE {collation} {direction}, \
         CASE WHEN t.year IS NULL THEN 1 ELSE 0 END ASC, t.year {direction}, \
         t.id COLLATE {collation} {direction}"
    )
}

/// The terms the files of a page are ordered by, the file id last. Not for the
/// title order.
fn file_order_terms(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    args: &mut Vec<SqlArg>,
) -> Vec<String> {
    let collation = collation(is_postgres(datastore));
    let mut terms = match request.sort {
        LibraryMediaFileSortKey::Title => Vec::new(),
        LibraryMediaFileSortKey::Size => vec!["mf.size_bytes".to_string()],
        LibraryMediaFileSortKey::Quality => vec![
            quality_rank_expression("mf"),
            format!("({}) COLLATE {collation}", quality_label_expression("mf")),
        ],
        LibraryMediaFileSortKey::ReleaseGroup => {
            let release_group = release_group_expression(&request.scope, args);
            vec![release_group_order_term(&release_group, collation)]
        }
        LibraryMediaFileSortKey::Added => vec!["mf.created_at".to_string()],
    };
    terms.push("mf.id".to_string());
    terms
}

/// Those terms as an `ORDER BY` list.
fn in_direction(terms: &[String], direction: SortDirection) -> String {
    let direction = direction_sql(direction);
    terms
        .iter()
        .map(|term| format!("{term} {direction}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The statement that reads a window's file ids in page order. Not for
/// `PageRead::Walk`, which reads as `Files` does here.
pub(super) fn page_ids_statement(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    read: &PageRead,
) -> (String, Vec<SqlArg>) {
    let postgres = is_postgres(datastore);
    let collation = collation(postgres);
    let direction = direction_sql(request.direction);
    let by_title = request.sort == LibraryMediaFileSortKey::Title;
    let mut args = Vec::new();
    let (driver, offset, window) = match read {
        PageRead::Titles => (Driver::Titles, request.offset, String::new()),
        PageRead::Files | PageRead::Walk => (Driver::Files, request.offset, String::new()),
        PageRead::FilesOfListedTitles => {
            (Driver::FilesOfListedTitles, request.offset, String::new())
        }
        PageRead::TitleWindow { title_ids, offset } => {
            let ids = bind_all(title_ids, &mut args);
            (Driver::Titles, *offset, format!("t.id IN ({ids}) AND "))
        }
    };
    let (from, scope) = scoped_source(datastore, &request.scope, driver, by_title, &mut args);
    let filter = match driver {
        Driver::Titles => filter_sql(datastore, request, &mut args),
        Driver::Files | Driver::FilesOfListedTitles => {
            let filter = kept_in_order(datastore, filter_sql(datastore, request, &mut args));
            filter + &order_seek_sql(datastore, request, &mut args)
        }
    };
    let mut episode_join = String::new();
    let order = if by_title {
        episode_join = format!(
            " LEFT JOIN episodes pe ON pe.id = {}",
            lowest_episode_id_expression(postgres)
        );
        format!(
            "{titles}, \
             COALESCE({season}, {UNNUMBERED}) {direction}, \
             COALESCE({episode}, {UNNUMBERED}) {direction}, \
             mf.file_path COLLATE {collation} {direction}, mf.id {direction}",
            titles = title_order(collation, direction),
            season = calendar_number(postgres, "pe.season_number"),
            episode = calendar_number(postgres, "pe.episode_number"),
        )
    } else {
        in_direction(
            &file_order_terms(datastore, request, &mut args),
            request.direction,
        )
    };
    args.push(count_arg(request.limit));
    args.push(count_arg(offset));
    (
        format!(
            "SELECT mf.id AS id {from}{episode_join} WHERE {window}{scope}{filter} \
             ORDER BY {order} LIMIT {{}} OFFSET {{}}"
        ),
        args,
    )
}

/// The filter as a read in the page's order asks it. PostgreSQL cannot tell how
/// many files most filters keep, takes them to be next to none, and then reads
/// and sorts the whole scope. Inside a CASE a filter is estimated to keep half.
fn kept_in_order(datastore: &StoreDatastore, filter: String) -> String {
    if filter.is_empty() || !is_postgres(datastore) {
        filter
    } else {
        format!(" AND CASE WHEN TRUE{filter} THEN TRUE ELSE FALSE END")
    }
}

/// A part of the page's order, counted in live files of every scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OrderPart {
    First(usize),
    After(usize),
}

/// Which of a file's rows a walk of an order reads first; the second only when
/// the first is kept. PostgreSQL chooses for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FirstRow {
    Title,
    File,
}

/// The statement that reads the ids of the files a page's filter keeps in one
/// part of its order, in that order: `limit` of them from `offset` on. Only for
/// an order an index holds.
fn order_part_statement(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    part: OrderPart,
    first_row: FirstRow,
    offset: usize,
    limit: usize,
) -> (String, Vec<SqlArg>) {
    let postgres = is_postgres(datastore);
    let mut args = Vec::new();
    let live = live_file_clause(datastore);
    let seek = order_seek_sql(datastore, request, &mut args);
    let terms = file_order_terms(datastore, request, &mut args);
    let order = in_direction(&terms, request.direction);
    let part = match part {
        OrderPart::First(files) => {
            args.push(count_arg(files));
            "LIMIT {}"
        }
        OrderPart::After(files) => {
            args.push(count_arg(files));
            // SQLite has no OFFSET without a LIMIT.
            if postgres {
                "OFFSET {}"
            } else {
                "LIMIT -1 OFFSET {}"
            }
        }
    };
    let titles = title_clauses(datastore, &request.scope, false, &mut args);
    let filter = kept_in_order(datastore, filter_sql(datastore, request, &mut args));
    args.push(count_arg(limit));
    args.push(count_arg(offset));
    let files = format!("FROM media_files mf WHERE {live}{seek} ORDER BY {order} {part}");
    (
        if postgres {
            // The files are in order already, which PostgreSQL sees.
            format!(
                "SELECT mf.id AS id FROM (SELECT mf.* {files}) mf \
                   JOIN titles t ON t.id = mf.title_id \
                  WHERE {titles}{filter} ORDER BY {order} LIMIT {{}} OFFSET {{}}"
            )
        } else {
            // The index alone gives the order. SQLite reads the outer loop of a
            // CROSS JOIN in the order it comes in, and sorts when told to order
            // it, which reads the whole part for any page.
            let title = "CROSS JOIN titles t ON t.id = part.title_id";
            let file = "CROSS JOIN media_files mf ON mf.rowid = part.file_row";
            let rows = match first_row {
                FirstRow::Title => format!("{title} {file}"),
                FirstRow::File => format!("{file} {title}"),
            };
            format!(
                "SELECT mf.id AS id \
                   FROM (SELECT mf.rowid AS file_row, mf.title_id AS title_id {files}) part \
                  {rows} WHERE {titles}{filter} LIMIT {{}} OFFSET {{}}"
            )
        },
        args,
    )
}

/// The statement that reads the files a filter keeps of its scope, at most one
/// more than `most`: how many there are, and with each row an id of the page
/// sorted from them. One row without an id when the page is empty.
fn kept_files_statement(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    most: usize,
) -> (String, Vec<SqlArg>) {
    let mut args = Vec::new();
    let terms = file_order_terms(datastore, request, &mut args);
    let columns = (0..terms.len())
        .map(|column| format!("term_{column}"))
        .collect::<Vec<_>>();
    let selected = terms
        .iter()
        .zip(&columns)
        .map(|(term, column)| format!("{term} AS {column}"))
        .collect::<Vec<_>>()
        .join(", ");
    let (from, scope) = scoped_source(datastore, &request.scope, Driver::Titles, false, &mut args);
    let filter = kept_in_order(datastore, filter_sql(datastore, request, &mut args));
    let order = in_direction(&columns, request.direction);
    args.push(count_arg(most.saturating_add(1)));
    args.push(count_arg(request.limit));
    args.push(count_arg(request.offset));
    (
        format!(
            "WITH kept AS MATERIALIZED ( \
                SELECT mf.id AS id, {selected} {from} WHERE {scope}{filter} LIMIT {{}} \
             ) \
             SELECT counted.files AS files, page.id AS id \
               FROM (SELECT COUNT(*) AS files FROM kept) counted \
               LEFT JOIN (SELECT * FROM kept ORDER BY {order} LIMIT {{}} OFFSET {{}}) page \
                 ON 1 = 1 \
              ORDER BY {order}"
        ),
        args,
    )
}

fn count_arg(count: usize) -> SqlArg {
    SqlArg::I64(i64::try_from(count).unwrap_or(i64::MAX))
}

/// The statement that finds the titles a window of the title order falls on:
/// the first whose files reach past the offset and those after it, each with
/// the files the filter keeps of it, and of it and every title before it. It
/// reads the titles in their order, counts their files in an index, and stops
/// at as many titles as the page has rows.
fn title_window_statement(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
) -> (String, Vec<SqlArg>) {
    let postgres = is_postgres(datastore);
    let mut args = Vec::new();
    let live = live_file_clause(datastore);
    let files_of_title = |args: &mut Vec<SqlArg>| {
        let filter = filter_sql(datastore, request, args);
        format!("(SELECT COUNT(*) FROM media_files mf WHERE mf.title_id = t.id AND {live}{filter})")
    };
    let files = files_of_title(&mut args);
    let counted = files_of_title(&mut args);
    let titles = title_clauses(datastore, &request.scope, true, &mut args);
    let order = title_order(collation(postgres), direction_sql(request.direction));
    let cast = if postgres { "::BIGINT" } else { "" };
    args.push(count_arg(request.offset));
    args.push(count_arg(request.limit));
    (
        format!(
            "SELECT id, files, files_through FROM ( \
                SELECT t.id AS id, t.files_through AS files_through, {files} AS files \
                  FROM ( \
                    SELECT t.id AS id, t.name AS name, t.library_id AS library_id, \
                           t.facet AS facet, \
                           (SUM({counted}) OVER (ORDER BY {order} ROWS UNBOUNDED PRECEDING)){cast} \
                             AS files_through \
                      FROM titles t WHERE {titles} \
                  ) t WHERE t.files_through > {{}} \
             ) reached WHERE files > 0 LIMIT {{}}"
        ),
        args,
    )
}

/// Whether a read finds more rows than `most`, counting no further.
async fn holds_more_than(
    datastore: &StoreDatastore,
    rows: &str,
    mut args: Vec<SqlArg>,
    most: usize,
) -> AppResult<bool> {
    args.push(count_arg(most.saturating_add(1)));
    let sql = format!("SELECT COUNT(*) AS row_count FROM (SELECT 1 {rows} LIMIT {{}}) probed");
    let row = SqlRuntime::fetch_optional(datastore.read_exec(), &sql, &args).await?;
    Ok(match row {
        Some(row) => usize::try_from(row.i64("row_count")?).map_err(repo_err)? > most,
        None => false,
    })
}

/// Whether a scope holds more files than are read whole and sorted. Files that
/// are not live count too, and those of another facet: the titles' index alone
/// tells their library.
async fn scope_is_large(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limits: ReadLimits,
) -> AppResult<bool> {
    let mut args = Vec::new();
    let libraries = bind_all(&scope.library_ids, &mut args);
    let join = if is_postgres(datastore) {
        "JOIN"
    } else {
        "CROSS JOIN"
    };
    let rows = format!(
        "FROM titles t {join} media_files mf ON mf.title_id = t.id \
          WHERE t.library_id IN ({libraries})"
    );
    holds_more_than(datastore, &rows, args, limits.sorted_files).await
}

/// Whether listing the scope's titles costs less than looking up the title of
/// each file a page passes over: whether it passes over at least as many files
/// as the scope has titles.
async fn lists_titles(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    limits: ReadLimits,
) -> AppResult<bool> {
    let names_title = request.filter.search.is_some()
        || request.filter.unassigned_only
        || !request.scope.shows_every_release_group();
    if names_title || request.offset < limits.listed_titles_offset {
        return Ok(false);
    }
    let mut args = Vec::new();
    let titles = title_clauses(datastore, &request.scope, false, &mut args);
    let rows = format!("FROM titles t WHERE {titles}");
    Ok(!holds_more_than(datastore, &rows, args, request.offset).await?)
}

/// Whether an index holds the order of the page. A release group hidden for
/// some files is not what the index holds.
fn order_is_indexed(request: &LibraryMediaFilePageRequest) -> bool {
    match request.sort {
        LibraryMediaFileSortKey::Title => false,
        LibraryMediaFileSortKey::ReleaseGroup => request.scope.shows_every_release_group(),
        LibraryMediaFileSortKey::Size
        | LibraryMediaFileSortKey::Quality
        | LibraryMediaFileSortKey::Added => true,
    }
}

/// Whether the filter asks nothing but what is sought in the page's order.
fn filter_is_sought(request: &LibraryMediaFilePageRequest) -> bool {
    let LibraryMediaFileFilter {
        search,
        season_number,
        quality_labels,
        release_groups,
        roles,
        unassigned_only,
    } = &request.filter;
    let quality_sought = request.sort == LibraryMediaFileSortKey::Quality;
    let group_sought = request.sort == LibraryMediaFileSortKey::ReleaseGroup
        && request.scope.shows_every_release_group();
    search.is_none()
        && season_number.is_none()
        && roles.is_empty()
        && !unassigned_only
        && (quality_labels.is_empty() || quality_sought)
        && (release_groups.is_empty() || group_sought)
}

/// The titles a window of the title order falls on; `None` when it starts past
/// the last file.
async fn title_window(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
) -> AppResult<Option<PageRead>> {
    let (sql, args) = title_window_statement(datastore, request);
    let end = request.offset.saturating_add(request.limit);
    let mut title_ids = Vec::new();
    let mut offset = 0;
    for row in SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await? {
        let before = row.i64("files_through")? - row.i64("files")?;
        let before = usize::try_from(before).map_err(repo_err)?;
        if before >= end {
            break;
        }
        if title_ids.is_empty() {
            offset = request.offset.saturating_sub(before);
        }
        title_ids.push(row.text("id")?);
    }
    Ok((!title_ids.is_empty()).then_some(PageRead::TitleWindow { title_ids, offset }))
}

/// How a page is read; `None` when it starts past the last file.
async fn page_read(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    limits: ReadLimits,
) -> AppResult<Option<PageRead>> {
    if request.scope.title_id.is_some() {
        return Ok(Some(PageRead::Titles));
    }
    if request.sort == LibraryMediaFileSortKey::Title {
        if request.offset < limits.title_window_offset {
            return Ok(Some(PageRead::Titles));
        }
        return title_window(datastore, request).await;
    }
    // Every file of a movie library is its movie's.
    if request.filter.unassigned_only && request.scope.facet == MediaFacet::Movie {
        return Ok(None);
    }
    // PostgreSQL picks which table such a page starts from by itself.
    if is_postgres(datastore)
        && request.filter == LibraryMediaFileFilter::default()
        && request.offset < limits.listed_titles_offset
    {
        return Ok(Some(PageRead::Files));
    }
    Ok(Some(
        if !scope_is_large(datastore, &request.scope, limits).await? {
            PageRead::Titles
        } else if !filter_is_sought(request)
            && order_is_indexed(request)
            && request.offset < limits.sorted_files
        {
            PageRead::Walk
        } else if lists_titles(datastore, request, limits).await? {
            PageRead::FilesOfListedTitles
        } else {
            PageRead::Files
        },
    ))
}

async fn ids(datastore: &StoreDatastore, sql: &str, args: &[SqlArg]) -> AppResult<Vec<String>> {
    SqlRuntime::fetch_all(datastore.read_exec(), sql, args)
        .await?
        .iter()
        .map(|row| row.text("id"))
        .collect()
}

/// The ids of the files a page's filter keeps in one part of its order.
async fn order_part(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    part: OrderPart,
    first_row: FirstRow,
    offset: usize,
    limit: usize,
) -> AppResult<Vec<String>> {
    let (sql, args) = order_part_statement(datastore, request, part, first_row, offset, limit);
    ids(datastore, &sql, &args).await
}

/// Which row a filtered walk reads first. Where most files are of the scope,
/// a lookup of the title rules few out, and the filter on the file more.
async fn first_row(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    limits: ReadLimits,
) -> AppResult<FirstRow> {
    if is_postgres(datastore) {
        return Ok(FirstRow::Title);
    }
    let unfiltered = LibraryMediaFilePageRequest {
        filter: LibraryMediaFileFilter::default(),
        ..request.clone()
    };
    let part = OrderPart::First(limits.sampled_files);
    let sampled = limits.sampled_files;
    let of_scope = order_part(datastore, &unfiltered, part, FirstRow::Title, 0, sampled).await?;
    Ok(if of_scope.len() > sampled / 2 {
        FirstRow::File
    } else {
        FirstRow::Title
    })
}

/// The ids of a page whose filter no index answers.
///
/// It may keep files far into the order, or none. So a first part of the order
/// is walked, and is the page when it fills it. When it does not, but fills
/// half, the rest of the order is walked too. Otherwise the files the filter
/// keeps are read and sorted when they are few, and the rest of the order
/// walked when they are many. A page that starts past the few there may be is
/// not read this way at all.
///
/// The quality order is walked whole. Its files lie together by label, so where
/// a part of it ends says little of what follows, and an unfilled part with the
/// files counted after it took longer than the walk.
async fn walked_page_ids(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    limits: ReadLimits,
) -> AppResult<Vec<String>> {
    let first_row = first_row(datastore, request, limits).await?;
    let part = async |part, offset, limit| {
        order_part(datastore, request, part, first_row, offset, limit).await
    };
    if request.sort == LibraryMediaFileSortKey::Quality {
        return part(OrderPart::After(0), request.offset, request.limit).await;
    }
    let end = request.offset.saturating_add(request.limit);
    let mut found = part(OrderPart::First(limits.walked_files), 0, end).await?;
    if found.len() < end / 2 {
        let (sql, args) = kept_files_statement(datastore, request, limits.sorted_files);
        let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?;
        let kept = match rows.first() {
            Some(row) => usize::try_from(row.i64("files")?).map_err(repo_err)?,
            None => 0,
        };
        if kept <= limits.sorted_files {
            return rows
                .iter()
                .filter_map(|row| row.opt_text("id").transpose())
                .collect();
        }
    }
    let before = found.len();
    found.drain(..request.offset.min(before));
    if before < end {
        let rest = OrderPart::After(limits.walked_files);
        let offset = request.offset.saturating_sub(before);
        found.extend(part(rest, offset, request.limit - found.len()).await?);
    }
    Ok(found)
}

/// The ids of a page's files, in its order.
async fn page_ids(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    limits: ReadLimits,
) -> AppResult<Vec<String>> {
    // A page near the start of an order may be filled before the scope's files
    // could be counted. For PostgreSQL `page_read` alone chooses.
    if !is_postgres(datastore)
        && request.scope.title_id.is_none()
        && order_is_indexed(request)
        && request.offset <= limits.listed_titles_offset
    {
        let part = OrderPart::First(if filter_is_sought(request) {
            limits.sorted_files
        } else {
            limits.sampled_files
        });
        let (offset, limit) = (request.offset, request.limit);
        let found = order_part(datastore, request, part, FirstRow::Title, offset, limit).await?;
        if found.len() == limit {
            return Ok(found);
        }
    }
    match page_read(datastore, request, limits).await? {
        None => Ok(Vec::new()),
        Some(PageRead::Walk) => walked_page_ids(datastore, request, limits).await,
        Some(
            read @ (PageRead::Titles
            | PageRead::Files
            | PageRead::FilesOfListedTitles
            | PageRead::TitleWindow { .. }),
        ) => {
            let (sql, args) = page_ids_statement(datastore, request, &read);
            ids(datastore, &sql, &args).await
        }
    }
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
    page_within(datastore, request, ReadLimits::of(datastore)).await
}

async fn page_within(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    limits: ReadLimits,
) -> AppResult<LibraryMediaFilePage> {
    if request.scope.library_ids.is_empty() {
        return Ok(LibraryMediaFilePage::default());
    }
    let mut page = LibraryMediaFilePage::default();
    if request.projection.items && request.limit > 0 {
        let ids = page_ids(datastore, request, limits).await?;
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

/// The statement that reads the quality labels of a scope from its files.
fn quality_label_scan_statement(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limit: usize,
) -> (String, Vec<SqlArg>) {
    let mut args = Vec::new();
    let (from, scoped) = scoped_source(datastore, scope, Driver::Titles, false, &mut args);
    args.push(count_arg(limit));
    (
        format!(
            "SELECT value FROM ( \
                SELECT {label} AS value, {rank} AS quality_rank {from} WHERE {scoped} \
             ) labelled \
              WHERE value <> '' \
              GROUP BY value, quality_rank \
              ORDER BY quality_rank DESC, value COLLATE {collation} ASC LIMIT {{}}",
            label = quality_label_expression("mf"),
            rank = quality_rank_expression("mf"),
            collation = collation(is_postgres(datastore)),
        ),
        args,
    )
}

/// The statement that reads the same labels by stepping through the
/// quality order's index from one label to the next, keeping those a file in
/// scope has. Each step carries the id of a file with that label.
fn quality_label_walk_statement(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limit: usize,
) -> (String, Vec<SqlArg>) {
    let mut args = Vec::new();
    let (from, scoped) = scoped_source(
        datastore,
        scope,
        Driver::FilesOfListedTitles,
        false,
        &mut args,
    );
    args.push(count_arg(limit));
    let collation = collation(is_postgres(datastore));
    let label = |alias| format!("({}) COLLATE {collation}", quality_label_expression(alias));
    let live = live_file_clause_of(datastore, "nf");
    let join = if is_postgres(datastore) {
        "JOIN"
    } else {
        "CROSS JOIN"
    };
    (
        format!(
            "WITH RECURSIVE walk(id) AS ( \
                SELECT (SELECT nf.id FROM media_files nf WHERE {live} \
                         ORDER BY {next_rank} DESC, {next_label} DESC LIMIT 1) \
                UNION ALL \
                SELECT COALESCE( \
                    (SELECT nf.id FROM media_files nf \
                      WHERE {live} AND {next_rank} = {rank} AND {next_label} < {label} \
                      ORDER BY {next_label} DESC LIMIT 1), \
                    (SELECT nf.id FROM media_files nf WHERE {live} AND {next_rank} < {rank} \
                      ORDER BY {next_rank} DESC, {next_label} DESC LIMIT 1)) \
                  FROM walk {join} media_files mf ON mf.id = walk.id \
             ), known AS MATERIALIZED ( \
                SELECT {rank} AS quality_rank, {label} AS value \
                  FROM walk {join} media_files mf ON mf.id = walk.id \
             ) \
             SELECT value FROM known \
              WHERE value <> '' \
                AND EXISTS (SELECT 1 {from} \
                             WHERE {rank} = known.quality_rank AND {label} = known.value \
                               AND {scoped}) \
              ORDER BY quality_rank DESC, value COLLATE {collation} ASC LIMIT {{}}",
            next_rank = quality_rank_expression("nf"),
            next_label = label("nf"),
            rank = quality_rank_expression("mf"),
            label = label("mf"),
        ),
        args,
    )
}

/// The statement that reads the release groups of a scope from its files.
fn release_group_scan_statement(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limit: usize,
) -> (String, Vec<SqlArg>) {
    let collation = collation(is_postgres(datastore));
    let mut args = Vec::new();
    let (from, scoped) = scoped_source(datastore, scope, Driver::Titles, false, &mut args);
    args.push(count_arg(limit));
    (
        format!(
            "SELECT mf.release_group AS value {from} \
              WHERE {scoped} AND TRIM(COALESCE(mf.release_group, '')) <> '' \
              GROUP BY mf.release_group \
              ORDER BY LOWER(mf.release_group) COLLATE {collation} ASC, \
                       mf.release_group COLLATE {collation} ASC LIMIT {{}}"
        ),
        args,
    )
}

/// The statement that reads the same release groups by stepping through their
/// index of migration 0401 from one to the next, keeping those a file in scope
/// has.
fn release_group_walk_statement(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limit: usize,
) -> (String, Vec<SqlArg>) {
    let mut args = Vec::new();
    let driver = Driver::FilesOfListedTitles;
    let (from, scoped) = scoped_source(datastore, scope, driver, false, &mut args);
    args.push(count_arg(limit));
    let live = live_file_clause_of(datastore, "nf");
    let collation = collation(is_postgres(datastore));
    (
        format!(
            "WITH RECURSIVE walk(value) AS ( \
                SELECT (SELECT MIN(nf.release_group) FROM media_files nf WHERE {live}) \
                UNION ALL \
                SELECT (SELECT MIN(nf.release_group) FROM media_files nf \
                         WHERE {live} AND nf.release_group > walk.value) \
                  FROM walk WHERE walk.value IS NOT NULL \
             ) \
             SELECT value FROM walk \
              WHERE TRIM(COALESCE(value, '')) <> '' \
                AND EXISTS (SELECT 1 {from} WHERE mf.release_group = walk.value AND {scoped}) \
              ORDER BY LOWER(value) COLLATE {collation} ASC, value COLLATE {collation} ASC \
              LIMIT {{}}"
        ),
        args,
    )
}

pub(super) async fn filter_options(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limit: usize,
) -> AppResult<LibraryMediaFileFilterOptions> {
    filter_options_within(datastore, scope, limit, ReadLimits::of(datastore)).await
}

async fn filter_options_within(
    datastore: &StoreDatastore,
    scope: &LibraryMediaFileScope,
    limit: usize,
    limits: ReadLimits,
) -> AppResult<LibraryMediaFileFilterOptions> {
    if scope.library_ids.is_empty() {
        return Ok(LibraryMediaFileFilterOptions::default());
    }
    let walks = scope.title_id.is_none() && scope_is_large(datastore, scope, limits).await?;
    let (sql, args) = if walks {
        quality_label_walk_statement(datastore, scope, limit)
    } else {
        quality_label_scan_statement(datastore, scope, limit)
    };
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
    let (sql, args) = if walks {
        release_group_walk_statement(datastore, &shown, limit)
    } else {
        release_group_scan_statement(datastore, &shown, limit)
    };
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
