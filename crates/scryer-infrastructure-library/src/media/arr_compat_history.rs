//! History reads of the Sonarr/Radarr compatibility API.
//!
//! A page is one statement: one branch per event type and shape, each read
//! newest first and cut to the rows the page can reach, merged and paged in
//! SQL. A read filtered by download, episode or movie also runs one statement
//! of per-branch counts for its exact total; those rows are few. An
//! unfiltered read is never counted: its page statement fetches one row more
//! than the page, and its total is the offset plus the rows returned, plus
//! one when that extra row exists. The total is exact on the last page and
//! otherwise one past what has been reached, so a client that pages until a
//! short page and one that pages until it has read `totalRecords` rows both
//! stop at the end. An unfiltered page past the end reports a total of 0:
//! without a count nothing truthful is known about the rows before it.
//!
//! Every branch seeks or walks an index:
//!
//! - by `downloadId`: grabs and failures through
//!   `idx_download_submissions_client_item_id`; imports through that index to
//!   the submission, then `idx_download_import_artifacts_canonical_download`;
//! - by episode: grabs and failures of one episode through
//!   `idx_download_submissions_episode_submitted_at` (a single-episode grab
//!   records its episode on the submission), and of several episodes through
//!   `idx_download_submission_episode_links_episode_download`; imports
//!   through `idx_download_import_artifacts_episode`;
//! - by movie: grabs and failures through
//!   `idx_download_submissions_title_request_signature`, imports through
//!   `idx_download_import_artifacts_title`;
//! - with no filter: grabs walk `idx_download_submissions_submitted_at`,
//!   failures `idx_download_submissions_tracked_state_at`, and imports
//!   `idx_download_import_artifacts_retention`, newest first.
//!
//! The filtered shapes sort the rows of one download, episode, series or
//! movie after the seek; those are few. The library and facet scope is
//! checked per row through the titles primary key, and every other join is
//! by primary key.
//!
//! The grab behind one record, read when a record is marked failed, is one
//! statement by primary keys only: the submission or import artifact, its
//! title, the import's submission, its download and its title.

use scryer_application::arr_compat::{
    ArrHistoryEvent, ArrHistoryGrab, ArrHistoryGrabRecord, ArrHistoryQuery, ArrHistoryRow,
    ArrHistoryRows, ArrHistoryTitleRef, ArrIdKind,
};
use scryer_application::{AppError, AppResult};
use scryer_domain::MediaFacet;

use crate::queries::sql_runtime::{SqlArg, SqlRow, SqlRuntime, StoreDatastore};

/// The columns every branch emits, in order.
const COLUMNS: &str = "event_kind, source_id, download_id, episode_id, title_id, source_title,
    event_at, file_id, download_folder, dropped_path, imported_path";

/// The database a statement is written for. The statements differ only in
/// how an import's download folder is read from its JSON payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HistoryDialect {
    Sqlite,
    Postgres,
}

impl HistoryDialect {
    pub(crate) fn of(datastore: &StoreDatastore) -> Self {
        match datastore {
            StoreDatastore::Sqlite { .. } => Self::Sqlite,
            StoreDatastore::Postgres { .. } => Self::Postgres,
        }
    }

    /// The folder the download client reported for the import of the
    /// artifact aliased `a`, read by the imports primary key. It is a
    /// subquery of the select, so the counts never read imports.
    fn download_folder(self) -> &'static str {
        match self {
            Self::Sqlite => {
                "(SELECT json_extract(i.payload_json, '$.completed.dest_dir')
                    FROM imports i WHERE i.id = a.import_id)"
            }
            Self::Postgres => {
                "(SELECT i.payload_json #>> '{completed,dest_dir}'
                    FROM imports i WHERE i.id = a.import_id)"
            }
        }
    }
}

/// One branch of the page: a select without its order, and its binds.
struct Branch {
    from_where: String,
    select: String,
    args: Vec<SqlArg>,
}

/// How a grab or failure branch finds the submissions of one episode.
#[derive(Clone, Copy)]
enum EpisodeShape {
    /// A grab of one episode records it on the submission.
    Single,
    /// A grab of several episodes records them in the episode links.
    Several,
}

