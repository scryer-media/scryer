//! The titles of a disc import, and the import record of a disc read from a
//! worker's drive. A disc folder download has one title; a read disc has one
//! per title the operator chose. Each is read by its import, in key order.

use scryer_application::{AppError, AppResult};
use scryer_domain::{
    DiscImportTitle, DiscImportTitleChange, DiscImportTitleCount, DiscImportTitleState,
    ImportStatus, ImportType, MAX_OPTICAL_SELECTED_TITLES, OpticalAnswersGiven,
    OpticalExistingFiles,
};

use super::core::import_request_insert_sql;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

const COLUMNS: &str = "import_id, disc_title_id, episode_ids_json, job_id, state, reason_code,
    reason_facts_json, unreadable_accepted, result_json, created_at, updated_at";

fn list_sql() -> String {
    format!(
        "SELECT {COLUMNS} FROM disc_import_titles WHERE import_id = {{}}
         ORDER BY disc_title_id LIMIT {}",
        MAX_OPTICAL_SELECTED_TITLES + 1
    )
}

const INSERT: &str = "INSERT INTO disc_import_titles
    (import_id, disc_title_id, episode_ids_json, job_id, state, reason_code, reason_facts_json,
     unreadable_accepted, result_json, created_at, updated_at)
    VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
    ON CONFLICT (import_id, disc_title_id) DO NOTHING";

/// A title that runs or was placed: a selection is then no longer replaced.
const STARTED: &str = "SELECT disc_title_id FROM disc_import_titles
    WHERE import_id = {} AND state IN ('running', 'placed') LIMIT 1";

const CLEAR: &str = "DELETE FROM disc_import_titles WHERE import_id = {}";

const CONFIRM: &str = "UPDATE optical_imports
    SET selection_phase = 'confirmed', attention_code = NULL, attention_facts_json = NULL,
        updated_at = {}
    WHERE id = {} AND import_id = {} AND state = 'open'";

const RETURN_TO_REVIEW: &str = "UPDATE optical_imports
    SET selection_phase = 'awaiting', attention_code = {}, attention_facts_json = {},
        unvouched_accepted_by = NULL, unvouched_accepted_at = NULL, existing_files = NULL,
        updated_at = {}
    WHERE id = {} AND state = 'open' AND selection_phase = 'confirmed'";

const LINKED: &str = "SELECT import_id FROM optical_imports WHERE id = {}";

const LINK: &str = "UPDATE optical_imports SET import_id = {}
    WHERE id = {} AND import_id IS NULL";

const RECORD_BY_SOURCE: &str = "SELECT id FROM imports
    WHERE COALESCE(source_client_id, '') = {} AND source_system = {} AND source_ref = {}
      AND import_type = {}";

fn invalid(what: &str) -> AppError {
    AppError::Repository(format!("invalid disc import title {what}"))
}

pub(super) async fn list(db: &StoreDatastore, import_id: &str) -> AppResult<Vec<DiscImportTitle>> {
    SqlRuntime::fetch_all(
        db.read_exec(),
        &list_sql(),
        &[SqlArg::Text(import_id.to_owned())],
    )
    .await?
    .into_iter()
    .map(decode)
    .collect()
}

/// The arguments of [`INSERT`] for a title.
fn insert_args(title: &DiscImportTitle) -> AppResult<Vec<SqlArg>> {
    Ok(vec![
        SqlArg::Text(title.import_id.clone()),
        SqlArg::Text(title.disc_title_id.clone()),
        SqlArg::Text(
            scryer_codec::json::to_string(&title.episode_ids).map_err(|_| invalid("episodes"))?,
        ),
        SqlArg::OptText(title.job_id.clone()),
        SqlArg::Text(title.state.as_str().to_owned()),
        SqlArg::OptText(title.reason_code.clone()),
        SqlArg::OptText(title.reason_facts_json.clone()),
        SqlArg::Bool(title.unreadable_accepted),
        SqlArg::OptText(title.result_json.clone()),
        SqlArg::Timestamp(title.created_at),
        SqlArg::Timestamp(title.updated_at),
    ])
}

/// Store the titles of a single-title import that has none yet; one that
/// has its title keeps it.
pub(super) async fn insert(db: &StoreDatastore, title: &DiscImportTitle) -> AppResult<bool> {
    let inserted =
        SqlRuntime::execute_write(db, "insert_disc_import_title", INSERT, insert_args(title)?)
            .await?;
    Ok(inserted == 1)
}

/// Replace the chosen titles of the optical import `optical_id`, whose
/// import record is `import_id`, and mark its selection confirmed, in one
/// transaction. `false`, changing nothing, when the optical import is not
/// open with that record, or one of its titles already runs or was placed.
pub(super) async fn confirm_selection(
    db: &StoreDatastore,
    optical_id: &str,
    import_id: &str,
    titles: &[DiscImportTitle],
    answers: Option<&OpticalAnswersGiven>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let answers = answers.cloned();
    let rows: Vec<Vec<SqlArg>> = titles.iter().map(insert_args).collect::<AppResult<_>>()?;
    let rows = std::sync::Arc::new(rows);
    let (optical_id, import_id) = (optical_id.to_owned(), import_id.to_owned());
    SqlRuntime::run_in_transaction(db, "confirm_optical_selection", move |tx| {
        let rows = std::sync::Arc::clone(&rows);
        let (optical_id, import_id) = (optical_id.clone(), import_id.clone());
        let answers = answers.clone();
        Box::pin(async move {
            let import = SqlArg::Text(import_id.clone());
            if SqlRuntime::fetch_optional(SqlExec::Tx(tx), STARTED, std::slice::from_ref(&import))
                .await?
                .is_some()
            {
                return Ok(false);
            }
            let confirmed = SqlRuntime::execute(
                SqlExec::Tx(tx),
                CONFIRM,
                &[
                    SqlArg::Timestamp(at),
                    SqlArg::Text(optical_id.clone()),
                    SqlArg::Text(import_id),
                ],
            )
            .await?;
            if confirmed != 1 {
                return Ok(false);
            }
            if let Some(answers) = &answers {
                super::optical_import::give_answers(tx, &optical_id, answers, at).await?;
            }
            SqlRuntime::execute(SqlExec::Tx(tx), CLEAR, &[import]).await?;
            for row in rows.iter() {
                SqlRuntime::execute(SqlExec::Tx(tx), INSERT, row).await?;
            }
            Ok(true)
        })
    })
    .await
}