fn placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

fn texts(values: &[String]) -> impl Iterator<Item = SqlArg> + '_ {
    values.iter().cloned().map(SqlArg::Text)
}

/// The scope check on the title aliased `t`, with its binds appended.
///
/// It is a check on each row the branch's own index finds, never a seek: a
/// library holds every title it serves, so reading history through the
/// titles of a library would walk all of that library's history. The `|| ''`
/// keeps the planner from seeking titles by library or facet.
fn scope_clause(query: &ArrHistoryQuery, args: &mut Vec<SqlArg>) -> String {
    args.extend(texts(&query.library_ids));
    args.extend(texts(&query.facets));
    format!(
        "t.library_id || '' IN ({}) AND t.facet || '' IN ({})",
        placeholders(query.library_ids.len()),
        placeholders(query.facets.len())
    )
}

/// A grab (`failed` false) or failure branch.
fn submission_branch(
    query: &ArrHistoryQuery,
    failed: bool,
    episode_shape: Option<EpisodeShape>,
) -> Branch {
    let mut args = Vec::new();
    // The origin is a check on each submission found, never where the read
    // starts: every grab has a download row, so walking downloads would walk
    // them all.
    let mut clauses = vec![
        "EXISTS (SELECT 1 FROM downloads d
                  WHERE d.id = s.id AND d.origin = 'scryer_submission')"
            .to_owned(),
        "s.download_client_item_id IS NOT NULL".to_owned(),
    ];
    if failed {
        // `|| ''` keeps SQLite on the date index; on the state alone it
        // would read every submission and sort them.
        clauses.push("s.tracked_state || '' = 'failed'".to_owned());
        clauses.push("s.tracked_state_at IS NOT NULL".to_owned());
    }
    clauses.push(scope_clause(query, &mut args));
    if let Some(download_id) = &query.filter.download_id {
        clauses.push("s.download_client_item_id = {}".to_owned());
        args.push(SqlArg::Text(download_id.clone()));
    }
    if let (Some(episode), Some(shape)) = (&query.filter.episode, episode_shape) {
        match shape {
            EpisodeShape::Single => {
                clauses.push("s.episode_id = {}".to_owned());
                args.push(SqlArg::Text(episode.episode_id.clone()));
            }
            EpisodeShape::Several => {
                // A submission the single branch already found is left out,
                // so one that has the episode both on itself and in a link
                // is read once.
                clauses.push(
                    "s.id IN (SELECT l.download_id FROM download_submission_episode_links l
                               WHERE l.episode_id = {})
                     AND (s.episode_id IS NULL OR s.episode_id <> {})"
                        .to_owned(),
                );
                args.push(SqlArg::Text(episode.episode_id.clone()));
                args.push(SqlArg::Text(episode.episode_id.clone()));
            }
        }
    }
    if let Some(title_ids) = &query.filter.title_ids {
        clauses.push(format!("s.title_id IN ({})", placeholders(title_ids.len())));
        args.extend(texts(title_ids));
    }
    let (kind, date) = if failed {
        ("failed", "s.tracked_state_at")
    } else {
        ("grab", "s.submitted_at")
    };
    Branch {
        from_where: format!(
            "FROM download_submissions s
             JOIN titles t ON t.id = s.title_id
            WHERE {}",
            clauses.join(" AND ")
        ),
        select: format!(
            "SELECT '{kind}' AS event_kind, s.id AS source_id,
                    s.download_client_item_id AS download_id, s.episode_id AS episode_id,
                    s.title_id AS title_id, s.source_title AS source_title,
                    {date} AS event_at, CAST(NULL AS TEXT) AS file_id,
                    CAST(NULL AS TEXT) AS download_folder,
                    CAST(NULL AS TEXT) AS dropped_path, CAST(NULL AS TEXT) AS imported_path"
        ),
        args,
    }
}

fn import_branch(query: &ArrHistoryQuery, dialect: HistoryDialect) -> Branch {
    let mut args = Vec::new();
    // `|| ''`: as for failures, a check on each artifact found, so SQLite
    // keeps to the branch's own index.
    let mut clauses = vec!["a.result || '' = 'imported'".to_owned()];
    clauses.push(scope_clause(query, &mut args));
    if let Some(download_id) = &query.filter.download_id {
        // Only downloads Scryer submitted are found by the client's job id.
        clauses.push(
            "a.canonical_download_id IN (
                 SELECT s2.id FROM download_submissions s2
                   JOIN downloads d2 ON d2.id = s2.id
                  WHERE s2.download_client_item_id = {}
                    AND d2.origin = 'scryer_submission')"
                .to_owned(),
        );
        args.push(SqlArg::Text(download_id.clone()));
    }
    if let Some(episode) = &query.filter.episode {
        clauses.push("a.episode_id = {}".to_owned());
        args.push(SqlArg::Text(episode.episode_id.clone()));
    }
    if let Some(title_ids) = &query.filter.title_ids {
        clauses.push(format!("a.title_id IN ({})", placeholders(title_ids.len())));
        args.extend(texts(title_ids));
    }
    Branch {
        from_where: format!(
            "FROM download_import_artifacts a
             JOIN titles t ON t.id = a.title_id
             LEFT JOIN download_submissions s ON s.id = a.canonical_download_id
             LEFT JOIN media_files mf ON mf.id = a.imported_media_file_id
            WHERE {}",
            clauses.join(" AND ")
        ),
        // `importedPath` is the file's current path, which a rename or move
        // after the import changes. The dropped path is the file's path
        // inside the folder the client reported, joined after the read.
        select: format!(
            "SELECT 'import' AS event_kind, a.id AS source_id,
                    a.source_ref AS download_id, a.episode_id AS episode_id,
                    a.title_id AS title_id,
                    COALESCE(s.source_title, a.normalized_file_name) AS source_title,
                    a.created_at AS event_at, a.imported_media_file_id AS file_id,
                    {} AS download_folder,
                    a.relative_path AS dropped_path, mf.file_path AS imported_path",
            dialect.download_folder()
        ),
        args,
    }
}

fn branches(query: &ArrHistoryQuery, dialect: HistoryDialect) -> Vec<Branch> {
    let mut branches = Vec::new();
    for event in &query.events {
        match event {
            ArrHistoryEvent::Grabbed | ArrHistoryEvent::DownloadFailed => {
                let failed = *event == ArrHistoryEvent::DownloadFailed;
                if query.filter.episode.is_some() {
                    for shape in [EpisodeShape::Single, EpisodeShape::Several] {
                        branches.push(submission_branch(query, failed, Some(shape)));
                    }
                } else {
                    branches.push(submission_branch(query, failed, None));
                }
            }
            ArrHistoryEvent::DownloadFolderImported => branches.push(import_branch(query, dialect)),
        }
    }
    branches
}

/// The statements one history read runs, with their binds.
pub(crate) struct HistoryStatements {
    /// The exact count; `None` for an unfiltered read, which is not counted.
    pub(crate) total: Option<(String, Vec<SqlArg>)>,
    pub(crate) page: (String, Vec<SqlArg>),
    /// The rows the page statement may return: the page, plus one for an
    /// unfiltered read to tell whether more follow. Tests read it to pin
    /// the page size the statement was built with.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fetch: i64,
}

pub(crate) fn history_statements(
    query: &ArrHistoryQuery,
    dialect: HistoryDialect,
) -> HistoryStatements {
    if query.filter.is_unfiltered() {
        let fetch = query.limit.saturating_add(1);
        HistoryStatements {
            total: None,
            page: page_statement(query, dialect, fetch),
            fetch,
        }
    } else {
        HistoryStatements {
            total: Some(total_statement(query, dialect)),
            page: page_statement(query, dialect, query.limit),
            fetch: query.limit,
        }
    }
}