/// Return a confirmed selection to review with `code` and its facts.
pub(super) async fn return_to_review(
    db: &StoreDatastore,
    optical_id: &str,
    code: &str,
    facts_json: Option<String>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let changed = SqlRuntime::execute_write(
        db,
        "return_optical_selection",
        RETURN_TO_REVIEW,
        vec![
            SqlArg::Text(code.to_owned()),
            SqlArg::OptText(facts_json),
            SqlArg::Timestamp(at),
            SqlArg::Text(optical_id.to_owned()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

const RELEASE_ANSWERED: &str = "UPDATE disc_import_titles
    SET state = 'pending', reason_code = NULL, reason_facts_json = NULL, updated_at = {}
    WHERE import_id = (SELECT import_id FROM optical_imports WHERE id = {})
      AND state = 'held' AND reason_code IN ({}, {})";

/// Replace the answers of the open import `optical_id` and return the
/// titles held for want of one now given to pending. Returns how many, or
/// `None` when the import is not open.
pub(super) async fn answer(
    db: &StoreDatastore,
    optical_id: &str,
    answers: &OpticalAnswersGiven,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<Option<u64>> {
    use scryer_application::optical::OpticalReason;
    let (optical_id, answers) = (optical_id.to_owned(), answers.clone());
    SqlRuntime::run_in_transaction(db, "answer_optical_import", move |tx| {
        let (optical_id, answers) = (optical_id.clone(), answers.clone());
        Box::pin(async move {
            if !super::optical_import::give_answers(tx, &optical_id, &answers, at).await? {
                return Ok(None);
            }
            // The code of an answer that was not given matches no title.
            let answered = |given: bool, code: &str| {
                SqlArg::Text(if given {
                    code.to_owned()
                } else {
                    String::new()
                })
            };
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                RELEASE_ANSWERED,
                &[
                    SqlArg::Timestamp(at),
                    SqlArg::Text(optical_id),
                    answered(
                        answers.accept_unvouched,
                        OpticalReason::ReadUnvouched.code(),
                    ),
                    answered(
                        answers.existing_files == Some(OpticalExistingFiles::Replace),
                        OpticalReason::ExistingFileKept.code(),
                    ),
                ],
            )
            .await
            .map(Some)
        })
    })
    .await
}

/// The most import ids one statement counts titles for.
const COUNT_CHUNK: usize = 500;

/// How many titles of each of `import_ids` are in each state, read by the
/// table's primary key. An import with no titles has no entry.
pub(super) async fn count_states(
    db: &StoreDatastore,
    import_ids: &[String],
) -> AppResult<Vec<DiscImportTitleCount>> {
    let mut counts = Vec::new();
    for chunk in import_ids.chunks(COUNT_CHUNK) {
        let marks = vec!["{}"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT import_id, state, CASE WHEN state = '{running}' THEN job_id END AS running_job_id,
                    CAST(COUNT(*) AS BIGINT) AS titles
             FROM disc_import_titles WHERE import_id IN ({marks})
             GROUP BY 1, 2, 3 ORDER BY 1, 2, 3",
            running = DiscImportTitleState::Running.as_str(),
        );
        let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
        for row in SqlRuntime::fetch_all(db.read_exec(), &sql, &args).await? {
            counts.push(DiscImportTitleCount {
                import_id: row.text("import_id")?,
                state: DiscImportTitleState::parse(&row.text("state")?)
                    .ok_or_else(|| invalid("state"))?,
                running_job_id: row.opt_text("running_job_id")?,
                titles: u64::try_from(row.i64("titles")?).map_err(|_| invalid("count"))?,
            });
        }
    }
    Ok(counts)
}

/// Write one title's change. A change to running binds the title to its
/// job; any other change is written only for the job the title is bound
/// to, or for a title bound to none.
/// The statement and binds of one title change; `None` when it changes
/// nothing.
fn change_statement(change: &DiscImportTitleChange) -> Option<(String, Vec<SqlArg>)> {
    if change.from.is_empty() {
        return None;
    }
    // The states are written into the statement; they are this crate's own
    // codes, never input.
    let from = change
        .from
        .iter()
        .map(|state| format!("'{}'", state.as_str()))
        .collect::<Vec<_>>()
        .join(", ");
    let binds = change.state == DiscImportTitleState::Running;
    let (job, guard) = if binds {
        ("job_id = {}", "")
    } else {
        (
            "job_id = COALESCE(job_id, {})",
            "AND (job_id IS NULL OR {} IS NULL OR job_id = {})",
        )
    };
    let sql = format!(
        "UPDATE disc_import_titles
         SET state = {{}}, {job}, reason_code = {{}}, reason_facts_json = {{}},
             result_json = COALESCE({{}}, result_json), updated_at = {{}}
         WHERE import_id = {{}} AND disc_title_id = {{}} AND state IN ({from}) {guard}"
    );
    let mut args = vec![
        SqlArg::Text(change.state.as_str().to_owned()),
        SqlArg::OptText(change.job_id.clone()),
        SqlArg::OptText(change.reason_code.clone()),
        SqlArg::OptText(change.reason_facts_json.clone()),
        SqlArg::OptText(change.result_json.clone()),
        SqlArg::Timestamp(change.at),
        SqlArg::Text(change.import_id.clone()),
        SqlArg::Text(change.disc_title_id.clone()),
    ];
    if !binds {
        args.push(SqlArg::OptText(change.job_id.clone()));
        args.push(SqlArg::OptText(change.job_id.clone()));
    }
    Some((sql, args))
}

pub(super) async fn change(db: &StoreDatastore, change: &DiscImportTitleChange) -> AppResult<bool> {
    let Some((sql, args)) = change_statement(change) else {
        return Ok(false);
    };
    let changed = SqlRuntime::execute_write(db, "change_disc_import_title", &sql, args).await?;
    Ok(changed == 1)
}

/// [`change`] for each of `changes`, in one transaction. Returns which
/// changed their title, in order.
pub(super) async fn change_many(
    db: &StoreDatastore,
    changes: &[DiscImportTitleChange],
) -> AppResult<Vec<bool>> {
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let statements: Vec<Option<(String, Vec<SqlArg>)>> =
        changes.iter().map(change_statement).collect();
    SqlRuntime::run_in_transaction(db, "change_disc_import_titles", move |tx| {
        let statements = statements.clone();
        Box::pin(async move {
            let mut changed = Vec::with_capacity(statements.len());
            for statement in statements {
                let Some((sql, args)) = statement else {
                    changed.push(false);
                    continue;
                };
                changed.push(SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await? == 1);
            }
            Ok(changed)
        })
    })
    .await
}

/// Return the ended titles of a disc import that hold no file to pending,
/// unbound from their jobs: `disc_title_id`'s alone, or every one. Returns
/// how many.
pub(super) async fn reset(
    db: &StoreDatastore,
    import_id: &str,
    disc_title_id: Option<&str>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<u64> {
    let mut args = vec![SqlArg::Timestamp(at), SqlArg::Text(import_id.to_owned())];
    let one = match disc_title_id {
        Some(id) => {
            args.push(SqlArg::Text(id.to_owned()));
            "AND disc_title_id = {}"
        }
        None => "",
    };
    SqlRuntime::execute_write(
        db,
        "reset_disc_import_titles",
        &format!(
            "UPDATE disc_import_titles
             SET state = 'pending', job_id = NULL, reason_code = NULL,
                 reason_facts_json = NULL, updated_at = {{}}
             WHERE import_id = {{}} {one} AND state IN ('held', 'failed', 'cancelled')"
        ),
        args,
    )
    .await
}

/// Return the titles of a disc import held because they play a file the
/// read could not read whole to pending, marked accepted: `disc_title_id`'s
/// alone, or every one. Such a hold has one of the
/// [`FILE_HOLD_REASONS`](scryer_application::optical::refusal::FILE_HOLD_REASONS)
/// with its `files` fact; `OPTICAL_DISC_UNREADABLE` without facts is a disc whose navigation
/// could not be read, which acceptance does not cure. Keeps the accepting
/// user and the time. Returns how many.
pub(super) async fn accept_unreadable(
    db: &StoreDatastore,
    import_id: &str,
    disc_title_id: Option<&str>,
    accepted_by: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<u64> {
    let mut args = vec![
        SqlArg::Bool(true),
        SqlArg::Text(accepted_by.to_owned()),
        SqlArg::Timestamp(at),
        SqlArg::Timestamp(at),
        SqlArg::Text(import_id.to_owned()),
    ];
    let one = match disc_title_id {
        Some(id) => {
            args.push(SqlArg::Text(id.to_owned()));
            "AND disc_title_id = {}"
        }
        None => "",
    };
    SqlRuntime::execute_write(
        db,
        "accept_unreadable_disc_import_titles",
        &format!(
            "UPDATE disc_import_titles
             SET state = 'pending', reason_code = NULL, reason_facts_json = NULL,
                 unreadable_accepted = {{}}, unreadable_accepted_by = {{}},
                 unreadable_accepted_at = {{}}, updated_at = {{}}
             WHERE import_id = {{}} AND state = 'held' AND reason_code IN ({})
               AND reason_facts_json IS NOT NULL {one}",
            super::optical_import::file_hold_codes()
        ),
        args,
    )
    .await
}

/// Close an open optical import whose titles were all placed.
pub(super) async fn complete_optical(
    db: &StoreDatastore,
    optical_id: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let changed = SqlRuntime::execute_write(
        db,
        "complete_optical_import",
        "UPDATE optical_imports SET state = 'completed', reserved_bytes = 0, updated_at = {}
         WHERE id = {} AND state = 'open'",
        vec![SqlArg::Timestamp(at), SqlArg::Text(optical_id.to_owned())],
    )
    .await?;
    Ok(changed == 1)
}

/// The import record of the optical import `optical_id`: the one it is
/// linked to, else `record`, inserted and linked in the same transaction.
/// A second call returns the first call's record.
pub(super) async fn link_record(
    db: &StoreDatastore,
    optical_id: &str,
    record: &scryer_domain::ImportRecord,
) -> AppResult<Option<String>> {
    let (optical_id, record) = (optical_id.to_owned(), record.clone());
    SqlRuntime::run_in_transaction(db, "link_optical_import_record", move |tx| {
        let (optical_id, record) = (optical_id.clone(), record.clone());
        Box::pin(async move {
            let Some(row) = SqlRuntime::fetch_optional(
                SqlExec::Tx(tx),
                LINKED,
                &[SqlArg::Text(optical_id.clone())],
            )
            .await?
            else {
                return Ok(None);
            };
            if let Some(linked) = row.opt_text("import_id")? {
                return Ok(Some(linked));
            }
            let payload = super::core::json_arg_for_tx(tx, Some(&record.payload_json))?;
            let empty = super::core::json_arg_for_tx(tx, None)?;
            let now = chrono::Utc::now();
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                &format!("{} ON CONFLICT DO NOTHING", import_request_insert_sql()),
                &[
                    SqlArg::Text(record.id.clone()),
                    SqlArg::OptText(record.source_client_id.clone()),
                    SqlArg::Text(record.source_system.clone()),
                    SqlArg::Text(record.source_ref.clone()),
                    SqlArg::Text(ImportType::OpticalDisc.as_str().to_owned()),
                    SqlArg::Text(ImportStatus::Running.as_str().to_owned()),
                    payload,
                    empty.clone(),
                    empty,
                    SqlArg::OptText(None),
                    SqlArg::OptText(None),
                    SqlArg::OptTimestamp(Some(now)),
                    SqlArg::OptTimestamp(None),
                    SqlArg::Timestamp(now),
                    SqlArg::Timestamp(now),
                ],
            )
            .await?;
            let id = SqlRuntime::fetch_optional(
                SqlExec::Tx(tx),
                RECORD_BY_SOURCE,
                &[
                    SqlArg::Text(record.source_client_id.clone().unwrap_or_default()),
                    SqlArg::Text(record.source_system.clone()),
                    SqlArg::Text(record.source_ref.clone()),
                    SqlArg::Text(ImportType::OpticalDisc.as_str().to_owned()),
                ],
            )
            .await?
            .map(|row| row.text("id"))
            .transpose()?
            .ok_or_else(|| {
                AppError::Repository("the optical import record was not stored".into())
            })?;
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                LINK,
                &[SqlArg::Text(id.clone()), SqlArg::Text(optical_id)],
            )
            .await?;
            Ok(Some(id))
        })
    })
    .await
}

fn decode(row: SqlRow) -> AppResult<DiscImportTitle> {
    let state = row.text("state")?;
    Ok(DiscImportTitle {
        import_id: row.text("import_id")?,
        disc_title_id: row.text("disc_title_id")?,
        episode_ids: scryer_codec::json::from_str(&row.text("episode_ids_json")?)
            .map_err(|_| invalid("episodes"))?,
        job_id: row.opt_text("job_id")?,
        state: DiscImportTitleState::parse(&state).ok_or_else(|| invalid("state"))?,
        reason_code: row.opt_text("reason_code")?,
        reason_facts_json: row.opt_text("reason_facts_json")?,
        unreadable_accepted: row.bool("unreadable_accepted")?,
        result_json: row.opt_text("result_json")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::stores::ImportStore;
    use scryer_application::ImportRepository;
    use scryer_application::optical::OpticalReason;
    use scryer_domain::{ImportRecord, OpticalImport, OpticalSelectedTitle};
    use sqlx::sqlite::SqlitePoolOptions;

    const SQLITE: &str =
        include_str!("../../../../scryer/src/db/migrations/0424_disc_import_titles.sql");
    const POSTGRES: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0424_disc_import_titles.sql");
    const OPTICAL: &str =
        include_str!("../../../../scryer/src/db/migrations/0421_optical_imports.sql");
    const UNREADABLE: &str =
        include_str!("../../../../scryer/src/db/migrations/0430_optical_unreadable_files.sql");
    const ACCEPTED_BY: &str =
        include_str!("../../../../scryer/src/db/migrations/0433_disc_read_accepted_by.sql");
    const ANSWERS: &str =
        include_str!("../../../../scryer/src/db/migrations/0440_optical_answers.sql");
    const EVIDENCE: &str =
        include_str!("../../../../scryer/src/db/migrations/0445_optical_read_evidence.sql");
    const DIALOG: &str =
        include_str!("../../../../scryer/src/db/migrations/0451_optical_import_dialog.sql");
    const ACCEPTED_BY_POSTGRES: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0433_disc_read_accepted_by.sql"
    );
    const UNREADABLE_POSTGRES: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0430_optical_unreadable_files.sql"
    );

    #[test]
    fn disc_import_titles_schema_is_the_same_on_both_engines() {
        let translated = POSTGRES
            .replace("timestamp with time zone", "TEXT")
            .replace("text", "TEXT")
            .replace(
                "disc_json::jsonb ->> 'title_id'",
                "json_extract(disc_json, '$.title_id')",
            )
            .replace("imports.result_json::TEXT", "imports.result_json");
        assert_eq!(translated, SQLITE);
        let translated = UNREADABLE_POSTGRES
            .replace("bigint", "INTEGER")
            .replace(
                "boolean NOT NULL DEFAULT false",
                "INTEGER NOT NULL DEFAULT 0",
            )
            .replace("text", "TEXT");
        assert_eq!(translated, UNREADABLE);
        assert_eq!(
            ACCEPTED_BY_POSTGRES
                .replace("timestamp with time zone", "TEXT")
                .replace("text", "TEXT"),
            ACCEPTED_BY
        );
    }

    /// The tables 0395 reads, as far as it reads them, with one disc
    /// import's copy in flight, one ended, and one read job.
    async fn seeded() -> (ImportStore, sqlx::SqlitePool) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        for statement in [
            "CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL, source_client_id TEXT,
                source_system TEXT NOT NULL, source_ref TEXT NOT NULL, import_type TEXT NOT NULL,
                status TEXT NOT NULL, payload_json TEXT, rename_plan_json TEXT, result_json TEXT,
                download_id TEXT, canonical_download_id TEXT, started_at TEXT, finished_at TEXT,
                created_at TEXT NOT NULL, updated_at TEXT NOT NULL)",
            "CREATE UNIQUE INDEX idx_imports_source ON imports
                (COALESCE(source_client_id, ''), source_system, source_ref, import_type)",
            "CREATE TABLE transcode_jobs (id TEXT PRIMARY KEY NOT NULL, import_id TEXT,
                disc_json TEXT, state TEXT NOT NULL, queued_at TEXT NOT NULL,
                updated_at TEXT NOT NULL)",
            "CREATE UNIQUE INDEX idx_transcode_jobs_open_import ON transcode_jobs(import_id)
                WHERE state IN ('queued', 'running', 'paused', 'assembling')",
            "INSERT INTO imports (id, source_system, source_ref, import_type, status, result_json,
                created_at, updated_at)
             VALUES ('import-flight', 'synthetic', 'item-1', 'movie', 'running', '{\"held\":true}',
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
                    ('import-ended', 'synthetic', 'item-2', 'movie', 'failed', NULL,
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            "INSERT INTO transcode_jobs (id, import_id, disc_json, state, queued_at, updated_at)
             VALUES ('job-flight', 'import-flight', '{\"title_id\":\"00800\"}', 'running',
                '2026-01-01T00:00:01Z', '2026-01-01T00:00:02Z'),
                    ('job-ended', 'import-ended', '{\"title_id\":\"00801\"}', 'failed',
                '2026-01-01T00:00:01Z', '2026-01-01T00:00:02Z'),
                    ('job-read', NULL, NULL, 'queued',
                '2026-01-01T00:00:01Z', '2026-01-01T00:00:02Z')",
        ] {
            sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
                .execute(&pool)
                .await
                .unwrap();
        }
        sqlx::raw_sql(OPTICAL).execute(&pool).await.unwrap();
        sqlx::raw_sql(SQLITE).execute(&pool).await.unwrap();
        sqlx::raw_sql(UNREADABLE).execute(&pool).await.unwrap();
        sqlx::raw_sql(ACCEPTED_BY).execute(&pool).await.unwrap();
        sqlx::raw_sql(ANSWERS).execute(&pool).await.unwrap();
        sqlx::raw_sql(EVIDENCE).execute(&pool).await.unwrap();
        sqlx::raw_sql(DIALOG).execute(&pool).await.unwrap();
        (
            ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default())),
            pool,
        )
    }

    fn record(optical_id: &str) -> ImportRecord {
        let now = "2026-01-01T00:00:00Z".to_string();
        ImportRecord {
            id: format!("record-{optical_id}"),
            source_client_id: Some("worker".into()),
            source_system: "optical".into(),
            source_ref: optical_id.into(),
            import_type: ImportType::OpticalDisc,
            status: ImportStatus::Running,
            payload_json: "{}".into(),
            result_json: None,
            download_id: None,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            started_at: Some(now.clone()),
            finished_at: None,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    #[tokio::test]
    async fn an_accepted_read_keeps_who_accepted_it_and_when() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let (store, pool) = seeded().await;
            for (title, code, facts) in [
                ("00810", "OPTICAL_DISC_UNREADABLE", Some("{}")),
                ("00811", "OPTICAL_DISC_UNREADABLE", None),
                ("00812", "OPTICAL_READS_DISAGREE", Some("{}")),
                ("00813", "OPTICAL_READER_FAILED", Some("{}")),
            ] {
                sqlx::query(
                    "INSERT INTO disc_import_titles
                     (import_id, disc_title_id, episode_ids_json, state, reason_code, reason_facts_json, created_at, updated_at)
                     VALUES ('import-ended', ?, '[]', 'held', ?, ?, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                )
                .bind(title).bind(code).bind(facts).execute(&pool).await.unwrap();
            }
            let at = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            assert_eq!(
                store.accept_unreadable_disc_import_titles("import-ended", None, "operator", at).await.unwrap(),
                2
            );
            let kept: Vec<(String, i64, Option<String>, Option<String>)> = sqlx::query_as(
                "SELECT disc_title_id, unreadable_accepted, unreadable_accepted_by, unreadable_accepted_at
                 FROM disc_import_titles WHERE disc_title_id IN ('00810', '00811') ORDER BY disc_title_id",
            )
            .fetch_all(&pool).await.unwrap();
            assert_eq!((kept[0].1, kept[0].2.as_deref()), (1, Some("operator")));
            let when = chrono::DateTime::parse_from_rfc3339(kept[0].3.as_deref().unwrap()).unwrap();
            assert_eq!(when, at);
            assert_eq!(kept[1], ("00811".to_owned(), 0, None, None));
        })
        .await
        .expect("bounded");
    }

    /// Running titles are counted for each job, so where each copy stands can
    /// be told, and every other state is one count whatever its titles' jobs.
    #[tokio::test]
    async fn title_counts_name_the_jobs_of_the_running_titles_only() {
        use DiscImportTitleState::{Placed, Running};
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let (store, pool) = seeded().await;
            let at = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "optical-1".into(),
                "operator".into(),
                "worker".into(),
                "drive".into(),
                at,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            let import = store
                .link_optical_import_record("optical-1", &record("optical-1"))
                .await
                .unwrap()
                .unwrap();
            for (title, state, job) in [
                ("00800", "placed", Some("job-0")),
                ("00801", "placed", Some("job-1")),
                ("00802", "running", Some("job-2")),
                ("00803", "running", Some("job-3")),
            ] {
                sqlx::query(
                    "INSERT INTO disc_import_titles
                     (import_id, disc_title_id, episode_ids_json, job_id, state, created_at, updated_at)
                     VALUES (?, ?, '[]', ?, ?, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                )
                .bind(&import).bind(title).bind(job).bind(state)
                .execute(&pool).await.unwrap();
            }
            let count = |state, job: Option<&str>, titles| DiscImportTitleCount {
                import_id: import.clone(),
                state,
                running_job_id: job.map(str::to_string),
                titles,
            };
            assert_eq!(
                store
                    .disc_import_title_counts(std::slice::from_ref(&import))
                    .await
                    .unwrap(),
                [
                    count(Placed, None, 2),
                    count(Running, Some("job-2"), 1),
                    count(Running, Some("job-3"), 1),
                ]
            );
            let changed = store.optical_import_of_record(&import).await.unwrap().unwrap();
            assert_eq!((changed.id.as_str(), changed.created_by.as_str()), ("optical-1", "operator"));
            assert_eq!(store.optical_import_of_record("another").await.unwrap(), None);
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn an_answer_releases_only_the_titles_held_for_want_of_it() {
        use scryer_domain::{OpticalAnswersGiven, OpticalExistingFiles};
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let (store, pool) = seeded().await;
            let at = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "optical-1".into(),
                "operator".into(),
                "worker".into(),
                "drive".into(),
                at,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            let import = store
                .link_optical_import_record("optical-1", &record("optical-1"))
                .await
                .unwrap()
                .unwrap();
            let titles = [
                ("00800", OpticalReason::ReadUnvouched.code()),
                ("00801", OpticalReason::ExistingFileKept.code()),
                ("00802", OpticalReason::DiscUnreadable.code()),
                ("00803", OpticalReason::ReadsDisagree.code()),
            ];
            for (title, code) in titles {
                sqlx::query(
                    "INSERT INTO disc_import_titles
                     (import_id, disc_title_id, episode_ids_json, state, reason_code, reason_facts_json, created_at, updated_at)
                     VALUES (?, ?, '[]', 'held', ?, '{}', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                )
                .bind(&import).bind(title).bind(code).execute(&pool).await.unwrap();
            }
            let answers = |accept_unvouched, existing_files| OpticalAnswersGiven {
                accept_unvouched,
                existing_files,
                by: "operator".into(),
            };
            use DiscImportTitleState::*;
            for (given, released, counts) in [
                (answers(false, Some(OpticalExistingFiles::Keep)), 0, vec![(Held, 4)]),
                (answers(true, None), 1, vec![(Held, 3), (Pending, 1)]),
                (
                    answers(true, Some(OpticalExistingFiles::Replace)),
                    1,
                    vec![(Held, 2), (Pending, 2)],
                ),
            ] {
                assert_eq!(
                    store.answer_optical_import("optical-1", &given, at).await.unwrap(),
                    Some(released)
                );
                let kept: (bool, bool) = sqlx::query_as(
                    "SELECT unvouched_accepted_at IS NOT NULL, unvouched_declined
                     FROM optical_imports WHERE id = 'optical-1'",
                )
                .fetch_one(&pool).await.unwrap();
                assert_eq!(kept, (given.accept_unvouched, !given.accept_unvouched));
                assert_eq!(
                    store
                        .disc_import_title_counts(std::slice::from_ref(&import))
                        .await
                        .unwrap(),
                    counts
                        .into_iter()
                        .map(|(state, titles)| DiscImportTitleCount {
                            import_id: import.clone(),
                            state,
                            running_job_id: None,
                            titles,
                        })
                        .collect::<Vec<_>>()
                );
            }
            // Reported damage and differing reads are left for the operator.
            let left = store.disc_import_titles(&import).await.unwrap();
            assert_eq!((left[2].disc_title_id.as_str(), left[2].state), ("00802", Held));
            assert_eq!((left[3].disc_title_id.as_str(), left[3].state), ("00803", Held));
            assert_eq!(
                store
                    .answer_optical_import("missing", &answers(true, None), at)
                    .await
                    .unwrap(),
                None
            );
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn backfill_gives_an_in_flight_disc_import_its_running_title() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let (store, pool) = seeded().await;
            let titles = store.disc_import_titles("import-flight").await.unwrap();
            assert_eq!(titles.len(), 1);
            let title = &titles[0];
            assert_eq!(
                (
                    title.disc_title_id.as_str(),
                    title.state,
                    title.job_id.as_deref(),
                    title.result_json.as_deref()
                ),
                (
                    "00800",
                    DiscImportTitleState::Running,
                    Some("job-flight"),
                    Some("{\"held\":true}")
                )
            );
            assert!(title.episode_ids.is_empty());
            // An ended copy gets no title, and every disc job its title id.
            assert!(store.disc_import_titles("import-ended").await.unwrap().is_empty());
            let named: Vec<(String, Option<String>)> =
                sqlx::query_as("SELECT id, disc_title_id FROM transcode_jobs ORDER BY id")
                    .fetch_all(&pool)
                    .await
                    .unwrap();
            assert_eq!(
                named,
                [
                    ("job-ended".to_string(), Some("00801".to_string())),
                    ("job-flight".to_string(), Some("00800".to_string())),
                    ("job-read".to_string(), None),
                ]
            );
            // A second open copy of another title of the same import fits;
            // a second of the same title does not.
            let open = |id: &str, title: &str| {
                format!(
                    "INSERT INTO transcode_jobs (id, import_id, disc_json, disc_title_id, state, queued_at, updated_at)
                     VALUES ('{id}', 'import-flight', NULL, '{title}', 'queued', 'x', 'x')"
                )
            };
            sqlx::query(sqlx::AssertSqlSafe(open("job-other", "00900")))
                .execute(&pool)
                .await
                .unwrap();
            assert!(
                sqlx::query(sqlx::AssertSqlSafe(open("job-twice", "00800")))
                    .execute(&pool)
                    .await
                    .is_err()
            );
        })
        .await
        .expect("bounded disc import title fixture");
    }

    #[tokio::test]
    async fn a_read_disc_links_one_record_and_its_titles_end_on_their_own() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let (store, pool) = seeded().await;
            let at = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "optical-1".into(),
                "operator".into(),
                "worker".into(),
                "drive".into(),
                at,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            let linked = store
                .link_optical_import_record("optical-1", &record("optical-1"))
                .await
                .unwrap();
            assert_eq!(linked.as_deref(), Some("record-optical-1"));
            // A second start keeps the first record.
            let mut again = record("optical-1");
            again.id = "record-other".into();
            assert_eq!(
                store
                    .link_optical_import_record("optical-1", &again)
                    .await
                    .unwrap()
                    .as_deref(),
                Some("record-optical-1")
            );
            assert_eq!(
                store
                    .link_optical_import_record("missing", &record("missing"))
                    .await
                    .unwrap(),
                None
            );

            let import = "record-optical-1";
            let pick = |id: &str| {
                DiscImportTitle::pending(
                    import.into(),
                    OpticalSelectedTitle {
                        disc_title_id: id.into(),
                        episode_ids: Vec::new(),
                    },
                    at,
                )
            };
            assert!(
                !store
                    .confirm_optical_selection(
                        "optical-1",
                        "record-other",
                        &[pick("00800")],
                        None,
                        at
                    )
                    .await
                    .unwrap()
            );
            assert!(
                store
                    .confirm_optical_selection(
                        "optical-1",
                        import,
                        &[pick("00800"), pick("00801")],
                        None,
                        at
                    )
                    .await
                    .unwrap()
            );
            // A new confirmation replaces a selection nothing started.
            assert!(
                store
                    .confirm_optical_selection(
                        "optical-1",
                        import,
                        &[pick("00800"), pick("00802")],
                        None,
                        at
                    )
                    .await
                    .unwrap()
            );
            let ids = |titles: Vec<DiscImportTitle>| {
                titles
                    .into_iter()
                    .map(|title| (title.disc_title_id, title.state))
                    .collect::<Vec<_>>()
            };
            let change =
                |title: &str, from: Vec<DiscImportTitleState>, state, job: Option<&str>| {
                    DiscImportTitleChange {
                        import_id: import.into(),
                        disc_title_id: title.into(),
                        from,
                        state,
                        job_id: job.map(str::to_string),
                        reason_code: None,
                        reason_facts_json: None,
                        result_json: None,
                        at,
                    }
                };
            use DiscImportTitleState::*;
            assert!(
                store
                    .change_disc_import_title(&change(
                        "00800",
                        vec![Pending],
                        Running,
                        Some("job-a")
                    ))
                    .await
                    .unwrap()
            );
            assert!(
                store
                    .change_disc_import_title(&change(
                        "00802",
                        vec![Pending],
                        Running,
                        Some("job-b")
                    ))
                    .await
                    .unwrap()
            );
            // Started, the selection stays.
            assert!(
                !store
                    .confirm_optical_selection("optical-1", import, &[pick("00801")], None, at)
                    .await
                    .unwrap()
            );
            // Another job's end leaves the title; its own job's end ends it.
            assert!(
                !store
                    .change_disc_import_title(&change(
                        "00800",
                        vec![Running],
                        Failed,
                        Some("job-z")
                    ))
                    .await
                    .unwrap()
            );
            assert!(
                store
                    .change_disc_import_title(&change(
                        "00800",
                        vec![Running],
                        Failed,
                        Some("job-a")
                    ))
                    .await
                    .unwrap()
            );
            assert!(
                store
                    .change_disc_import_title(&change(
                        "00802",
                        vec![Pending, Running],
                        Placed,
                        None
                    ))
                    .await
                    .unwrap()
            );
            // A replayed placement writes nothing.
            assert!(
                !store
                    .change_disc_import_title(&change(
                        "00802",
                        vec![Pending, Running],
                        Placed,
                        None
                    ))
                    .await
                    .unwrap()
            );
            assert_eq!(
                ids(store.disc_import_titles(import).await.unwrap()),
                [("00800".to_string(), Failed), ("00802".to_string(), Placed)]
            );
            // A retry brings back the failed title alone, unbound.
            assert_eq!(
                store
                    .reset_disc_import_titles(import, None, at)
                    .await
                    .unwrap(),
                1
            );
            assert_eq!(
                store
                    .reset_disc_import_titles(import, None, at)
                    .await
                    .unwrap(),
                0
            );
            let titles = store.disc_import_titles(import).await.unwrap();
            assert_eq!(
                (titles[0].state, titles[0].job_id.as_deref()),
                (Pending, None)
            );
            assert_eq!(titles[1].state, Placed);

            // What was answered for the titles goes with them; an unvouched
            // read that was declined stays declined.
            sqlx::query(
                "UPDATE optical_imports SET existing_files = 'replace', unvouched_declined = 1 WHERE id = 'optical-1'",
            )
            .execute(&pool)
            .await
            .unwrap();
            assert!(
                store
                    .return_optical_selection(
                        "optical-1",
                        OpticalReason::SelectionStale,
                        Some("{}".into()),
                        at
                    )
                    .await
                    .unwrap()
            );
            assert!(
                !store
                    .return_optical_selection("optical-1", OpticalReason::SelectionStale, None, at)
                    .await
                    .unwrap()
            );
            let answered: (Option<String>, bool) = sqlx::query_as(
                "SELECT existing_files, unvouched_declined FROM optical_imports WHERE id = 'optical-1'",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(answered, (None, true));
            assert!(
                store
                    .complete_optical_import("optical-1", at)
                    .await
                    .unwrap()
            );
            assert!(
                !store
                    .complete_optical_import("optical-1", at)
                    .await
                    .unwrap()
            );
        })
        .await
        .expect("bounded disc import title fixture");
    }

    #[tokio::test]
    async fn disc_import_title_reads_use_their_keys() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let (store, _pool) = seeded().await;
            for (sql, index) in [
                (list_sql(), "sqlite_autoindex_disc_import_titles"),
                (STARTED.to_string(), "sqlite_autoindex_disc_import_titles"),
                (
                    "UPDATE disc_import_titles SET state = 'failed' WHERE import_id = {} AND disc_title_id = {} AND state IN ('running')".to_string(),
                    "sqlite_autoindex_disc_import_titles",
                ),
            ] {
                let plan = SqlRuntime::fetch_optional(
                    store.datastore.read_exec(),
                    &format!("EXPLAIN QUERY PLAN {sql}"),
                    &vec![SqlArg::Text("value".into()); sql.matches("{}").count()],
                )
                .await
                .unwrap()
                .unwrap()
                .text("detail")
                .unwrap();
                assert!(plan.contains(index), "{sql}: {plan}");
            }
        })
        .await
        .expect("bounded disc import title fixture");
    }

    #[tokio::test]
    async fn titles_ended_together_end_in_one_transaction_and_only_the_open_ones() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let (store, _pool) = seeded().await;
            let at = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "optical-1".into(),
                "operator".into(),
                "worker".into(),
                "drive".into(),
                at,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            let import = store
                .link_optical_import_record("optical-1", &record("optical-1"))
                .await
                .unwrap()
                .unwrap();
            let pick = |id: &str| {
                DiscImportTitle::pending(
                    import.clone(),
                    OpticalSelectedTitle {
                        disc_title_id: id.into(),
                        episode_ids: Vec::new(),
                    },
                    at,
                )
            };
            assert!(
                store
                    .confirm_optical_selection(
                        "optical-1",
                        &import,
                        &[pick("00800"), pick("00801"), pick("00802")],
                        None,
                        at,
                    )
                    .await
                    .unwrap()
            );
            use DiscImportTitleState::*;
            let change = |title: &str, from: Vec<DiscImportTitleState>, state, job: &str| {
                DiscImportTitleChange {
                    import_id: import.clone(),
                    disc_title_id: title.into(),
                    from,
                    state,
                    job_id: Some(job.into()),
                    reason_code: Some("TRANSCODE_FAILED".into()),
                    reason_facts_json: None,
                    result_json: None,
                    at,
                }
            };
            assert!(
                store
                    .change_disc_import_title(&change("00802", vec![Pending], Placed, "job-c"))
                    .await
                    .unwrap()
            );
            assert_eq!(
                store.change_disc_import_titles(&[]).await.unwrap(),
                Vec::<bool>::new()
            );
            let ended = store
                .change_disc_import_titles(&[
                    change("00800", vec![Pending, Running], Failed, "job-a"),
                    change("00801", vec![Pending, Running], Cancelled, "job-b"),
                    change("00802", vec![Pending, Running], Failed, "job-c"),
                    change("00803", vec![Pending, Running], Failed, "job-d"),
                ])
                .await
                .unwrap();
            assert_eq!(ended, [true, true, false, false]);
            let titles = store.disc_import_titles(&import).await.unwrap();
            assert_eq!(
                titles
                    .iter()
                    .map(|title| (
                        title.disc_title_id.as_str(),
                        title.state,
                        title.job_id.as_deref()
                    ))
                    .collect::<Vec<_>>(),
                [
                    ("00800", Failed, Some("job-a")),
                    ("00801", Cancelled, Some("job-b")),
                    ("00802", Placed, Some("job-c")),
                ]
            );
        })
        .await
        .expect("bounded disc import title fixture");
    }
}