/// The page statement and its binds, returning at most `fetch` rows from the
/// query's offset.
fn page_statement(
    query: &ArrHistoryQuery,
    dialect: HistoryDialect,
    fetch: i64,
) -> (String, Vec<SqlArg>) {
    let reach = query.offset.saturating_add(fetch);
    let mut args = Vec::new();
    let mut parts = Vec::new();
    for (index, branch) in branches(query, dialect).into_iter().enumerate() {
        parts.push(format!(
            "SELECT * FROM ({} {} ORDER BY event_at DESC, source_id DESC LIMIT {{}}) b{index}",
            branch.select, branch.from_where
        ));
        args.extend(branch.args);
        args.push(SqlArg::I64(reach));
    }
    args.push(SqlArg::I64(fetch));
    args.push(SqlArg::I64(query.offset));
    (
        format!(
            "SELECT {COLUMNS} FROM ({}) h
              ORDER BY event_at DESC, event_kind DESC, source_id DESC
              LIMIT {{}} OFFSET {{}}",
            parts.join(" UNION ALL ")
        ),
        args,
    )
}

/// The total statement and its binds.
fn total_statement(query: &ArrHistoryQuery, dialect: HistoryDialect) -> (String, Vec<SqlArg>) {
    let mut args = Vec::new();
    let counts: Vec<String> = branches(query, dialect)
        .into_iter()
        .map(|branch| {
            args.extend(branch.args);
            format!("(SELECT COUNT(*) {})", branch.from_where)
        })
        .collect();
    (format!("SELECT {} AS total", counts.join(" + ")), args)
}

fn event_of(kind: &str) -> AppResult<ArrHistoryEvent> {
    match kind {
        "grab" => Ok(ArrHistoryEvent::Grabbed),
        "failed" => Ok(ArrHistoryEvent::DownloadFailed),
        "import" => Ok(ArrHistoryEvent::DownloadFolderImported),
        other => Err(scryer_application::AppError::Repository(format!(
            "unknown Arr history row kind {other}"
        ))),
    }
}

fn history_row(row: &SqlRow) -> AppResult<ArrHistoryRow> {
    Ok(ArrHistoryRow {
        event: event_of(&row.text("event_kind")?)?,
        source_id: row.text("source_id")?,
        download_id: row.opt_text("download_id")?,
        episode_id: row.opt_text("episode_id")?,
        title_id: row.text("title_id")?,
        source_title: row.opt_text("source_title")?,
        date: row.timestamp_text("event_at")?,
        file_id: row.opt_text("file_id")?,
        download_folder: row.opt_text("download_folder")?,
        dropped_path: row.opt_text("dropped_path")?,
        imported_path: row.opt_text("imported_path")?,
    })
}

pub(crate) async fn history_page(
    datastore: &StoreDatastore,
    query: &ArrHistoryQuery,
) -> AppResult<ArrHistoryRows> {
    if query.events.is_empty() || query.library_ids.is_empty() || query.facets.is_empty() {
        return Ok(ArrHistoryRows::default());
    }
    let statements = history_statements(query, HistoryDialect::of(datastore));
    let counted = match &statements.total {
        Some((total_sql, total_args)) => {
            let total = SqlRuntime::fetch_optional(datastore.read_exec(), total_sql, total_args)
                .await?
                .map(|row| row.i64("total"))
                .transpose()?
                .unwrap_or_default();
            if total == 0 || query.offset >= total {
                return Ok(ArrHistoryRows {
                    total,
                    rows: Vec::new(),
                });
            }
            Some(total)
        }
        None => None,
    };
    let (page_sql, page_args) = &statements.page;
    let mut rows = SqlRuntime::fetch_all(datastore.read_exec(), page_sql, page_args)
        .await?
        .iter()
        .map(history_row)
        .collect::<AppResult<Vec<_>>>()?;
    let total = match counted {
        Some(total) => total,
        None => uncounted_total(query, &mut rows),
    };
    Ok(ArrHistoryRows { total, rows })
}

/// The total of an unfiltered read from its page fetched one row long: the
/// extra row, if any, is dropped and counted as one more. A page past the end
/// reports 0.
fn uncounted_total(query: &ArrHistoryQuery, rows: &mut Vec<ArrHistoryRow>) -> i64 {
    if rows.is_empty() {
        return 0;
    }
    let more = usize::try_from(query.limit).is_ok_and(|limit| rows.len() > limit);
    if more {
        rows.truncate(usize::try_from(query.limit).unwrap_or(rows.len()));
    }
    let returned = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    query
        .offset
        .saturating_add(returned)
        .saturating_add(i64::from(more))
}

/// The grab of a grab or failed-download record: its own submission. The grab
/// columns are null unless Scryer submitted it to a client, as the history
/// grab branch requires.
const GRAB_OF_SUBMISSION_SQL: &str = "SELECT t.id AS title_id, t.library_id AS library_id,
        t.facet AS facet,
        CASE WHEN d.origin = 'scryer_submission' AND s.download_client_item_id IS NOT NULL
             THEN s.id END AS grab_id,
        t.id AS grab_title_id, t.library_id AS grab_library_id, t.facet AS grab_facet,
        s.source_title AS source_title, s.source_provider_id AS indexer_id,
        s.info_hash AS info_hash
   FROM download_submissions s
   JOIN titles t ON t.id = s.title_id
   LEFT JOIN downloads d ON d.id = s.id
  WHERE s.id = {}";

/// The grab of an import record: the submission of the download it was
/// imported from, under the same conditions.
const GRAB_OF_IMPORT_SQL: &str = "SELECT t.id AS title_id, t.library_id AS library_id,
        t.facet AS facet,
        CASE WHEN d.origin = 'scryer_submission' AND s.download_client_item_id IS NOT NULL
                  AND gt.id IS NOT NULL
             THEN s.id END AS grab_id,
        gt.id AS grab_title_id, gt.library_id AS grab_library_id, gt.facet AS grab_facet,
        s.source_title AS source_title, s.source_provider_id AS indexer_id,
        s.info_hash AS info_hash
   FROM download_import_artifacts a
   JOIN titles t ON t.id = a.title_id
   LEFT JOIN download_submissions s ON s.id = a.canonical_download_id
   LEFT JOIN downloads d ON d.id = s.id
   LEFT JOIN titles gt ON gt.id = s.title_id
  WHERE a.id = {}";

/// The history record of `kind` keyed `scryer_id` and the grab of its
/// download, in one statement: the record by its primary key, and every join
/// by primary key.
pub(crate) async fn history_grab(
    datastore: &StoreDatastore,
    kind: ArrIdKind,
    scryer_id: &str,
) -> AppResult<Option<ArrHistoryGrabRecord>> {
    let sql = match kind {
        ArrIdKind::HistoryGrab | ArrIdKind::HistoryFailed => GRAB_OF_SUBMISSION_SQL,
        ArrIdKind::HistoryImport => GRAB_OF_IMPORT_SQL,
        _ => return Ok(None),
    };
    let Some(row) = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        sql,
        &[SqlArg::Text(scryer_id.to_owned())],
    )
    .await?
    else {
        return Ok(None);
    };
    let grab = match row.opt_text("grab_id")? {
        None => None,
        Some(_) => Some(ArrHistoryGrab {
            title: ArrHistoryTitleRef {
                title_id: row.text("grab_title_id")?,
                library_id: row.text("grab_library_id")?,
                facet: title_facet(&row, "grab_facet")?,
            },
            source_title: row.opt_text("source_title")?,
            indexer_id: row.opt_text("indexer_id")?,
            info_hash: row.opt_text("info_hash")?,
        }),
    };
    Ok(Some(ArrHistoryGrabRecord {
        title: ArrHistoryTitleRef {
            title_id: row.text("title_id")?,
            library_id: row.text("library_id")?,
            facet: title_facet(&row, "facet")?,
        },
        grab,
    }))
}

/// A title's stored facet, refused when it is none Scryer writes.
fn title_facet(row: &SqlRow, column: &str) -> AppResult<MediaFacet> {
    let stored = row.text(column)?;
    MediaFacet::parse(&stored)
        .ok_or_else(|| AppError::Repository(format!("unknown title facet {stored:?}")))
}
