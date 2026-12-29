//! Navigation takes the drive in one statement. The same partial index
//! supports the advisory availability check and arbitrates concurrent claims.
use scryer_application::optical::refusal::CopyLost;
use scryer_application::{AppError, AppResult, ReadyOpticalImport};
use scryer_domain::{
    EndedOpticalNavigation, MAX_OPTICAL_IMPORTS_PAGE, MAX_OPTICAL_SELECTION_BYTES,
    OpticalAnswerGiven, OpticalAnswers, OpticalAnswersGiven, OpticalCopyMode, OpticalDiscEject,
    OpticalDiscPlace, OpticalDiscType, OpticalEjectCode, OpticalExistingFiles, OpticalFileDoubt,
    OpticalImport, OpticalImportListing, OpticalImportState, OpticalMenuFetch, OpticalPlace,
    OpticalReadAttempts, OpticalReadChange, OpticalReadFailure, OpticalReadPhase,
    OpticalReadQueued, OpticalReadReport, OpticalReadReservation, OpticalReaderKind,
    OpticalReaderPhase, OpticalReaderProgress, OpticalSelectionPhase, OpticalStartWaiting,
    OpticalTitleReason, OpticalTitleScan, OpticalTitleScanStart, OpticalTitleVerdict,
    OpticalUnreadableFile, OpticalUploadReason, optical_copy_expires_at,
};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

const BUSY: &str = "SELECT id FROM optical_imports
    WHERE worker_id = {} AND drive_id = {}
      AND state = 'open' AND read_phase IN ('navigating', 'queued', 'reading')
    LIMIT 1";

const CREATE: &str = "INSERT INTO optical_imports
    (id, created_by, worker_id, drive_id, disc_label, state, read_phase, selection_phase,
     expires_at, created_at, updated_at, drive_generation, drive_generation_at)
    VALUES ({}, {}, {}, {}, {}, 'open', 'navigating', 'awaiting', {}, {}, {}, {}, {})
    ON CONFLICT (worker_id, drive_id)
        WHERE state = 'open' AND read_phase IN ('navigating', 'queued', 'reading')
    DO NOTHING";

const FINISH: &str = "UPDATE optical_imports
    SET disc_fingerprint = {}, disc_label = {}, disc_type = {}, state = {}, read_phase = {},
        attention_code = {}, total_bytes = {}, selection_json = {}, read_detail = {},
        read_cause_json = {}, expires_at = {}, updated_at = {}
    WHERE id = {} AND worker_id = {} AND drive_id = {} AND created_by = {}
      AND state = 'open' AND read_phase = 'navigating' AND import_id IS NULL";

/// Every column but the selection, which alone can be large.
const COLUMNS: &str = "id, import_id, created_by, worker_id, drive_id,
    disc_fingerprint, disc_label, disc_type, state, read_phase, attempt, read_job_id,
    selection_phase, attention_code, reader_kind, reader_choice, readers_tried_json, hashes_unverified, total_bytes,
    reserved_bytes, received_bytes, reader_read_bytes, reader_total_bytes, reader_phase, reader_running, expires_at, title_id, library_id, quality_profile_id,
    attention_facts_json, disc_eject, disc_eject_code, read_detail,
    read_cause_json, copy_mode, earlier_read_kept, title_scan, title_scan_code, menu_fetch,
    unvouched_accepted_by, unvouched_accepted_at, unvouched_declined, existing_files, created_at,
    updated_at, read_paused, read_attempt, read_finished_files, read_total_files, read_failure,
    read_retry_at, disc_place, upload_reason, drive_generation, start_waiting_by,
    start_waiting_at, start_waiting_mode, same_disc_import_id, read_total_bytes";

/// `phase` as the `read_phase` and `read_paused` columns keep it: a paused
/// read is a failed one that waits for the operator.
fn stored_phase(phase: OpticalReadPhase) -> (&'static str, bool) {
    if phase == OpticalReadPhase::Paused {
        (OpticalReadPhase::Failed.as_str(), true)
    } else {
        (phase.as_str(), false)
    }
}

/// The phase [`stored_phase`] kept in `row`.
pub(super) fn read_phase(row: &SqlRow) -> AppResult<OpticalReadPhase> {
    let phase =
        OpticalReadPhase::parse(&row.text("read_phase")?).ok_or_else(|| invalid("read phase"))?;
    Ok(
        if phase == OpticalReadPhase::Failed && row.bool("read_paused")? {
            OpticalReadPhase::Paused
        } else {
            phase
        },
    )
}

fn disc_place(row: &SqlRow) -> AppResult<OpticalDiscPlace> {
    OpticalDiscPlace::parse(&row.text("disc_place")?).ok_or_else(|| invalid("disc place"))
}

fn read_attempts(row: &SqlRow) -> AppResult<OpticalReadAttempts> {
    let count = |name| u32::try_from(row.i64(name)?).map_err(|_| invalid(name));
    Ok(OpticalReadAttempts {
        attempt: count("read_attempt")?,
        finished_files: count("read_finished_files")?,
        total_files: count("read_total_files")?,
        last_failure: row
            .opt_text("read_failure")?
            .map(|v| OpticalReadFailure::parse(&v).ok_or_else(|| invalid("read failure")))
            .transpose()?,
        retry_at: row.opt_timestamp("read_retry_at")?,
    })
}

/// [`unreadable_waits`] as the column the row is read with.
fn unreadable_pending() -> String {
    format!(
        "CASE WHEN {} THEN CAST(1 AS BIGINT) ELSE CAST(0 AS BIGINT) END AS unreadable_pending",
        unreadable_waits()
    )
}

/// Whether a read of the open `optical_imports` row may be started: none
/// was, it failed, or it left files it could not read whole that a title
/// waits for while no title is being copied from it.
fn may_be_read() -> String {
    format!(
        "(read_phase IN ('none', 'failed') OR EXISTS (
            SELECT 1 FROM optical_imports o
            WHERE o.id = optical_imports.id AND {}
              AND NOT EXISTS (
                SELECT 1 FROM disc_import_titles c
                WHERE c.import_id = o.import_id AND c.state = 'running')))",
        unreadable_waits()
    )
}

/// Whether the read of `optical_imports o` left files it could not read
/// whole (any file, for a reader that cannot tell which) and a title that
/// may play one waits for the operator: before the titles are confirmed any
/// may, and after that one held for such files, one held because a read of
/// chosen titles did not deliver it, or one not yet checked. One not yet
/// checked does not wait when the operator accepted unvouched files ahead
/// and none is worse: reported damage, or two attempts that differ. Nor does
/// one of a read of chosen titles: a title MakeMKV wrote is vouched for, and
/// one it did not is held for that.
///
/// A read whose bytes were looked at is judged by that alone, whoever read
/// them: a title it vouches for waits only for files two attempts differ on,
/// and one it found bad was accepted by nobody ahead. Once titles are
/// confirmed each is asked for itself, as the evidence may leave one out.
///
/// The reads are by primary key, and only for a ready import. A title held
/// because the worker's copy of the disc is gone or damaged waits so too,
/// whoever read it.
fn unreadable_waits() -> String {
    let evidence = "EXISTS (SELECT 1 FROM optical_read_evidence e
                WHERE e.optical_import_id = o.id AND e.read_job_id = o.read_job_id)";
    let differ = format!(
        "EXISTS (SELECT 1 FROM optical_unreadable_files x
                WHERE x.optical_import_id = o.id AND x.doubt = '{}')",
        OpticalFileDoubt::ReadsDisagree.as_str()
    );
    // The accepted-ahead rule, for a title nothing vouches for.
    let unaccepted = format!(
        "(o.unvouched_accepted_at IS NULL OR EXISTS (
                SELECT 1 FROM optical_unreadable_files r
                WHERE r.optical_import_id = o.id AND r.doubt <> '{}'))",
        OpticalFileDoubt::Unvouched.as_str()
    );
    // A run of a title's chapters has its title's verdict.
    let verdict = |of: &str| {
        format!(
            "EXISTS (SELECT 1 FROM optical_title_evidence v
                WHERE v.optical_import_id = o.id AND v.verdict {of}
                  AND (d.disc_title_id = CAST(v.title_number AS TEXT)
                    OR d.disc_title_id LIKE CAST(v.title_number AS TEXT) || '.%'))"
        )
    };
    let failed = OpticalTitleVerdict::ALL
        .into_iter()
        .filter(|verdict| verdict.failed())
        .map(|verdict| format!("'{}'", verdict.as_str()))
        .collect::<Vec<_>>()
        .join(", ");
    let vouched = OpticalTitleVerdict::Vouched.as_str();
    format!(
        "(o.state = 'open' AND o.read_phase = 'ready'
            AND (EXISTS (
                SELECT 1 FROM disc_import_titles k WHERE k.import_id = o.import_id
                  AND k.state = 'held' AND k.reason_code IN ({copy_lost}))
            OR (CASE WHEN {evidence} THEN {differ}
                    OR o.selection_phase = '{confirmed}'
                    OR NOT EXISTS (SELECT 1 FROM optical_title_evidence n
                        WHERE n.optical_import_id = o.id)
                    OR EXISTS (SELECT 1 FROM optical_title_evidence n
                        WHERE n.optical_import_id = o.id AND n.verdict <> '{vouched}')
                ELSE o.reader_kind = '{make_mkv}' OR EXISTS (
                    SELECT 1 FROM optical_unreadable_files u WHERE u.optical_import_id = o.id) END)
            AND (o.selection_phase <> '{confirmed}' OR EXISTS (
                SELECT 1 FROM disc_import_titles d WHERE d.import_id = o.import_id
                  AND ((d.state = 'pending' AND NOT d.unreadable_accepted
                        AND CASE WHEN {evidence} THEN {differ}
                                OR {found_bad}
                                OR (NOT {found_whole} AND {unaccepted})
                            ELSE o.copy_mode <> '{titles}' AND {unaccepted} END)
                    OR (d.state = 'held' AND (
                        (d.reason_code IN ({unreadable}) AND d.reason_facts_json IS NOT NULL)
                        OR d.reason_code IN ({not_read}))))))))",
        make_mkv = OpticalReaderKind::MakeMkv.as_str(),
        titles = OpticalCopyMode::SelectedTitles.as_str(),
        confirmed = OpticalSelectionPhase::Confirmed.as_str(),
        unreadable = file_hold_codes(),
        not_read = not_read_codes(),
        copy_lost = copy_lost_codes(),
        found_bad = verdict(&format!("IN ({failed})")),
        found_whole = verdict(&format!("= '{vouched}'")),
    )
}

/// The reasons a title is held with because the copy its worker held of the
/// disc is lost, as SQL text literals: codes of a closed enum, never input.
fn copy_lost_codes() -> String {
    CopyLost::ALL
        .map(|lost| format!("'{}'", lost.code()))
        .join(", ")
}

/// The reasons a title is held with for the files it plays, as SQL text
/// literals: a closed list, never input.
pub(super) fn file_hold_codes() -> String {
    scryer_application::optical::refusal::FILE_HOLD_REASONS
        .map(|reason| format!("'{}'", reason.code()))
        .join(", ")
}

/// The reasons a title is held with because its own read did not deliver
/// it, as SQL text literals: codes of a closed enum, never input.
fn not_read_codes() -> String {
    OpticalTitleReason::ALL
        .iter()
        .map(|reason| format!("'{}'", reason.as_str()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// [`COLUMNS`] of `optical_imports o`, with the library title's name and
/// facet from `titles t`.
fn joined_columns() -> String {
    let mut columns: Vec<String> = COLUMNS
        .split(',')
        .map(|column| format!("o.{}", column.trim()))
        .collect();
    columns.push("t.name AS title_name".to_string());
    columns.push("t.facet AS title_facet".to_string());
    columns.push("qp.name AS quality_profile_name".to_string());
    columns.push("u.username AS unvouched_accepted_name".to_string());
    columns.push(unreadable_pending());
    columns.join(", ")
}

/// The import, its title, its quality profile and who accepted its read
/// ahead, if it has them, in one statement: each by its primary key.
const TITLE_JOIN: &str = "optical_imports o LEFT JOIN titles t ON t.id = o.title_id
    LEFT JOIN quality_profiles qp ON qp.id = o.quality_profile_id
    LEFT JOIN users u ON u.id = o.unvouched_accepted_by";

fn read_sql(selection: bool) -> String {
    let selection = if selection { ", selection_json" } else { "" };
    format!(
        "SELECT {COLUMNS}, {}{selection} FROM optical_imports o WHERE id = {{}}",
        unreadable_pending()
    )
}

/// The ended states, as the ended listing index names them.
const ENDED_STATES: &str = "o.state IN ('completed', 'cancelled', 'expired', 'failed')";

/// The newest open import on a drive.
const OPEN_ON_DRIVE: &str = "SELECT id, created_by, read_phase, read_paused FROM optical_imports
    WHERE state = 'open' AND worker_id = {} AND drive_id = {}
    ORDER BY created_at DESC, id DESC LIMIT 1";

const CANCEL: &str = "UPDATE optical_imports
    SET state = 'cancelled', reserved_bytes = 0, updated_at = {}
    WHERE id = {} AND state IN ('open', 'failed')";

/// Read through an open-row index; the few ids are put in order after.
const NAVIGATING_ALL: &str = "SELECT id FROM optical_imports
    WHERE state = 'open' AND read_phase = 'navigating'";

const NAVIGATING_OF_WORKER: &str = "SELECT id FROM optical_imports
    WHERE state = 'open' AND worker_id = {} AND read_phase = 'navigating' ORDER BY id";

/// The most ids one statement binds when stale navigations are ended.
const END_CHUNK: usize = 500;

/// End the navigations no task of this process still runs: on `worker`'s
/// drives, or on every drive when `worker` is `None`. They fail with `code`;
/// one that only scanned MakeMKV's titles stays open with its scan failed.
/// Returns those that were ended. Reads once, and writes only when one
/// is found.
pub(super) async fn end_stale_navigation(
    db: &StoreDatastore,
    worker: Option<&str>,
    running: &std::collections::HashSet<String>,
    code: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<Vec<EndedOpticalNavigation>> {
    let rows = match worker {
        Some(worker) => {
            SqlRuntime::fetch_all(
                db.read_exec(),
                NAVIGATING_OF_WORKER,
                &[SqlArg::Text(worker.into())],
            )
            .await?
        }
        None => SqlRuntime::fetch_all(db.read_exec(), NAVIGATING_ALL, &[]).await?,
    };
    let mut stale = rows
        .into_iter()
        .map(|row| row.text("id"))
        .filter(|id| id.as_ref().map_or(true, |id| !running.contains(id)))
        .collect::<AppResult<Vec<String>>>()?;
    stale.sort();
    if stale.is_empty() {
        return Ok(Vec::new());
    }
    let code = code.to_owned();
    SqlRuntime::run_in_transaction(db, "end_stale_optical_navigation", move |tx| {
        let stale = stale.clone();
        let code = code.clone();
        Box::pin(async move {
            let mut ended = Vec::new();
            for chunk in stale.chunks(END_CHUNK) {
                let marks = vec!["{}"; chunk.len()].join(", ");
                let sql = format!(
                    "UPDATE optical_imports
                     SET state = CASE WHEN title_scan = 'scanning' THEN state ELSE 'failed' END,
                         read_phase = CASE WHEN title_scan = 'scanning' THEN 'none'
                             ELSE 'navigation_failed' END,
                         attention_code = CASE WHEN title_scan = 'scanning' THEN NULL
                             ELSE {{}} END,
                         title_scan_code = CASE WHEN title_scan = 'scanning' THEN {{}}
                             ELSE title_scan_code END,
                         title_scan = CASE WHEN title_scan = 'scanning' THEN 'failed'
                             ELSE title_scan END,
                         updated_at = {{}}
                     WHERE id IN ({marks}) AND state = 'open' AND read_phase = 'navigating'
                     RETURNING id, state"
                );
                let mut args = vec![
                    SqlArg::Text(code.clone()),
                    SqlArg::Text(code.clone()),
                    SqlArg::Timestamp(at),
                ];
                args.extend(chunk.iter().cloned().map(SqlArg::Text));
                for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await? {
                    ended.push(EndedOpticalNavigation {
                        id: row.text("id")?,
                        still_open: row.text("state")? == OpticalImportState::Open.as_str(),
                    });
                }
            }
            ended.sort_by(|a, b| a.id.cmp(&b.id));
            Ok(ended)
        })
    })
    .await
}

/// The drive and import record of an open row a read may be started for.
fn read_target_sql() -> String {
    format!(
        "SELECT worker_id, drive_id, import_id FROM optical_imports
         WHERE id = {{}} AND state = 'open' AND {}",
        may_be_read()
    )
}

/// Let go of the titles held for files the import's earlier read could not
/// read whole, or that it did not deliver: the read that starts decides
/// about them anew.
fn release_unreadable_held() -> String {
    format!(
        "UPDATE disc_import_titles
            SET state = 'pending', job_id = NULL, reason_code = NULL, reason_facts_json = NULL,
                updated_at = {{}}
            WHERE import_id = {{}} AND state = 'held'
              AND ((reason_code IN ({}) AND reason_facts_json IS NOT NULL)
                OR reason_code IN ({}) OR reason_code IN ({}))",
        file_hold_codes(),
        not_read_codes(),
        copy_lost_codes()
    )
}

const BUSY_OTHER: &str = "SELECT id FROM optical_imports
    WHERE worker_id = {} AND drive_id = {}
      AND state = 'open' AND read_phase IN ('navigating', 'queued', 'reading')
      AND id <> {}
    LIMIT 1";

/// Take the drive again to scan MakeMKV's titles of an inspected disc whose
/// read has not started, or failed.
const START_TITLE_SCAN: &str = "UPDATE optical_imports
    SET read_phase = 'navigating', title_scan = 'scanning', title_scan_code = NULL,
        attention_code = NULL, attention_facts_json = NULL, read_paused = {},
        expires_at = {}, updated_at = {}
    WHERE id = {} AND state = 'open' AND read_phase IN ('none', 'failed')";

const TITLE_SCAN_TARGET: &str = "SELECT worker_id, drive_id FROM optical_imports
    WHERE id = {} AND state = 'open' AND read_phase IN ('none', 'failed')";

const FINISH_TITLE_SCAN: &str = "UPDATE optical_imports
    SET read_phase = 'none', title_scan = {}, title_scan_code = {}, expires_at = {},
        updated_at = {}
    WHERE id = {} AND state = 'open' AND read_phase = 'navigating' AND title_scan = 'scanning'";

/// Check the drive and take it for a scan, in one transaction.
pub(super) async fn start_title_scan(
    db: &StoreDatastore,
    id: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<OpticalTitleScanStart> {
    let id = SqlArg::Text(id.to_owned());
    SqlRuntime::run_in_transaction(db, "start_optical_title_scan", move |tx| {
        let id = id.clone();
        Box::pin(async move {
            let Some(target) = SqlRuntime::fetch_optional(
                SqlExec::Tx(tx),
                TITLE_SCAN_TARGET,
                std::slice::from_ref(&id),
            )
            .await?
            else {
                return Ok(OpticalTitleScanStart::NotReady);
            };
            let busy = SqlRuntime::fetch_optional(
                SqlExec::Tx(tx),
                BUSY_OTHER,
                &[
                    SqlArg::Text(target.text("worker_id")?),
                    SqlArg::Text(target.text("drive_id")?),
                    id.clone(),
                ],
            )
            .await?;
            if busy.is_some() {
                return Ok(OpticalTitleScanStart::DriveBusy);
            }
            let started = SqlRuntime::execute(
                SqlExec::Tx(tx),
                START_TITLE_SCAN,
                &[
                    SqlArg::Bool(false),
                    SqlArg::Timestamp(optical_copy_expires_at(at)),
                    SqlArg::Timestamp(at),
                    id,
                ],
            )
            .await?;
            Ok(if started == 1 {
                OpticalTitleScanStart::Started
            } else {
                OpticalTitleScanStart::NotReady
            })
        })
    })
    .await
}

/// Let go of the drive a scan held: its titles are known, or `failed` says
/// why not. Returns whether the scan was still the import's.
pub(super) async fn finish_title_scan(
    db: &StoreDatastore,
    id: &str,
    failed: Option<&str>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let scan = if failed.is_some() {
        OpticalTitleScan::Failed
    } else {
        OpticalTitleScan::Ready
    };
    let changed = SqlRuntime::execute_write(
        db,
        "finish_optical_title_scan",
        FINISH_TITLE_SCAN,
        vec![
            SqlArg::Text(scan.as_str().into()),
            SqlArg::OptText(failed.map(str::to_owned)),
            SqlArg::Timestamp(optical_copy_expires_at(at)),
            SqlArg::Timestamp(at),
            SqlArg::Text(id.to_owned()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

/// What every open read still holds of its reservation.
const RESERVED: &str = "SELECT CAST(COALESCE(SUM(
        CASE WHEN reserved_bytes > received_bytes THEN reserved_bytes - received_bytes ELSE 0 END
    ), 0) AS BIGINT) AS held
    FROM optical_imports
    WHERE state = 'open' AND reserved_bytes > 0 AND id <> {}";

/// Queue a read, run after [`read_target_sql`] in the same transaction, which
/// checked the phase. What an earlier read left ready is kept beside it: its
/// files are replaced only once this read has delivered its own.
const QUEUE: &str = "UPDATE optical_imports
    SET earlier_read_job_id = CASE WHEN read_phase = 'ready' THEN read_job_id END,
        earlier_copy_mode = CASE WHEN read_phase = 'ready' THEN copy_mode END,
        earlier_received_bytes = CASE WHEN read_phase = 'ready' THEN received_bytes END,
        earlier_read_total_bytes = CASE WHEN read_phase = 'ready' THEN read_total_bytes END,
        earlier_disc_place = CASE WHEN read_phase = 'ready' THEN disc_place END,
        earlier_upload_reason = CASE WHEN read_phase = 'ready' THEN upload_reason END,
        earlier_read_kept = {},
        read_phase = 'queued', read_job_id = {}, reserved_bytes = {}, received_bytes = {},
        reader_read_bytes = NULL, reader_total_bytes = NULL, reader_phase = NULL,
        reader_running = NULL, read_detail = NULL,
        read_cause_json = NULL,
        attention_code = NULL, attention_facts_json = NULL, attempt = 0,
        read_paused = {}, read_attempt = 1, read_finished_files = 0, read_total_files = 0,
        read_failure = NULL, read_retry_at = NULL,
        title_id = {}, library_id = {}, quality_profile_id = {}, copy_mode = {},
        disc_place = {}, upload_reason = {}, read_total_bytes = {},
        start_waiting_by = NULL, start_waiting_at = NULL, start_waiting_mode = NULL,
        expires_at = {}, updated_at = {}
    WHERE id = {} AND state = 'open' AND read_phase IN ('none', 'failed', 'ready')";

const CHANGE: &str = "UPDATE optical_imports
    SET state = {}, read_phase = {}, attention_code = {}, attention_facts_json = NULL,
        attempt = {}, received_bytes = {}, reader_read_bytes = {}, reader_total_bytes = {},
        reader_phase = {}, reader_running = {},
        disc_eject = NULL, disc_eject_code = NULL, earlier_read_kept = {},
        earlier_copy_mode = CASE WHEN {} THEN NULL ELSE earlier_copy_mode END,
        read_total_bytes = CASE WHEN {} THEN NULL ELSE read_total_bytes END,
        reserved_bytes = CASE WHEN {} THEN 0 ELSE reserved_bytes END,
        read_paused = {}, read_attempt = {}, read_finished_files = {}, read_total_files = {},
        read_failure = {}, read_retry_at = {},
        expires_at = {}, updated_at = {}
    WHERE id = {} AND read_job_id = {} AND state = 'open'";

/// Go back to the ready read that the current one was started over, where
/// `read` says the current one ends. Its files were never touched.
fn restore_earlier(read: &str) -> String {
    format!(
        "UPDATE optical_imports
         SET read_phase = 'ready', read_job_id = earlier_read_job_id,
             copy_mode = earlier_copy_mode,
             disc_place = COALESCE(earlier_disc_place, 'scryer'),
             upload_reason = earlier_upload_reason,
             earlier_disc_place = NULL, earlier_upload_reason = NULL,
             received_bytes = COALESCE(earlier_received_bytes, 0),
             read_total_bytes = earlier_read_total_bytes, earlier_read_total_bytes = NULL,
             reader_read_bytes = NULL, reader_total_bytes = NULL, reader_phase = NULL,
             reader_running = NULL, earlier_read_job_id = NULL, earlier_copy_mode = NULL,
             earlier_received_bytes = NULL, earlier_read_kept = {{}},
             attention_code = {{}}, attention_facts_json = NULL,
             disc_eject = NULL, disc_eject_code = NULL, reserved_bytes = 0,
             read_paused = {{}}, read_failure = COALESCE({{}}, read_failure),
             read_retry_at = NULL,
             expires_at = {{}}, updated_at = {{}}
         WHERE {read} AND state = 'open' AND earlier_copy_mode IS NOT NULL"
    )
}

/// The values of [`restore_earlier`] before those of its condition. A read
/// that failed with `code` is told of beside the one kept.
fn restore_args(
    code: Option<String>,
    failure: Option<OpticalReadFailure>,
    at: chrono::DateTime<chrono::Utc>,
) -> Vec<SqlArg> {
    vec![
        SqlArg::Bool(code.is_some()),
        SqlArg::OptText(code),
        SqlArg::Bool(false),
        SqlArg::OptText(failure.map(|failure| failure.as_str().to_owned())),
        SqlArg::Timestamp(optical_copy_expires_at(at)),
        SqlArg::Timestamp(at),
    ]
}

/// The one read a change is about.
const THIS_READ: &str = "id = {} AND read_job_id = {}";

const UNQUEUE: &str = "UPDATE optical_imports
    SET read_phase = 'none', read_job_id = NULL, reserved_bytes = 0, received_bytes = 0,
        read_total_bytes = NULL, read_attempt = 0, read_finished_files = 0, read_total_files = 0,
        expires_at = {}, updated_at = {}
    WHERE id = {} AND read_job_id = {} AND state = 'open'";

/// Take back a read whose job was never queued.
pub(super) async fn unqueue_read(
    db: &StoreDatastore,
    id: &str,
    job_id: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let read = [SqlArg::Text(id.into()), SqlArg::Text(job_id.into())];
    SqlRuntime::run_in_transaction(db, "unqueue_optical_read", move |tx| {
        let read = read.clone();
        Box::pin(async move {
            let mut args = restore_args(None, None, at);
            args.extend(read.clone());
            let restore = restore_earlier(THIS_READ);
            if SqlRuntime::execute(SqlExec::Tx(tx), &restore, &args).await? == 1 {
                return Ok(true);
            }
            let mut args = vec![
                SqlArg::Timestamp(optical_copy_expires_at(at)),
                SqlArg::Timestamp(at),
            ];
            args.extend(read);
            Ok(SqlRuntime::execute(SqlExec::Tx(tx), UNQUEUE, &args).await? == 1)
        })
    })
    .await
}

/// An import with no copy job open: its folder is the source of those
/// copies. A title waiting for its copy to be queued does not keep it.
macro_rules! no_title_copying {
    () => {
        "(optical_imports.import_id IS NULL OR NOT EXISTS (
        SELECT 1 FROM transcode_jobs j
        WHERE j.import_id = optical_imports.import_id
          AND j.state IN ('queued', 'running', 'paused', 'assembling')))"
    };
}
const NO_TITLE_COPYING: &str = no_title_copying!();

const LAPSED: &str = concat!(
    "SELECT id FROM optical_imports
    WHERE state = 'open' AND expires_at < {}
      AND read_phase NOT IN ('navigating', 'queued', 'reading')
      AND ",
    no_title_copying!(),
    "
    ORDER BY expires_at, id LIMIT 500"
);

const READY: &str = "SELECT id, read_job_id, copy_mode, disc_place FROM optical_imports
    WHERE state = 'open' AND read_phase = 'ready'";

fn byte_arg(bytes: u64) -> AppResult<SqlArg> {
    Ok(SqlArg::I64(
        i64::try_from(bytes).map_err(|_| invalid("size"))?,
    ))
}

fn opt_byte_arg(bytes: Option<u64>) -> AppResult<SqlArg> {
    Ok(SqlArg::OptI64(
        bytes
            .map(|bytes| i64::try_from(bytes).map_err(|_| invalid("size")))
            .transpose()?,
    ))
}

/// Check the drive and the space and take both, in one transaction.
pub(super) async fn queue_read(
    db: &StoreDatastore,
    reservation: &OpticalReadReservation,
) -> AppResult<OpticalReadQueued> {
    let reservation = reservation.clone();
    let required = byte_arg(reservation.required_bytes)?;
    let received = byte_arg(reservation.held_bytes)?;
    let chosen = opt_byte_arg(reservation.chosen_bytes)?;
    SqlRuntime::run_in_transaction(db, "queue_optical_read", move |tx| {
        let reservation = reservation.clone();
        let required = required.clone();
        let received = received.clone();
        let chosen = chosen.clone();
        Box::pin(async move {
            let id = SqlArg::Text(reservation.id.clone());
            let Some(target) = SqlRuntime::fetch_optional(
                SqlExec::Tx(tx),
                &read_target_sql(),
                std::slice::from_ref(&id),
            )
            .await?
            else {
                return Ok(OpticalReadQueued::NotReady);
            };
            let busy = SqlRuntime::fetch_optional(
                SqlExec::Tx(tx),
                BUSY_OTHER,
                &[
                    SqlArg::Text(target.text("worker_id")?),
                    SqlArg::Text(target.text("drive_id")?),
                    id.clone(),
                ],
            )
            .await?;
            if busy.is_some() {
                return Ok(OpticalReadQueued::DriveBusy);
            }
            let held =
                SqlRuntime::fetch_optional(SqlExec::Tx(tx), RESERVED, std::slice::from_ref(&id))
                    .await?
                    .map(|row| row.i64("held"))
                    .transpose()?
                    .unwrap_or(0);
            let available = reservation
                .free_bytes
                .saturating_sub(u64::try_from(held).unwrap_or(0));
            let needed = reservation
                .required_bytes
                .saturating_sub(reservation.held_bytes);
            if available < needed {
                return Ok(OpticalReadQueued::Short {
                    required: needed,
                    available,
                });
            }
            let queued = SqlRuntime::execute(
                SqlExec::Tx(tx),
                QUEUE,
                &[
                    SqlArg::Bool(false),
                    SqlArg::Text(reservation.job_id.clone()),
                    required,
                    received,
                    SqlArg::Bool(false),
                    SqlArg::Text(reservation.title_id.clone()),
                    SqlArg::Text(reservation.library_id.clone()),
                    SqlArg::Text(reservation.quality_profile_id.clone()),
                    SqlArg::Text(reservation.copy_mode.as_str().into()),
                    SqlArg::Text(reservation.disc_place.place.as_str().into()),
                    SqlArg::OptText(
                        reservation
                            .disc_place
                            .upload_reason
                            .map(|reason| reason.as_str().to_owned()),
                    ),
                    chosen,
                    SqlArg::Timestamp(optical_copy_expires_at(reservation.at)),
                    SqlArg::Timestamp(reservation.at),
                    id,
                ],
            )
            .await?;
            if queued != 1 {
                return Ok(OpticalReadQueued::NotReady);
            }
            if let Some(answers) = &reservation.answers {
                give_answers(tx, &reservation.id, answers, reservation.at).await?;
            }
            if let Some(import_id) = target.opt_text("import_id")? {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    &release_unreadable_held(),
                    &[SqlArg::Timestamp(reservation.at), SqlArg::Text(import_id)],
                )
                .await?;
            }
            Ok(OpticalReadQueued::Queued)
        })
    })
    .await
}

const GIVE_ANSWERS: &str = "UPDATE optical_imports
    SET unvouched_accepted_by = {}, unvouched_accepted_at = {}, unvouched_declined = {},
        existing_files = {},
        updated_at = {}
    WHERE id = {} AND state = 'open'";

/// Replace the open import's answers with `answers`, in the caller's
/// transaction. Returns whether the import took them.
pub(super) async fn give_answers(
    tx: &mut SqlTx<'_>,
    id: &str,
    answers: &OpticalAnswersGiven,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let changed = SqlRuntime::execute(
        SqlExec::Tx(tx),
        GIVE_ANSWERS,
        &[
            SqlArg::OptText(answers.accept_unvouched.then(|| answers.by.clone())),
            SqlArg::OptTimestamp(answers.accept_unvouched.then_some(at)),
            SqlArg::Bool(!answers.accept_unvouched),
            SqlArg::OptText(
                answers
                    .existing_files
                    .map(|choice| choice.as_str().to_owned()),
            ),
            SqlArg::Timestamp(at),
            SqlArg::Text(id.to_owned()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

pub(super) async fn change_read(
    db: &StoreDatastore,
    change: &OpticalReadChange,
) -> AppResult<bool> {
    if change.state == OpticalImportState::Open
        && matches!(
            change.read_phase,
            OpticalReadPhase::Failed | OpticalReadPhase::Paused | OpticalReadPhase::None
        )
    {
        let mut args = restore_args(
            change.attention_code.clone(),
            change.attempts.last_failure,
            change.at,
        );
        args.push(SqlArg::Text(change.id.clone()));
        args.push(SqlArg::Text(change.job_id.clone()));
        let restored = SqlRuntime::execute_write(
            db,
            "restore_earlier_optical_read",
            &restore_earlier(THIS_READ),
            args,
        )
        .await?;
        if restored == 1 {
            return Ok(true);
        }
    }
    let (phase, paused) = stored_phase(change.read_phase);
    let attempts = change.attempts;
    let changed = SqlRuntime::execute_write(
        db,
        "change_optical_read",
        CHANGE,
        vec![
            SqlArg::Text(change.state.as_str().into()),
            SqlArg::Text(phase.into()),
            SqlArg::OptText(change.attention_code.clone()),
            SqlArg::I64(i64::from(change.attempt)),
            byte_arg(change.received_bytes)?,
            opt_byte_arg(change.reader_progress.map(|progress| progress.read_bytes))?,
            opt_byte_arg(change.reader_progress.map(|progress| progress.total_bytes))?,
            SqlArg::OptText(
                change
                    .reader_progress
                    .map(|progress| progress.phase.as_str().to_owned()),
            ),
            SqlArg::OptText(
                change
                    .reader_progress
                    .and_then(|progress| progress.reader)
                    .map(|reader| reader.as_str().to_owned()),
            ),
            SqlArg::Bool(false),
            // A read that is ready stands in no other's place.
            SqlArg::Bool(change.read_phase == OpticalReadPhase::Ready),
            // With the read taken back, the disc's own size counts again.
            SqlArg::Bool(change.read_phase == OpticalReadPhase::None),
            SqlArg::Bool(change.release_reservation),
            SqlArg::Bool(paused),
            SqlArg::I64(i64::from(attempts.attempt)),
            SqlArg::I64(i64::from(attempts.finished_files)),
            SqlArg::I64(i64::from(attempts.total_files)),
            SqlArg::OptText(
                attempts
                    .last_failure
                    .map(|failure| failure.as_str().to_owned()),
            ),
            SqlArg::OptTimestamp(attempts.retry_at),
            SqlArg::Timestamp(optical_copy_expires_at(change.at)),
            SqlArg::Timestamp(change.at),
            SqlArg::Text(change.id.clone()),
            SqlArg::Text(change.job_id.clone()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

/// Keep that a failed read left more bytes than its last run told.
const NOTE_READ_HELD: &str = "UPDATE optical_imports SET received_bytes = {}, updated_at = {}
    WHERE id = {} AND read_job_id = {} AND state = 'open' AND read_phase = 'failed'
      AND received_bytes < {}";

pub(super) async fn note_read_held(
    db: &StoreDatastore,
    id: &str,
    job_id: &str,
    held_bytes: u64,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let held = byte_arg(held_bytes)?;
    let changed = SqlRuntime::execute_write(
        db,
        "note_optical_read_held",
        NOTE_READ_HELD,
        vec![
            held.clone(),
            SqlArg::Timestamp(at),
            SqlArg::Text(id.to_owned()),
            SqlArg::Text(job_id.to_owned()),
            held,
        ],
    )
    .await?;
    Ok(changed == 1)
}

/// Keep what became of the disc of an open import whose read ended with
/// every file. A disc that was ejected stays so: a second eject refused
/// meanwhile does not take it back.
const NOTE_DISC_EJECT: &str = "UPDATE optical_imports
    SET disc_eject = {}, disc_eject_code = {}, updated_at = {}
    WHERE id = {} AND state = 'open' AND read_phase = 'ready'
      AND (disc_eject IS NULL OR disc_eject <> 'ejected')";

pub(super) async fn note_disc_eject(
    db: &StoreDatastore,
    id: &str,
    eject: OpticalDiscEject,
    code: Option<OpticalEjectCode>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let changed = SqlRuntime::execute_write(
        db,
        "note_optical_disc_eject",
        NOTE_DISC_EJECT,
        vec![
            SqlArg::Text(eject.as_str().into()),
            SqlArg::OptText(code.map(|code| code.as_str().to_owned())),
            SqlArg::Timestamp(at),
            SqlArg::Text(id.to_owned()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

/// How fetching the menu ahead of the read ended, while the import is open.
const NOTE_MENU_FETCH: &str = "UPDATE optical_imports
    SET menu_fetch = {}, updated_at = {}
    WHERE id = {} AND state = 'open'";

pub(super) async fn note_menu_fetch(
    db: &StoreDatastore,
    id: &str,
    outcome: OpticalMenuFetch,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let changed = SqlRuntime::execute_write(
        db,
        "note_optical_menu_fetch",
        NOTE_MENU_FETCH,
        vec![
            SqlArg::Text(outcome.as_str().into()),
            SqlArg::Timestamp(at),
            SqlArg::Text(id.to_owned()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

/// What the pass tells of the files an import has: the current read's, once
/// no earlier read's stand in their place.
const NOTE_REPORT: &str = "UPDATE optical_imports SET reader_kind = {},
    readers_tried_json = {}, hashes_unverified = {}, read_detail = {},
    read_cause_json = {}, earlier_read_job_id = NULL, earlier_copy_mode = NULL,
    earlier_disc_place = NULL, earlier_upload_reason = NULL,
    earlier_received_bytes = NULL, earlier_read_total_bytes = NULL, updated_at = {}
    WHERE read_job_id = {} AND state = 'open'
    RETURNING id, import_id";

/// What a pass that delivered nothing tells of itself, over an earlier read
/// whose files still are the import's.
const NOTE_PASS_OVER_EARLIER: &str = "UPDATE optical_imports SET
    readers_tried_json = {}, read_detail = {}, read_cause_json = {}, updated_at = {}
    WHERE read_job_id = {} AND state = 'open' AND earlier_copy_mode IS NOT NULL";

/// What a pass that names no reader tells: how it ended. What was said of
/// the disc's files stands unless it delivered them: then its files take the
/// place of an earlier read's, whose reader is not theirs, and hashes it
/// could not verify are told of too.
const NOTE_PASS_WITHOUT_READER: &str = "UPDATE optical_imports SET
    read_detail = {}, read_cause_json = {},
    reader_kind = CASE WHEN {} AND earlier_copy_mode IS NOT NULL THEN NULL ELSE reader_kind END,
    hashes_unverified = (hashes_unverified OR {}),
    earlier_read_job_id = CASE WHEN {} THEN NULL ELSE earlier_read_job_id END,
    earlier_copy_mode = CASE WHEN {} THEN NULL ELSE earlier_copy_mode END,
    earlier_received_bytes = CASE WHEN {} THEN NULL ELSE earlier_received_bytes END,
    updated_at = {}
    WHERE read_job_id = {} AND state = 'open'
    RETURNING id, import_id";

/// Take back what the operator accepted of an earlier read, for the titles
/// that are not in the library yet: this read's files may be damaged where
/// those were not.
const CLEAR_ACCEPTED: &str = "UPDATE disc_import_titles
    SET unreadable_accepted = {}, unreadable_accepted_by = NULL,
        unreadable_accepted_at = NULL, updated_at = {}
    WHERE import_id = {} AND state <> 'placed' AND unreadable_accepted";

/// Keep what the worker said of the read job's pass on the open import it
/// reads.
pub(super) async fn note_read_report(
    db: &StoreDatastore,
    job_id: &str,
    report: &OpticalReadReport,
    delivered: bool,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let tried = scryer_codec::json::to_string(&report.tried)
        .map_err(|error| AppError::Repository(format!("encoding readers tried: {error}")))?;
    let cause = cause_json(report.cause.as_ref())?;
    let over_earlier = vec![
        SqlArg::Text(tried.clone()),
        SqlArg::OptText(report.detail.clone()),
        SqlArg::OptText(cause.clone()),
        SqlArg::Timestamp(at),
        SqlArg::Text(job_id.into()),
    ];
    let read_the_disc = report.read_the_disc();
    let without_reader = vec![
        SqlArg::OptText(report.detail.clone()),
        SqlArg::OptText(cause.clone()),
        SqlArg::Bool(delivered),
        SqlArg::Bool(delivered && report.hashes_unverified),
        SqlArg::Bool(delivered),
        SqlArg::Bool(delivered),
        SqlArg::Bool(delivered),
        SqlArg::Timestamp(at),
        SqlArg::Text(job_id.into()),
    ];
    let args = vec![
        SqlArg::OptText(report.reader.map(|reader| reader.as_str().to_owned())),
        SqlArg::Text(tried),
        SqlArg::Bool(report.hashes_unverified),
        SqlArg::OptText(report.detail.clone()),
        SqlArg::OptText(cause),
        SqlArg::Timestamp(at),
        SqlArg::Text(job_id.into()),
    ];
    // The files the read could not read whole replace the import's earlier
    // set in the same unit of work, so the titles are held on this read's
    // files alone. The set is at most one row per stream file of the disc.
    // What a pass that delivered every file tells is the whole set, also
    // when it did not read the disc.
    let unreadable = std::sync::Arc::new(report.unreadable.clone());
    // What was found of the bytes is of the same files, and goes with them.
    let evidence = std::sync::Arc::new(report.evidence.clone());
    let job_id = job_id.to_owned();
    SqlRuntime::run_in_transaction(db, "note_optical_read_report", move |tx| {
        let args = args.clone();
        let over_earlier = over_earlier.clone();
        let without_reader = without_reader.clone();
        let unreadable = unreadable.clone();
        let evidence = evidence.clone();
        let job_id = job_id.clone();
        Box::pin(async move {
            if !delivered
                && read_the_disc
                && SqlRuntime::execute(SqlExec::Tx(tx), NOTE_PASS_OVER_EARLIER, &over_earlier)
                    .await?
                    == 1
            {
                return Ok(true);
            }
            let (note, args) = if read_the_disc {
                (NOTE_REPORT, &args)
            } else {
                (NOTE_PASS_WITHOUT_READER, &without_reader)
            };
            let Some(row) = SqlRuntime::fetch_optional(SqlExec::Tx(tx), note, args).await? else {
                return Ok(false);
            };
            if !read_the_disc && !delivered {
                return Ok(true);
            }
            let import = row.text("id")?;
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                CLEAR_UNREADABLE,
                std::slice::from_ref(&SqlArg::Text(import.clone())),
            )
            .await?;
            super::optical_read_evidence::replace(tx, &import, &job_id, evidence.as_ref().as_ref())
                .await?;
            if let Some(import_id) = row.opt_text("import_id")? {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    CLEAR_ACCEPTED,
                    &[
                        SqlArg::Bool(false),
                        SqlArg::Timestamp(at),
                        SqlArg::Text(import_id),
                    ],
                )
                .await?;
            }
            for chunk in unreadable.chunks(UNREADABLE_CHUNK) {
                let marks = vec!["({}, {}, {}, {})"; chunk.len()].join(", ");
                let sql = format!(
                    "INSERT INTO optical_unreadable_files
                     (optical_import_id, path, unreadable_bytes, doubt) VALUES {marks}
                     ON CONFLICT (optical_import_id, path) DO NOTHING"
                );
                let mut args = Vec::with_capacity(chunk.len() * 4);
                for file in chunk {
                    args.push(SqlArg::Text(import.clone()));
                    args.push(SqlArg::Text(file.path.clone()));
                    args.push(SqlArg::OptI64(
                        file.bytes
                            .map(|bytes| i64::try_from(bytes).unwrap_or(i64::MAX)),
                    ));
                    args.push(SqlArg::Text(file.doubt.as_str().to_owned()));
                }
                SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
            }
            Ok(true)
        })
    })
    .await
}

const CLEAR_UNREADABLE: &str = "DELETE FROM optical_unreadable_files WHERE optical_import_id = {}";

/// Rows per statement when writing a read's unreadable files: four binds
/// each, well under either engine's bind limit.
const UNREADABLE_CHUNK: usize = 500;

const UNREADABLE_FILES: &str = "SELECT path, unreadable_bytes, doubt FROM optical_unreadable_files
    WHERE optical_import_id = {} ORDER BY path LIMIT {}";

/// The most unreadable files one import can have: the most files a disc
/// read may name to its worker.
const MAX_UNREADABLE_FILES: usize = 100_000;

/// The stream files the last read of `optical_id` delivered that are not
/// known whole, in path order. Served by the table's
/// primary key. More than [`MAX_UNREADABLE_FILES`] is an error, never a
/// shortened list: a title that plays one left out would be placed.
pub(super) async fn unreadable_files(
    db: &StoreDatastore,
    optical_id: &str,
) -> AppResult<Vec<OpticalUnreadableFile>> {
    unreadable_files_up_to(db, optical_id, MAX_UNREADABLE_FILES).await
}

async fn unreadable_files_up_to(
    db: &StoreDatastore,
    optical_id: &str,
    most: usize,
) -> AppResult<Vec<OpticalUnreadableFile>> {
    let rows = SqlRuntime::fetch_all(
        db.read_exec(),
        UNREADABLE_FILES,
        &[
            SqlArg::Text(optical_id.to_owned()),
            SqlArg::I64(i64::try_from(most).unwrap_or(i64::MAX - 1) + 1),
        ],
    )
    .await?;
    if rows.len() > most {
        return Err(AppError::Repository(format!(
            "an optical import has more than {most} unreadable files"
        )));
    }
    rows.into_iter()
        .map(|row| {
            Ok(OpticalUnreadableFile {
                path: row.text("path")?,
                bytes: row
                    .opt_i64("unreadable_bytes")?
                    .and_then(|bytes| u64::try_from(bytes).ok()),
                doubt: OpticalFileDoubt::parse(&row.text("doubt")?)
                    .ok_or_else(|| invalid("file doubt"))?,
            })
        })
        .collect()
}

pub(super) async fn expire(
    db: &StoreDatastore,
    now: chrono::DateTime<chrono::Utc>,
    code: &str,
) -> AppResult<Vec<String>> {
    let lapsed = SqlRuntime::fetch_all(db.read_exec(), LAPSED, &[SqlArg::Timestamp(now)])
        .await?
        .into_iter()
        .map(|row| row.text("id"))
        .collect::<AppResult<Vec<String>>>()?;
    if lapsed.is_empty() {
        return Ok(lapsed);
    }
    let code = code.to_owned();
    SqlRuntime::run_in_transaction(db, "expire_optical_imports", move |tx| {
        let lapsed = lapsed.clone();
        let code = code.clone();
        Box::pin(async move {
            let marks = vec!["{}"; lapsed.len()].join(", ");
            let sql = format!(
                "UPDATE optical_imports
                 SET state = 'expired', attention_code = {{}}, reserved_bytes = 0, updated_at = {{}}
                 WHERE id IN ({marks}) AND state = 'open' AND expires_at < {{}}
                   AND read_phase NOT IN ('navigating', 'queued', 'reading')
                   AND {NO_TITLE_COPYING}
                 RETURNING id"
            );
            let mut args = vec![SqlArg::Text(code), SqlArg::Timestamp(now)];
            args.extend(lapsed.into_iter().map(SqlArg::Text));
            args.push(SqlArg::Timestamp(now));
            let mut ended = Vec::new();
            for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await? {
                ended.push(row.text("id")?);
            }
            Ok(ended)
        })
    })
    .await
}

/// An import whose read is queued, reading or waiting for its disc with no
/// read job open.
macro_rules! read_without_job {
    () => {
        "state = 'open' AND read_phase IN ('queued', 'reading', 'held_for_disc')
      AND (read_job_id IS NULL OR NOT EXISTS (
        SELECT 1 FROM transcode_jobs j
        WHERE j.id = optical_imports.read_job_id
          AND j.state IN ('queued', 'running', 'paused', 'assembling')))"
    };
}

const READS_WITHOUT_JOB: &str = concat!(
    "SELECT id FROM optical_imports WHERE ",
    read_without_job!(),
    " ORDER BY created_at, id LIMIT 500"
);

pub(super) async fn reads_without_job(db: &StoreDatastore) -> AppResult<Vec<String>> {
    SqlRuntime::fetch_all(db.read_exec(), READS_WITHOUT_JOB, &[])
        .await?
        .into_iter()
        .map(|row| row.text("id"))
        .collect()
}

/// Fail the reads of `ids` that still have no read job open, with `code`,
/// and end their reservations. Returns those it failed.
pub(super) async fn fail_reads_without_job(
    db: &StoreDatastore,
    ids: &[String],
    code: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<Vec<String>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let marks = vec!["{}"; ids.len()].join(", ");
    let sql = format!(
        "UPDATE optical_imports
         SET read_phase = 'failed', attention_code = {{}}, attention_facts_json = NULL,
             reserved_bytes = 0, received_bytes = 0, reader_read_bytes = NULL,
             reader_total_bytes = NULL, reader_phase = NULL,
             reader_running = NULL, read_paused = {{}},
             read_retry_at = NULL, updated_at = {{}}
         WHERE id IN ({marks}) AND {}
         RETURNING id",
        read_without_job!()
    );
    let restore = format!(
        "{} RETURNING id",
        restore_earlier(&format!("id IN ({marks}) AND {}", read_without_job!()))
    );
    let named = || ids.iter().cloned().map(SqlArg::Text);
    let mut args = vec![
        SqlArg::Text(code.to_owned()),
        SqlArg::Bool(false),
        SqlArg::Timestamp(at),
    ];
    args.extend(named());
    let mut kept = restore_args(Some(code.to_owned()), None, at);
    kept.extend(named());
    let mut failed =
        SqlRuntime::run_in_transaction(db, "fail_optical_reads_without_job", move |tx| {
            let statements = [(restore.clone(), kept.clone()), (sql.clone(), args.clone())];
            Box::pin(async move {
                let mut changed = Vec::new();
                for (sql, args) in &statements {
                    for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), sql, args).await? {
                        changed.push(row.text("id")?);
                    }
                }
                Ok(changed)
            })
        })
        .await?;
    failed.sort();
    Ok(failed)
}

pub(super) async fn ready(db: &StoreDatastore) -> AppResult<Vec<ReadyOpticalImport>> {
    let mut ready = SqlRuntime::fetch_all(db.read_exec(), READY, &[])
        .await?
        .into_iter()
        .map(|row| {
            Ok(ReadyOpticalImport {
                id: row.text("id")?,
                read_job_id: row.opt_text("read_job_id")?,
                copy_mode: OpticalCopyMode::parse(&row.text("copy_mode")?)
                    .ok_or_else(|| invalid("copy mode"))?,
                disc_place: disc_place(&row)?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    ready.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(ready)
}

/// The most folder ids one statement asks about; a longer list is asked in
/// chunks of this many.
const ENDED_AMONG_CHUNK: usize = 500;

/// Of `ids`, those whose import has ended, sorted: each read by its primary
/// key. An id no row has is not among them.
pub(super) async fn ended_among(db: &StoreDatastore, ids: &[String]) -> AppResult<Vec<String>> {
    let mut ended = Vec::new();
    for chunk in ids.chunks(ENDED_AMONG_CHUNK) {
        let marks = vec!["{}"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT o.id FROM optical_imports o WHERE o.id IN ({marks}) AND {ENDED_STATES}"
        );
        let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
        for row in SqlRuntime::fetch_all(db.read_exec(), &sql, &args).await? {
            ended.push(row.text("id")?);
        }
    }
    ended.sort();
    Ok(ended)
}

pub(super) async fn busy(db: &StoreDatastore, worker: &str, drive: &str) -> AppResult<bool> {
    Ok(SqlRuntime::fetch_optional(
        db.read_exec(),
        BUSY,
        &[SqlArg::Text(worker.into()), SqlArg::Text(drive.into())],
    )
    .await?
    .is_some())
}

pub(super) fn invalid(field: &str) -> AppError {
    AppError::Repository(format!("invalid optical inspection {field}"))
}

pub(super) async fn create(db: &StoreDatastore, row: &OpticalImport) -> AppResult<bool> {
    if row.state != OpticalImportState::Open
        || row.read_phase != OpticalReadPhase::Navigating
        || row.selection_phase != OpticalSelectionPhase::Awaiting
        || row.import_id.is_some()
        || row.selection_json.is_some()
    {
        return Err(invalid("initial state"));
    }
    let generation = row
        .drive_generation
        .map(i64::try_from)
        .transpose()
        .map_err(|_| invalid("drive generation"))?;
    let inserted = SqlRuntime::execute_write(
        db,
        "create_optical_import",
        CREATE,
        vec![
            SqlArg::Text(row.id.clone()),
            SqlArg::Text(row.created_by.clone()),
            SqlArg::Text(row.worker_id.clone()),
            SqlArg::Text(row.drive_id.clone()),
            SqlArg::OptText(row.disc_label.clone()),
            SqlArg::Timestamp(row.expires_at),
            SqlArg::Timestamp(row.created_at),
            SqlArg::Timestamp(row.updated_at),
            SqlArg::OptI64(generation),
            SqlArg::OptTimestamp(generation.map(|_| row.created_at)),
        ],
    )
    .await?;
    Ok(inserted == 1)
}

/// A read's or an inspection's cause as `read_cause_json` keeps it.
fn cause_json(cause: Option<&scryer_domain::OpticalReadCause>) -> AppResult<Option<String>> {
    cause
        .map(scryer_codec::json::to_string)
        .transpose()
        .map_err(|error| AppError::Repository(format!("encoding a read's cause: {error}")))
}

pub(super) async fn finish(db: &StoreDatastore, row: &OpticalImport) -> AppResult<bool> {
    if !matches!(
        (row.state, row.read_phase),
        (
            OpticalImportState::Open,
            OpticalReadPhase::None | OpticalReadPhase::NavigationFailed
        ) | (
            OpticalImportState::Failed,
            OpticalReadPhase::NavigationFailed
        )
    ) {
        return Err(invalid("navigation result"));
    }
    if let Some(selection) = &row.selection_json {
        if selection.len() > MAX_OPTICAL_SELECTION_BYTES {
            return Err(AppError::validation_refused(
                scryer_application::optical::refusal::OpticalReason::SelectionTooLarge,
                "Disc selection exceeds the 1 MiB limit.",
            ));
        }
        scryer_codec::json::from_str::<serde::de::IgnoredAny>(selection)
            .map_err(|_| invalid("selection"))?;
    }
    let changed = SqlRuntime::execute_write(
        db,
        "finish_optical_navigation",
        FINISH,
        vec![
            SqlArg::OptText(row.disc_fingerprint.clone()),
            SqlArg::OptText(row.disc_label.clone()),
            SqlArg::OptText(row.disc_type.map(|t| t.as_str().to_owned())),
            SqlArg::Text(row.state.as_str().into()),
            SqlArg::Text(row.read_phase.as_str().into()),
            SqlArg::OptText(row.attention_code.clone()),
            SqlArg::I64(i64::try_from(row.total_bytes).map_err(|_| invalid("size"))?),
            SqlArg::OptText(row.selection_json.clone()),
            SqlArg::OptText(row.read_detail.clone()),
            SqlArg::OptText(cause_json(row.read_cause.as_ref())?),
            SqlArg::Timestamp(row.expires_at),
            SqlArg::Timestamp(row.updated_at),
            SqlArg::Text(row.id.clone()),
            SqlArg::Text(row.worker_id.clone()),
            SqlArg::Text(row.drive_id.clone()),
            SqlArg::Text(row.created_by.clone()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

pub(super) async fn get(db: &StoreDatastore, id: &str) -> AppResult<Option<OpticalImport>> {
    SqlRuntime::fetch_optional(db.read_exec(), &read_sql(true), &[SqlArg::Text(id.into())])
        .await?
        .map(|row| decode(row, true))
        .transpose()
}

/// One import without its selection.
pub(super) async fn summary(db: &StoreDatastore, id: &str) -> AppResult<Option<OpticalImport>> {
    let sql = format!(
        "SELECT {} FROM {TITLE_JOIN} WHERE o.id = {{}}",
        joined_columns()
    );
    SqlRuntime::fetch_optional(db.read_exec(), &sql, &[SqlArg::Text(id.into())])
        .await?
        .map(decode_titled)
        .transpose()
}

/// The optical import whose import record is `import_id`, as its changes are
/// announced.
pub(super) async fn of_record(
    db: &StoreDatastore,
    import_id: &str,
) -> AppResult<Option<scryer_application::optical::OpticalImportChanged>> {
    SqlRuntime::fetch_optional(
        db.read_exec(),
        OF_RECORD,
        &[SqlArg::Text(import_id.to_owned())],
    )
    .await?
    .map(|row| {
        Ok(scryer_application::optical::OpticalImportChanged {
            id: row.text("id")?,
            library_id: row.opt_text("library_id")?,
            created_by: row.text("created_by")?,
        })
    })
    .transpose()
}

const OF_RECORD: &str =
    "SELECT id, library_id, created_by FROM optical_imports WHERE import_id = {}";

fn decode_titled(row: SqlRow) -> AppResult<OpticalImport> {
    let title_name = row.opt_text("title_name")?;
    let title_facet = row.opt_text("title_facet")?;
    let quality_profile_name = row.opt_text("quality_profile_name")?;
    let accepted_name = row.opt_text("unvouched_accepted_name")?;
    let mut import = OpticalImport {
        title_name,
        title_facet,
        quality_profile_name,
        ..decode(row, false)?
    };
    if let Some(given) = &mut import.answers.unvouched_accepted {
        given.by_name = accepted_name;
    }
    Ok(import)
}

/// Most library ids one listing statement binds. A list that fits is one
/// statement; a longer one, past what either engine binds, is read in
/// chunks of this many and merged.
const LIBRARY_IDS_PER_STATEMENT: usize = 30_000;

/// A page of imports, newest first, without their selections. Served by
/// the listing indexes: every state, the open ones, or one ended state.
pub(super) async fn list(
    db: &StoreDatastore,
    listing: &OpticalImportListing,
) -> AppResult<Vec<OpticalImport>> {
    list_chunked(db, listing, LIBRARY_IDS_PER_STATEMENT).await
}

async fn list_chunked(
    db: &StoreDatastore,
    listing: &OpticalImportListing,
    per_statement: usize,
) -> AppResult<Vec<OpticalImport>> {
    let Some(libraries) = listing
        .library_ids
        .as_ref()
        .filter(|libraries| libraries.len() > per_statement)
    else {
        return list_page(db, listing, listing.library_ids.as_deref()).await;
    };
    // Each chunk's page, newest first, holds every row of the merged page
    // that falls in its libraries. The imports with no library match in
    // every chunk, so rows are merged by id.
    let mut distinct = libraries.clone();
    distinct.sort();
    distinct.dedup();
    let mut merged: std::collections::BTreeMap<
        (
            std::cmp::Reverse<chrono::DateTime<chrono::Utc>>,
            std::cmp::Reverse<String>,
        ),
        OpticalImport,
    > = std::collections::BTreeMap::new();
    for chunk in distinct.chunks(per_statement.max(1)) {
        for row in list_page(db, listing, Some(chunk)).await? {
            merged.insert(
                (
                    std::cmp::Reverse(row.created_at),
                    std::cmp::Reverse(row.id.clone()),
                ),
                row,
            );
        }
    }
    let limit = listing.limit.clamp(1, MAX_OPTICAL_IMPORTS_PAGE + 1);
    Ok(merged.into_values().take(limit).collect())
}

async fn list_page(
    db: &StoreDatastore,
    listing: &OpticalImportListing,
    library_ids: Option<&[String]>,
) -> AppResult<Vec<OpticalImport>> {
    let mut clauses = Vec::new();
    let mut args = Vec::new();
    // The state is written into the statement, as the partial listing
    // indexes need: open, or one ended state under the ended index's own
    // predicate.
    match listing.state {
        None => {}
        Some(OpticalImportState::Open) => clauses.push("o.state = 'open'".to_string()),
        Some(state) => clauses.push(format!("{ENDED_STATES} AND o.state = '{}'", state.as_str())),
    }
    if let Some((at, id)) = &listing.after {
        clauses.push("(o.created_at < {} OR (o.created_at = {} AND o.id < {}))".to_string());
        args.extend([
            SqlArg::Timestamp(*at),
            SqlArg::Timestamp(*at),
            SqlArg::Text(id.clone()),
        ]);
    }
    // An import with no library yet, as this caller may see one: every
    // one, or only those its owner started.
    let unplaced = match &listing.unplaced_owner {
        None => "o.library_id IS NULL",
        Some(_) => "(o.library_id IS NULL AND o.created_by = {})",
    };
    let owner_arg = || listing.unplaced_owner.clone().map(SqlArg::Text);
    match library_ids {
        Some([]) => {
            clauses.push(unplaced.to_string());
            args.extend(owner_arg());
        }
        Some(libraries) => {
            let marks = vec!["{}"; libraries.len()].join(", ");
            clauses.push(format!("({unplaced} OR o.library_id IN ({marks}))"));
            args.extend(owner_arg());
            args.extend(libraries.iter().cloned().map(SqlArg::Text));
        }
        None if listing.unplaced_owner.is_some() => {
            clauses.push("(o.library_id IS NOT NULL OR o.created_by = {})".to_string());
            args.extend(owner_arg());
        }
        None => {}
    }
    // An inspection that ended in favour of the open import of the same disc
    // is that import.
    clauses.push("o.same_disc_import_id IS NULL".to_string());
    let filter = format!("WHERE {}", clauses.join(" AND "));
    let limit = listing.limit.clamp(1, MAX_OPTICAL_IMPORTS_PAGE + 1);
    let sql = format!(
        "SELECT {} FROM {TITLE_JOIN} {filter}
         ORDER BY o.created_at DESC, o.id DESC LIMIT {limit}",
        joined_columns()
    );
    SqlRuntime::fetch_all(db.read_exec(), &sql, &args)
        .await?
        .into_iter()
        .map(decode_titled)
        .collect()
}

/// The newest open import on the drive: its id, owner and read phase.
pub(super) async fn open_on_drive(
    db: &StoreDatastore,
    worker: &str,
    drive: &str,
) -> AppResult<Option<(String, String, OpticalReadPhase)>> {
    SqlRuntime::fetch_optional(
        db.read_exec(),
        OPEN_ON_DRIVE,
        &[SqlArg::Text(worker.into()), SqlArg::Text(drive.into())],
    )
    .await?
    .map(|row| Ok((row.text("id")?, row.text("created_by")?, read_phase(&row)?)))
    .transpose()
}

/// Name the reader of the open import `id`'s next read, or clear it, while
/// one could be started.
pub(super) async fn select_reader(
    db: &StoreDatastore,
    id: &str,
    reader: Option<OpticalReaderKind>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let changed = SqlRuntime::execute_write(
        db,
        "select_optical_reader",
        &format!(
            "UPDATE optical_imports SET reader_choice = {{}}, updated_at = {{}}
             WHERE id = {{}} AND state = 'open' AND {}",
            may_be_read()
        ),
        vec![
            SqlArg::OptText(reader.map(|reader| reader.as_str().to_owned())),
            SqlArg::Timestamp(at),
            SqlArg::Text(id.into()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

/// Close an open or failed import as cancelled, ending its reservation.
/// Returns whether this call closed it.
pub(super) async fn cancel(
    db: &StoreDatastore,
    id: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let changed = SqlRuntime::execute_write(
        db,
        "cancel_optical_import",
        CANCEL,
        vec![SqlArg::Timestamp(at), SqlArg::Text(id.into())],
    )
    .await?;
    Ok(changed == 1)
}

fn decode(row: SqlRow, selection: bool) -> AppResult<OpticalImport> {
    let bytes = |name| u64::try_from(row.i64(name)?).map_err(|_| invalid(name));
    Ok(OpticalImport {
        id: row.text("id")?,
        import_id: row.opt_text("import_id")?,
        created_by: row.text("created_by")?,
        worker_id: row.text("worker_id")?,
        drive_id: row.text("drive_id")?,
        disc_fingerprint: row.opt_text("disc_fingerprint")?,
        disc_label: row.opt_text("disc_label")?,
        disc_type: row
            .opt_text("disc_type")?
            .map(|v| OpticalDiscType::parse(&v).ok_or_else(|| invalid("disc type")))
            .transpose()?,
        state: OpticalImportState::parse(&row.text("state")?).ok_or_else(|| invalid("state"))?,
        read_phase: read_phase(&row)?,
        attempts: read_attempts(&row)?,
        attempt: u32::try_from(row.i64("attempt")?).map_err(|_| invalid("attempt"))?,
        read_job_id: row.opt_text("read_job_id")?,
        selection_phase: OpticalSelectionPhase::parse(&row.text("selection_phase")?)
            .ok_or_else(|| invalid("selection phase"))?,
        attention_code: row.opt_text("attention_code")?,
        reader_kind: row
            .opt_text("reader_kind")?
            .map(|v| OpticalReaderKind::parse(&v).ok_or_else(|| invalid("reader kind")))
            .transpose()?,
        reader_choice: row
            .opt_text("reader_choice")?
            .map(|v| OpticalReaderKind::parse(&v).ok_or_else(|| invalid("reader choice")))
            .transpose()?,
        readers_tried_json: row.text("readers_tried_json")?,
        read_detail: row.opt_text("read_detail")?,
        read_cause: row
            .opt_text("read_cause_json")?
            .map(|cause| scryer_codec::json::from_str(&cause).map_err(|_| invalid("read cause")))
            .transpose()?,
        hashes_unverified: row.bool("hashes_unverified")?,
        total_bytes: match row.opt_i64("read_total_bytes")? {
            Some(read) => u64::try_from(read).map_err(|_| invalid("read_total_bytes"))?,
            None => bytes("total_bytes")?,
        },
        reserved_bytes: bytes("reserved_bytes")?,
        received_bytes: bytes("received_bytes")?,
        reader_progress: match (
            row.opt_i64("reader_read_bytes")?,
            row.opt_i64("reader_total_bytes")?,
        ) {
            (Some(read), Some(total)) => Some(
                OpticalReaderProgress::new(
                    u64::try_from(read).map_err(|_| invalid("reader_read_bytes"))?,
                    u64::try_from(total).map_err(|_| invalid("reader_total_bytes"))?,
                    row.opt_text("reader_phase")?
                        .map(|v| {
                            OpticalReaderPhase::parse(&v).ok_or_else(|| invalid("reader phase"))
                        })
                        .transpose()?,
                )
                .by(row
                    .opt_text("reader_running")?
                    .map(|v| OpticalReaderKind::parse(&v).ok_or_else(|| invalid("running reader")))
                    .transpose()?),
            ),
            _ => None,
        },
        expires_at: row.timestamp("expires_at")?,
        selection_json: if selection {
            row.opt_text("selection_json")?
        } else {
            None
        },
        title_id: row.opt_text("title_id")?,
        library_id: row.opt_text("library_id")?,
        quality_profile_id: row.opt_text("quality_profile_id")?,
        attention_facts_json: row.opt_text("attention_facts_json")?,
        copy_mode: OpticalCopyMode::parse(&row.text("copy_mode")?)
            .ok_or_else(|| invalid("copy mode"))?,
        disc_place: OpticalPlace {
            place: disc_place(&row)?,
            upload_reason: row
                .opt_text("upload_reason")?
                .map(|v| OpticalUploadReason::parse(&v).ok_or_else(|| invalid("upload reason")))
                .transpose()?,
        },
        earlier_read_kept: row.bool("earlier_read_kept")?,
        title_scan: OpticalTitleScan::parse(&row.text("title_scan")?)
            .ok_or_else(|| invalid("title scan"))?,
        title_scan_code: row.opt_text("title_scan_code")?,
        menu_fetch: row
            .opt_text("menu_fetch")?
            .as_deref()
            .map(OpticalMenuFetch::of_stored),
        disc_eject: row
            .opt_text("disc_eject")?
            .map(|v| OpticalDiscEject::parse(&v).ok_or_else(|| invalid("disc eject")))
            .transpose()?,
        disc_eject_code: row
            .opt_text("disc_eject_code")?
            .as_deref()
            .map(OpticalEjectCode::of_stored),
        answers: OpticalAnswers {
            unvouched_accepted: row
                .opt_text("unvouched_accepted_by")?
                .zip(row.opt_timestamp("unvouched_accepted_at")?)
                .map(|(by, at)| OpticalAnswerGiven {
                    by,
                    by_name: None,
                    at,
                }),
            unvouched_declined: row.bool("unvouched_declined")?,
            existing_files: row
                .opt_text("existing_files")?
                .map(|v| OpticalExistingFiles::parse(&v).ok_or_else(|| invalid("existing files")))
                .transpose()?,
        },
        unreadable_pending: row.i64("unreadable_pending")? != 0,
        drive_generation: row
            .opt_i64("drive_generation")?
            .map(u64::try_from)
            .transpose()
            .map_err(|_| invalid("drive generation"))?,
        start_waiting: match (
            row.opt_text("start_waiting_by")?,
            row.opt_timestamp("start_waiting_at")?,
        ) {
            (Some(by), Some(at)) => Some(OpticalStartWaiting {
                by,
                at,
                mode: row
                    .opt_text("start_waiting_mode")?
                    .map(|v| OpticalCopyMode::parse(&v).ok_or_else(|| invalid("waiting mode")))
                    .transpose()?,
            }),
            _ => None,
        },
        same_disc_import_id: row.opt_text("same_disc_import_id")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
        title_name: None,
        title_facet: None,
        quality_profile_name: None,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::workflow::stores::ImportStore;
    use scryer_application::ImportRepository;
    use sqlx::sqlite::SqlitePoolOptions;

    const SQLITE: &str =
        include_str!("../../../../scryer/src/db/migrations/0421_optical_imports.sql");
    const POSTGRES: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0421_optical_imports.sql");
    const SQLITE_READER_CHOICE: &str =
        include_str!("../../../../scryer/src/db/migrations/0425_optical_reader_choice.sql");
    const POSTGRES_READER_CHOICE: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0425_optical_reader_choice.sql"
    );
    const SQLITE_DISC_TITLES: &str =
        include_str!("../../../../scryer/src/db/migrations/0424_disc_import_titles.sql");
    const POSTGRES_DISC_TITLES: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0424_disc_import_titles.sql");

    const SQLITE_READ_ATTEMPTS: &str =
        include_str!("../../../../scryer/src/db/migrations/0441_optical_read_attempts.sql");
    const POSTGRES_READ_ATTEMPTS: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0441_optical_read_attempts.sql"
    );

    const SQLITE_DISC_PLACE: &str =
        include_str!("../../../../scryer/src/db/migrations/0442_optical_disc_place.sql");
    const POSTGRES_DISC_PLACE: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0442_optical_disc_place.sql");

    const SQLITE_READER_RUNNING: &str =
        include_str!("../../../../scryer/src/db/migrations/0446_optical_reader_running.sql");
    const POSTGRES_READER_RUNNING: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0446_optical_reader_running.sql"
    );

    const SQLITE_EVIDENCE: &str =
        include_str!("../../../../scryer/src/db/migrations/0445_optical_read_evidence.sql");
    const POSTGRES_EVIDENCE: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0445_optical_read_evidence.sql"
    );

    const SQLITE_DIALOG: &str =
        include_str!("../../../../scryer/src/db/migrations/0451_optical_import_dialog.sql");
    const POSTGRES_DIALOG: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0451_optical_import_dialog.sql"
    );

    const SQLITE_READ_SIZE: &str =
        include_str!("../../../../scryer/src/db/migrations/0453_optical_read_size.sql");
    const POSTGRES_READ_SIZE: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0453_optical_read_size.sql");

    const SQLITE_EARLIER_READ: &str =
        include_str!("../../../../scryer/src/db/migrations/0436_optical_earlier_read.sql");
    const SQLITE_MENU_FETCH: &str =
        include_str!("../../../../scryer/src/db/migrations/0439_optical_menu_fetch.sql");
    const POSTGRES_MENU_FETCH: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0439_optical_menu_fetch.sql");

    /// The tables the optical import store reads, on a new database that has
    /// its `imports`.
    pub(crate) async fn create_sqlite(pool: &sqlx::SqlitePool) {
        let titles = disc_titles_table(SQLITE_DISC_TITLES);
        for sql in [
            SQLITE,
            SQLITE_READER_CHOICE,
            SQLITE_HASHES,
            SQLITE_DISC_EJECT,
            SQLITE_READER_PROGRESS,
            SQLITE_PROFILE,
            &titles,
            SQLITE_UNREADABLE,
            SQLITE_ACCEPTED_BY,
            SQLITE_READ_DETAIL,
            SQLITE_COPY_MODE,
            SQLITE_EARLIER_READ,
            SQLITE_READER_PHASE,
            SQLITE_MENU_FETCH,
            SQLITE_ANSWERS,
            "CREATE TABLE users (id TEXT PRIMARY KEY NOT NULL, username TEXT NOT NULL)",
            SQLITE_READ_ATTEMPTS,
            SQLITE_DISC_PLACE,
            SQLITE_EVIDENCE,
            SQLITE_READER_RUNNING,
            SQLITE_DIALOG,
            SQLITE_READ_SIZE,
        ] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(pool)
                .await
                .expect("the tables are made");
        }
    }

    /// The paths of the files the read of `disc` left not known whole.
    async fn unreadable_paths(store: &ImportStore) -> Vec<String> {
        store
            .optical_unreadable_files("disc")
            .await
            .unwrap()
            .into_iter()
            .map(|file| file.path)
            .collect()
    }

    /// The disc titles table alone, without the migration's changes to the
    /// transcode jobs, and the transcode job columns expiry reads.
    fn disc_titles_table(migration: &str) -> String {
        let end = migration.find(';').expect("a statement") + 1;
        format!(
            "{}\nCREATE TABLE transcode_jobs (id TEXT PRIMARY KEY NOT NULL, import_id TEXT, \
             disc_title_id TEXT, state TEXT NOT NULL);",
            &migration[..end]
        )
    }

    const SQLITE_COPY_MODE: &str =
        include_str!("../../../../scryer/src/db/migrations/0435_optical_copy_mode.sql");
    const POSTGRES_COPY_MODE: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0435_optical_copy_mode.sql");
    const SQLITE_HASHES: &str =
        include_str!("../../../../scryer/src/db/migrations/0426_optical_hashes_unverified.sql");
    const POSTGRES_HASHES: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0426_optical_hashes_unverified.sql"
    );

    const SQLITE_DISC_EJECT: &str =
        include_str!("../../../../scryer/src/db/migrations/0431_optical_disc_eject.sql");
    const POSTGRES_DISC_EJECT: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0431_optical_disc_eject.sql");

    const SQLITE_READER_PROGRESS: &str =
        include_str!("../../../../scryer/src/db/migrations/0432_optical_reader_progress.sql");
    const POSTGRES_READER_PROGRESS: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0432_optical_reader_progress.sql"
    );

    const SQLITE_READER_PHASE: &str =
        include_str!("../../../../scryer/src/db/migrations/0437_optical_reader_phase.sql");
    const POSTGRES_READER_PHASE: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0437_optical_reader_phase.sql");

    const SQLITE_ANSWERS: &str =
        include_str!("../../../../scryer/src/db/migrations/0440_optical_answers.sql");
    const POSTGRES_ANSWERS: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0440_optical_answers.sql");

    const SQLITE_UNREADABLE: &str =
        include_str!("../../../../scryer/src/db/migrations/0430_optical_unreadable_files.sql");

    const SQLITE_READ_DETAIL: &str =
        include_str!("../../../../scryer/src/db/migrations/0434_optical_read_detail.sql");
    const POSTGRES_READ_DETAIL: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0434_optical_read_detail.sql");

    const SQLITE_ACCEPTED_BY: &str =
        include_str!("../../../../scryer/src/db/migrations/0433_disc_read_accepted_by.sql");

    const SQLITE_PROFILE: &str =
        include_str!("../../../../scryer/src/db/migrations/0427_optical_quality_profile.sql");
    const POSTGRES_PROFILE: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0427_optical_quality_profile.sql"
    );
    const SQLITE_BY_TITLE: &str =
        include_str!("../../../../scryer/src/db/migrations/0428_disc_titles_by_title.sql");
    const POSTGRES_BY_TITLE: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0428_disc_titles_by_title.sql");

    #[test]
    fn optical_reader_choice_is_the_same_on_both_engines() {
        assert_eq!(
            POSTGRES_READER_CHOICE.replace("text", "TEXT"),
            SQLITE_READER_CHOICE
        );
        assert_eq!(POSTGRES_PROFILE.replace("text", "TEXT"), SQLITE_PROFILE);
        assert_eq!(POSTGRES_BY_TITLE, SQLITE_BY_TITLE);
        assert_eq!(
            POSTGRES_READ_DETAIL
                .replace("detail text", "detail TEXT")
                .replace("json text", "json TEXT"),
            SQLITE_READ_DETAIL
        );
        assert_eq!(
            POSTGRES_COPY_MODE.replace(" text", " TEXT"),
            SQLITE_COPY_MODE
        );
        assert_eq!(
            POSTGRES_MENU_FETCH.replace(" text", " TEXT"),
            SQLITE_MENU_FETCH
        );
        assert_eq!(POSTGRES_DISC_EJECT, SQLITE_DISC_EJECT);
        assert_eq!(
            POSTGRES_READ_SIZE.replace("bigint", "INTEGER"),
            SQLITE_READ_SIZE
        );
        assert_eq!(
            POSTGRES_READER_PROGRESS.replace("bigint", "INTEGER"),
            SQLITE_READER_PROGRESS
        );
        assert_eq!(
            POSTGRES_READER_PHASE.replace(" text", " TEXT"),
            SQLITE_READER_PHASE
        );
        assert_eq!(
            POSTGRES_READ_ATTEMPTS
                .replace(
                    "boolean NOT NULL DEFAULT false",
                    "INTEGER NOT NULL DEFAULT 0"
                )
                .replace("bigint", "INTEGER")
                .replace("timestamp with time zone", "TEXT")
                .replace("failure text", "failure TEXT"),
            SQLITE_READ_ATTEMPTS
        );
        assert_eq!(
            POSTGRES_DISC_PLACE.replace(" text", " TEXT"),
            SQLITE_DISC_PLACE
        );
        assert_eq!(
            POSTGRES_EVIDENCE
                .replace(" text", " TEXT")
                .replace(" bigint", " INTEGER"),
            SQLITE_EVIDENCE
        );
        assert_eq!(
            POSTGRES_READER_RUNNING.replace(" text", " TEXT"),
            SQLITE_READER_RUNNING
        );
        assert_eq!(
            POSTGRES_DIALOG
                .replace("timestamp with time zone", "TEXT")
                .replace(" text", " TEXT")
                .replace(" bigint", " INTEGER")
                .replace(
                    "boolean NOT NULL DEFAULT false",
                    "INTEGER NOT NULL DEFAULT 0"
                ),
            SQLITE_DIALOG
        );
        assert_eq!(
            POSTGRES_ANSWERS
                .replace("timestamp with time zone", "TEXT")
                .replace(" text", " TEXT")
                .replace(
                    "boolean NOT NULL DEFAULT false",
                    "INTEGER NOT NULL DEFAULT 0"
                ),
            SQLITE_ANSWERS
        );
        assert_eq!(
            POSTGRES_HASHES.replace(
                "boolean NOT NULL DEFAULT false",
                "INTEGER NOT NULL DEFAULT 0"
            ),
            SQLITE_HASHES
        );
    }

    #[test]
    fn optical_import_schema_preserves_the_same_constraints_and_indexes() {
        let translated = POSTGRES
            .replace("timestamp with time zone", "TEXT")
            .replace("bigint", "INTEGER")
            .replace("text", "TEXT")
            .replace(
                "octet_length(selection_json)",
                "length(CAST(selection_json AS BLOB))",
            );
        assert_eq!(translated, SQLITE);
    }

    #[tokio::test]
    async fn optical_import_exclusive_navigation_and_late_results() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let inspection = |id: &str, drive: &str| OpticalImport::navigating(
                id.into(), "operator".into(), "worker".into(), drive.into(), now,
            );
            let mut row = inspection("first", "drive");
            let second = inspection("second", "drive");
            assert!(!store.optical_drive_busy("worker", "drive").await.unwrap());
            assert!(store.create_optical_import(&row).await.unwrap());
            assert!(store.optical_drive_busy("worker", "drive").await.unwrap());
            assert!(!store.create_optical_import(&second).await.unwrap());
            assert!(store.create_optical_import(&inspection("third", "other")).await.unwrap());
            assert_eq!(store.optical_import("first").await.unwrap().as_ref(), Some(&row));
            assert!(store.optical_import("second").await.unwrap().is_none());

            row.read_phase = OpticalReadPhase::None;
            row.disc_type = Some(OpticalDiscType::Uhd);
            row.disc_fingerprint = Some("ab".repeat(32));
            row.total_bytes = 85_000_000_000;
            row.read_detail = Some("the drive refused VIDEO_TS/VIDEO_TS.IFO".into());
            row.read_cause = Some(scryer_domain::OpticalReadCause {
                navigation: Some(scryer_domain::OpticalNavigationFault {
                    kind: scryer_domain::OpticalNavigationFaultKind::FileNotRead,
                    length: Some(6144),
                    offset: Some(0),
                    io: Some(scryer_domain::OpticalIoFault {
                        kind: scryer_domain::OpticalIoFaultKind::CopyProtected,
                        code: Some(-5),
                    }),
                }),
                ..scryer_domain::OpticalReadCause::new(scryer_domain::OpticalReadCauseKind::NavigationFailed)
            });
            row.selection_json = Some(format!("\"{}\"", "é".repeat(MAX_OPTICAL_SELECTION_BYTES / 2)));
            let error = store.finish_optical_navigation(&row).await.unwrap_err();
            assert_eq!(error.validation_reason(), Some(scryer_application::optical::refusal::OpticalReason::SelectionTooLarge.code()));
            assert!(store.optical_drive_busy("worker", "drive").await.unwrap());

            row.selection_json = Some("{}".into());
            assert!(store.finish_optical_navigation(&row).await.unwrap());
            assert_eq!(store.optical_import("first").await.unwrap().as_ref(), Some(&row));
            assert!(store.create_optical_import(&second).await.unwrap());
            row.read_phase = OpticalReadPhase::NavigationFailed;
            assert!(!store.finish_optical_navigation(&row).await.unwrap());
            assert!(store.optical_drive_busy("worker", "drive").await.unwrap());
            assert!(store.optical_drive_busy("worker", "other").await.unwrap());

            for (sql, index) in [
                (BUSY, "idx_optical_imports_active_drive"),
                ("SELECT id FROM optical_imports WHERE state = 'open' AND worker_id = {} AND read_phase = {} ORDER BY id LIMIT 1", "idx_optical_imports_open_worker"),
                ("SELECT id FROM optical_imports WHERE state = 'open' AND expires_at < {} ORDER BY expires_at, id LIMIT 1", "idx_optical_imports_expires"),
                ("SELECT id FROM optical_imports WHERE state <> 'open' AND import_id IS NULL AND updated_at < {} LIMIT 1", "idx_optical_imports_history"),
                (NAVIGATING_OF_WORKER, "idx_optical_imports_open_worker"),
                (NAVIGATING_ALL, "INDEX idx_optical_imports_"),
                (BUSY_OTHER, "idx_optical_imports_active_drive"),
                (RESERVED, "INDEX idx_optical_imports_"),
                (LAPSED, "idx_optical_imports_expires"),
                (READY, "INDEX idx_optical_imports_"),
                (OPEN_ON_DRIVE, "idx_optical_imports_open_worker"),
                ("SELECT o.id, t.name FROM optical_imports o LEFT JOIN titles t ON t.id = o.title_id WHERE (o.created_at < {} OR (o.created_at = {} AND o.id < {})) AND (o.library_id IS NULL OR o.library_id IN ({})) ORDER BY o.created_at DESC, o.id DESC LIMIT 51", "idx_optical_imports_listing"),
                ("SELECT o.id, t.name FROM optical_imports o LEFT JOIN titles t ON t.id = o.title_id WHERE o.state = 'open' AND (o.library_id IS NULL OR o.library_id IN ({})) ORDER BY o.created_at DESC, o.id DESC LIMIT 51", "idx_optical_imports_open_listing"),
                ("SELECT o.id, t.name FROM optical_imports o LEFT JOIN titles t ON t.id = o.title_id WHERE o.state IN ('completed', 'cancelled', 'expired', 'failed') AND o.state = 'cancelled' AND (o.library_id IS NULL OR o.library_id IN ({})) ORDER BY o.created_at DESC, o.id DESC LIMIT 51", "idx_optical_imports_ended_listing"),
                ("SELECT o.id, t.name FROM optical_imports o LEFT JOIN titles t ON t.id = o.title_id WHERE o.id = {}", "sqlite_autoindex_optical_imports"),
            ] {
                let plan = SqlRuntime::fetch_optional(
                    store.datastore.read_exec(),
                    &format!("EXPLAIN QUERY PLAN {sql}"),
                    &vec![SqlArg::Text("value".into()); sql.matches("{}").count()],
                ).await.unwrap().unwrap().text("detail").unwrap();
                assert!(plan.contains(index), "{plan}");
            }
        }).await.expect("bounded optical import fixture");
    }

    #[tokio::test]
    async fn a_copy_with_a_copy_job_open_does_not_expire() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            // Each import read on its own drive, with its titles in the
            // given states and its copy jobs in theirs; "bare" has no
            // import record yet.
            for (id, titles, jobs) in [
                ("running", &["placed", "running"][..], &["placed", "running"][..]),
                ("queued", &["pending"][..], &["queued"][..]),
                ("paused", &["running"][..], &["paused"][..]),
                ("waiting", &["pending", "pending"][..], &[][..]),
                ("ended", &["placed", "failed", "cancelled", "held"][..], &["placed", "failed", "cancelled", "refused"][..]),
                ("bare", &[][..], &[][..]),
            ] {
                let row = OpticalImport::navigating(
                    id.into(), "operator".into(), "worker".into(), format!("drive-{id}"), now,
                );
                assert!(store.create_optical_import(&row).await.unwrap());
                sqlx::query("UPDATE optical_imports SET read_phase = 'ready' WHERE id = ?")
                    .bind(id).execute(&pool).await.unwrap();
                if titles.is_empty() {
                    continue;
                }
                let import = format!("import-{id}");
                sqlx::query("INSERT INTO imports (id) VALUES (?)").bind(&import).execute(&pool).await.unwrap();
                sqlx::query("UPDATE optical_imports SET import_id = ? WHERE id = ?")
                    .bind(&import).bind(id).execute(&pool).await.unwrap();
                for (index, state) in titles.iter().enumerate() {
                    sqlx::query("INSERT INTO disc_import_titles (import_id, disc_title_id, state, created_at, updated_at) VALUES (?, ?, ?, '', '')")
                        .bind(&import).bind(format!("0080{index}")).bind(*state)
                        .execute(&pool).await.unwrap();
                }
                for (index, state) in jobs.iter().enumerate() {
                    sqlx::query("INSERT INTO transcode_jobs (id, import_id, disc_title_id, state) VALUES (?, ?, ?, ?)")
                        .bind(format!("{import}-job-{index}")).bind(&import).bind(format!("0080{index}")).bind(*state)
                        .execute(&pool).await.unwrap();
                }
            }
            let code = scryer_application::optical::refusal::OpticalReason::CopyExpired;
            let later = now + chrono::Duration::days(scryer_domain::OPTICAL_COPY_LIFETIME_DAYS + 1);
            let mut expired = store.expire_optical_imports(later, code).await.unwrap();
            expired.sort();
            // Titles waiting for a copy that was never queued do not keep
            // the copy.
            assert_eq!(expired, ["bare", "ended", "waiting"]);
            for id in ["running", "queued", "paused"] {
                assert_eq!(
                    store.optical_import(id).await.unwrap().unwrap().state,
                    OpticalImportState::Open,
                    "{id}"
                );
            }
            // Once its copy jobs end, the import's copy expires as any other.
            sqlx::query("UPDATE transcode_jobs SET state = 'placed' WHERE import_id = 'import-running'")
                .execute(&pool).await.unwrap();
            assert_eq!(store.expire_optical_imports(later, code).await.unwrap(), ["running"]);
            assert_eq!(
                store.optical_import("queued").await.unwrap().unwrap().state,
                OpticalImportState::Open
            );
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn a_read_left_without_its_job_fails_and_frees_its_space() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            // Each import with its read phase, its read job and that job's
            // state.
            for (id, phase, job) in [
                ("queued-open", "queued", Some("queued")),
                ("reading-open", "reading", Some("running")),
                ("queued-ended", "queued", Some("failed")),
                ("reading-lost", "reading", None),
                ("queued-no-row", "queued", Some("")),
                ("held-open", "held_for_disc", Some("queued")),
                ("held-ended", "held_for_disc", Some("failed")),
                ("ready", "ready", None),
            ] {
                let row = OpticalImport::navigating(
                    id.into(), "operator".into(), "worker".into(), format!("drive-{id}"), now,
                );
                assert!(store.create_optical_import(&row).await.unwrap());
                let job_id = job.map(|_| format!("job-{id}"));
                sqlx::query("UPDATE optical_imports SET read_phase = ?, read_job_id = ?, reserved_bytes = 100 WHERE id = ?")
                    .bind(phase).bind(&job_id).bind(id).execute(&pool).await.unwrap();
                if let (Some(job_id), Some(state)) = (job_id, job.filter(|state| !state.is_empty())) {
                    sqlx::query("INSERT INTO transcode_jobs (id, state) VALUES (?, ?)")
                        .bind(job_id).bind(state).execute(&pool).await.unwrap();
                }
            }
            let mut orphaned = store.optical_reads_without_job().await.unwrap();
            orphaned.sort();
            let plan = SqlRuntime::fetch_optional(
                store.datastore.read_exec(),
                &format!("EXPLAIN QUERY PLAN {READS_WITHOUT_JOB}"),
                &[],
            )
            .await.unwrap().unwrap().text("detail").unwrap();
            assert!(plan.contains("INDEX idx_optical_imports_open_"), "{plan}");
            assert_eq!(
                orphaned,
                ["held-ended", "queued-ended", "queued-no-row", "reading-lost"]
            );
            let code = scryer_application::optical::refusal::OpticalReason::ReadIncomplete;
            // An id that has its job again by now is left.
            let mut asked = orphaned.clone();
            asked.push("queued-open".into());
            assert_eq!(
                store.fail_optical_reads_without_job(&asked, code, now).await.unwrap(),
                orphaned
            );
            for id in &orphaned {
                let row = store.optical_import(id).await.unwrap().unwrap();
                assert_eq!(
                    (row.read_phase, row.attention_code.as_deref(), row.state),
                    (OpticalReadPhase::Failed, Some(code.code()), OpticalImportState::Open),
                    "{id}"
                );
            }
            let reserved: i64 = sqlx::query_scalar("SELECT SUM(reserved_bytes) FROM optical_imports WHERE read_phase = 'failed'")
                .fetch_one(&pool).await.unwrap();
            assert_eq!(reserved, 0);
            assert_eq!(
                store.optical_import("queued-open").await.unwrap().unwrap().read_phase,
                OpticalReadPhase::Queued
            );
            assert!(store.optical_reads_without_job().await.unwrap().is_empty());
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn a_disc_whose_titles_wait_for_unreadable_files_is_read_again() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO imports (id) VALUES ('import-1')").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'ready', selection_phase = 'confirmed',
                 import_id = 'import-1', reader_kind = 'free_mkv', read_job_id = 'job-0' WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            for (title, state, code, facts) in [
                ("00001", "placed", None, None),
                ("00002", "held", Some("OPTICAL_DISC_UNREADABLE"), Some("{}")),
                ("00003", "held", Some("OPTICAL_DISC_UNREADABLE"), None),
                ("00004", "running", None, None),
            ] {
                sqlx::query(
                    "INSERT INTO disc_import_titles
                     (import_id, disc_title_id, episode_ids_json, state, job_id, reason_code, reason_facts_json, created_at, updated_at)
                     VALUES ('import-1', ?, '[]', ?, ?, ?, ?, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                )
                .bind(title).bind(state).bind(format!("copy-{title}")).bind(code).bind(facts)
                .execute(&pool).await.unwrap();
            }
            let reserve = || OpticalReadReservation {
                id: "disc".into(),
                job_id: "job-1".into(),
                title_id: "title".into(),
                library_id: "library".into(),
                quality_profile_id: "profile".into(),
                copy_mode: OpticalCopyMode::WholeDisc,
                disc_place: OpticalPlace::default(),
                chosen_bytes: None,
                required_bytes: 1,
                held_bytes: 0,
                free_bytes: 100,
                answers: None,
                at: now,
            };
            let free = Some(OpticalReaderKind::FreeMkv);
            // The read left no file it could not read: nothing to read again.
            assert_eq!(store.queue_optical_read(&reserve()).await.unwrap(), OpticalReadQueued::NotReady);
            assert!(!store.select_optical_reader("disc", free, now).await.unwrap());
            sqlx::query(
                "INSERT INTO optical_unreadable_files (optical_import_id, path) VALUES ('disc', 'BDMV/STREAM/00002.m2ts')",
            )
            .execute(&pool).await.unwrap();
            // A title is being copied from the read's files.
            assert_eq!(store.queue_optical_read(&reserve()).await.unwrap(), OpticalReadQueued::NotReady);
            assert!(!store.select_optical_reader("disc", free, now).await.unwrap());
            sqlx::query("UPDATE disc_import_titles SET state = 'placed' WHERE disc_title_id = '00004'")
                .execute(&pool).await.unwrap();
            assert!(store.select_optical_reader("disc", free, now).await.unwrap());
            assert_eq!(store.queue_optical_read(&reserve()).await.unwrap(), OpticalReadQueued::Queued);
            // Only the title held for such files waits for the new read; one
            // held as the disc's titles could not be read stays held.
            let titles: Vec<(String, String, Option<String>)> = sqlx::query_as(
                "SELECT disc_title_id, state, job_id FROM disc_import_titles ORDER BY disc_title_id",
            )
            .fetch_all(&pool).await.unwrap();
            let kept = |id: &str, state: &str| (id.to_owned(), state.to_owned(), Some(format!("copy-{id}")));
            assert_eq!(
                titles,
                [
                    kept("00001", "placed"),
                    ("00002".to_owned(), "pending".to_owned(), None),
                    kept("00003", "held"),
                    kept("00004", "placed"),
                ]
            );
        })
        .await
        .expect("bounded");
    }

    /// Where the disc of a read stays is kept with the read: a read over it
    /// has its own, and one that fails gives the earlier one back. A title
    /// whose copy its worker lost lets the disc be read again, and waits for
    /// that read.
    #[tokio::test]
    async fn the_place_of_a_read_comes_back_with_it_and_a_lost_copy_is_read_again() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO imports (id) VALUES ('import-1')").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'none', selection_phase = 'confirmed',
                 reader_kind = 'free_mkv', import_id = 'import-1' WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            let start = |job: &str, disc_place| OpticalReadReservation {
                id: "disc".into(),
                job_id: job.into(),
                title_id: "title".into(),
                library_id: "library".into(),
                quality_profile_id: "profile".into(),
                copy_mode: OpticalCopyMode::WholeDisc,
                disc_place,
                chosen_bytes: None,
                required_bytes: 1,
                held_bytes: 0,
                free_bytes: 100,
                answers: None,
                at: now,
            };
            let place = || async {
                store.optical_import("disc").await.unwrap().unwrap().disc_place
            };
            assert_eq!(
                store.queue_optical_read(&start("job-1", OpticalPlace::WORKER)).await.unwrap(),
                OpticalReadQueued::Queued
            );
            assert_eq!(place().await, OpticalPlace::WORKER);
            sqlx::query("UPDATE optical_imports SET read_phase = 'ready' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            assert_eq!(
                store.ready_optical_imports().await.unwrap()[0].disc_place,
                OpticalDiscPlace::Worker
            );

            // Every title is placed: there is nothing to read again.
            sqlx::query(
                "INSERT INTO disc_import_titles
                 (import_id, disc_title_id, episode_ids_json, state, created_at, updated_at)
                 VALUES ('import-1', '00001', '[]', 'placed', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .execute(&pool).await.unwrap();
            let uploaded = OpticalPlace::uploaded(OpticalUploadReason::WorkerCannotCopy);
            assert_eq!(
                store.queue_optical_read(&start("job-2", uploaded)).await.unwrap(),
                OpticalReadQueued::NotReady
            );
            for (index, lost) in CopyLost::ALL.into_iter().enumerate() {
                sqlx::query("UPDATE disc_import_titles SET state = 'held', reason_code = ?")
                    .bind(lost.code())
                    .execute(&pool).await.unwrap();
                assert!(store.optical_import("disc").await.unwrap().unwrap().unreadable_pending);
                let job = format!("job-again-{index}");
                assert_eq!(
                    store.queue_optical_read(&start(&job, uploaded)).await.unwrap(),
                    OpticalReadQueued::Queued
                );
                assert_eq!(place().await, uploaded);
                let state: String = sqlx::query_scalar("SELECT state FROM disc_import_titles")
                    .fetch_one(&pool).await.unwrap();
                assert_eq!(state, "pending");
                // Its job was never queued: the earlier read is back, where
                // its disc is.
                assert!(store.unqueue_optical_read("disc", &job, now).await.unwrap());
                assert_eq!(place().await, OpticalPlace::WORKER);
            }
        })
        .await
        .expect("bounded");
    }

    /// The answers given with the start are kept through the read's report and
    /// a start that gives none, are named by who gave them, and cover a file
    /// nobody vouches for but not one with reported damage.
    #[tokio::test]
    async fn answers_given_with_the_start_are_kept_and_cover_only_unvouched_files() {
        use scryer_domain::{
            OpticalAnswersGiven, OpticalExistingFiles, OpticalFileDoubt, OpticalUnreadableFile,
        };
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO imports (id) VALUES ('import-1')").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO users (id, username) VALUES ('operator', 'Synthetic Operator')").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'none', selection_phase = 'confirmed',
                 import_id = 'import-1' WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            sqlx::query(
                "INSERT INTO disc_import_titles
                 (import_id, disc_title_id, episode_ids_json, state, created_at, updated_at)
                 VALUES ('import-1', '00001', '[]', 'pending', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .execute(&pool).await.unwrap();
            let start = |job: &str, answers| OpticalReadReservation {
                id: "disc".into(),
                job_id: job.into(),
                title_id: "title".into(),
                library_id: "library".into(),
                quality_profile_id: "profile".into(),
                copy_mode: OpticalCopyMode::WholeDisc,
                disc_place: OpticalPlace::default(),
                chosen_bytes: None,
                required_bytes: 1,
                held_bytes: 0,
                free_bytes: 100,
                answers,
                at: now,
            };
            let given = OpticalAnswersGiven {
                accept_unvouched: true,
                existing_files: Some(OpticalExistingFiles::Replace),
                by: "operator".into(),
            };
            assert_eq!(
                store.queue_optical_read(&start("job-1", Some(given))).await.unwrap(),
                OpticalReadQueued::Queued
            );
            let doubted = |doubt| OpticalReadReport {
                reader: Some(OpticalReaderKind::MakeMkv),
                unreadable: vec![OpticalUnreadableFile {
                    path: "BDMV/STREAM/00001.m2ts".into(),
                    bytes: None,
                    doubt,
                }],
                hashes_unverified: true,
                ..Default::default()
            };
            for (doubt, waits) in [
                (OpticalFileDoubt::Unvouched, false),
                (OpticalFileDoubt::ReadsDisagree, true),
                (OpticalFileDoubt::Reported, true),
            ] {
                assert!(store.note_optical_read_report("job-1", &doubted(doubt), true, now).await.unwrap());
                sqlx::query("UPDATE optical_imports SET read_phase = 'ready' WHERE id = 'disc'")
                    .execute(&pool).await.unwrap();
                let read = store.optical_import("disc").await.unwrap().unwrap();
                assert_eq!(read.unreadable_pending, waits, "{doubt:?}");
                assert_eq!(store.optical_unreadable_files("disc").await.unwrap()[0].doubt, doubt);
            }
            // Read again without answering: what was answered stands.
            assert_eq!(
                store.queue_optical_read(&start("job-2", None)).await.unwrap(),
                OpticalReadQueued::Queued
            );
            let read = store.optical_import_summary("disc").await.unwrap().unwrap();
            let accepted = read.answers.unvouched_accepted.expect("accepted ahead");
            assert_eq!(accepted.by, "operator");
            assert_eq!(accepted.by_name.as_deref(), Some("Synthetic Operator"));
            assert_eq!(accepted.at, now);
            assert!(!read.answers.unvouched_declined);
            assert_eq!(read.answers.existing_files, Some(OpticalExistingFiles::Replace));
        })
        .await
        .expect("bounded");
    }

    /// What was found of a read's bytes is kept with it, read back as it was
    /// told, decides alone whether a title waits, and goes with the next read.
    #[tokio::test]
    async fn the_evidence_of_a_read_is_kept_with_it_and_says_which_titles_wait() {
        use scryer_domain::{
            OpticalCheckOutcome, OpticalCheckRan, OpticalDescrambleCounts, OpticalReadCheck,
            OpticalReadEvidence, OpticalReread, OpticalSectorFault, OpticalTitleEvidence,
            OpticalTitleFault, OpticalUndecided,
        };
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO imports (id) VALUES ('import-1')").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'ready', read_job_id = 'job-1',
                 import_id = 'import-1' WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            assert_eq!(store.optical_read_evidence("disc").await.unwrap(), None);
            let of = |title, verdict| OpticalTitleEvidence {
                verdict,
                undecided: (verdict == OpticalTitleVerdict::Inconclusive)
                    .then_some(OpticalUndecided::TooLittleTested),
                expected_sectors: 10,
                walked_sectors: 10,
                ..OpticalTitleEvidence::undecided(title, OpticalUndecided::Unknown)
            };
            let report = |titles| OpticalReadReport {
                reader: Some(OpticalReaderKind::MakeMkv),
                evidence: Some(OpticalReadEvidence {
                    undecided: None,
                    reread: Some(OpticalReread::Same),
                    titles,
                }),
                ..Default::default()
            };
            let damaged = OpticalTitleEvidence {
                checks: vec![
                    OpticalCheckRan { check: OpticalReadCheck::Chain, outcome: OpticalCheckOutcome::Undecided },
                    OpticalCheckRan { check: OpticalReadCheck::Packs, outcome: OpticalCheckOutcome::Failed },
                ],
                bad_sectors: 3,
                faults: vec![
                    OpticalTitleFault {
                        kind: OpticalSectorFault::ZeroFilled,
                        sectors: 2,
                        first_path: Some("VIDEO_TS/VTS_01_2.VOB".into()),
                        first_sector: 7,
                    },
                    OpticalTitleFault {
                        kind: OpticalSectorFault::Unknown,
                        sectors: 1,
                        first_path: None,
                        first_sector: 8,
                    },
                ],
                descramble: OpticalDescrambleCounts { passed: 4, failed: 3, untested: 2, unproven: 1 },
                ..of(2, OpticalTitleVerdict::Damaged)
            };
            let told = report(vec![of(1, OpticalTitleVerdict::Vouched), damaged]);
            assert!(store.note_optical_read_report("job-1", &told, true, now).await.unwrap());
            assert_eq!(store.optical_read_evidence("disc").await.unwrap(), told.evidence);

            let waits = async || {
                store.optical_import_summary("disc").await.unwrap().unwrap().unreadable_pending
            };
            use OpticalTitleVerdict::{Damaged, Inconclusive, Incomplete, NotDescrambled, Vouched};
            // Before the titles are confirmed any may be chosen.
            assert!(waits().await);
            let whole = report(vec![of(1, Vouched), of(2, Vouched)]);
            assert!(store.note_optical_read_report("job-1", &whole, true, now).await.unwrap());
            assert!(!waits().await, "MakeMKV read it, and every title is vouched for");
            let nothing = report(Vec::new());
            assert!(store.note_optical_read_report("job-1", &nothing, true, now).await.unwrap());
            assert_eq!(store.optical_read_evidence("disc").await.unwrap(), nothing.evidence);
            assert!(waits().await);

            sqlx::query("UPDATE optical_imports SET selection_phase = 'confirmed' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            sqlx::query(
                "INSERT INTO disc_import_titles
                 (import_id, disc_title_id, episode_ids_json, state, created_at, updated_at)
                 VALUES ('import-1', '1.6-10', '[]', 'pending', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .execute(&pool).await.unwrap();
            for (chosen, another, waiting, accepted_ahead) in [
                (Vouched, Damaged, false, false),
                (Damaged, Vouched, true, true),
                (NotDescrambled, Vouched, true, true),
                (Incomplete, Vouched, true, true),
                (Inconclusive, Vouched, true, false),
            ] {
                let told = report(vec![of(1, chosen), of(2, another), of(11, Damaged)]);
                assert!(store.note_optical_read_report("job-1", &told, true, now).await.unwrap());
                for (ahead, expected) in [("NULL", waiting), ("'2026-01-01T00:00:00Z'", accepted_ahead)] {
                    sqlx::query(sqlx::AssertSqlSafe(format!(
                        "UPDATE optical_imports SET unvouched_accepted_at = {ahead} WHERE id = 'disc'"
                    )))
                    .execute(&pool).await.unwrap();
                    assert_eq!(waits().await, expected, "{chosen:?}, accepted ahead at {ahead}");
                }
            }
            // One the evidence leaves out waits, though it vouches for all it names.
            sqlx::query("UPDATE optical_imports SET unvouched_accepted_at = NULL WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            let without = report(vec![of(2, Vouched)]);
            assert!(store.note_optical_read_report("job-1", &without, true, now).await.unwrap());
            assert!(waits().await);
            // It says nothing of another read's files.
            sqlx::query("UPDATE optical_imports SET read_job_id = 'job-2' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            assert_eq!(store.optical_read_evidence("disc").await.unwrap(), None);
            let silent = OpticalReadReport { evidence: None, ..whole };
            assert!(store.note_optical_read_report("job-2", &silent, true, now).await.unwrap());
            for table in ["optical_read_evidence", "optical_title_evidence", "optical_title_checks", "optical_title_faults"] {
                let rows: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                    .fetch_one(&pool).await.unwrap();
                assert_eq!(rows, 0, "{table}");
            }
        })
        .await
        .expect("bounded");
    }

    /// A run that finds every file held already delivers what an earlier pass
    /// read: what that pass said of the disc and of its damaged files stands,
    /// and the read takes an earlier ready one's place.
    #[tokio::test]
    async fn a_pass_that_did_not_read_the_disc_leaves_what_was_said_of_its_files() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'reading', read_job_id = 'job-1' WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            let damaged = |path: &str| scryer_domain::OpticalUnreadableFile {
                path: path.into(),
                bytes: Some(2048), doubt: scryer_domain::OpticalFileDoubt::Reported,
            };
            let read = OpticalReadReport {
                reader: Some(OpticalReaderKind::MakeMkv),
                tried: vec![scryer_domain::OpticalReaderTried {
                    reader: OpticalReaderKind::MakeMkv,
                    end: None,
                    cause: None, read_bytes: None, total_bytes: None }],
                unreadable: vec![damaged("BDMV/STREAM/00001.m2ts")],
                hashes_unverified: true,
                detail: Some("the upload stopped".into()),
                ..Default::default()
            };
            assert!(store.note_optical_read_report("job-1", &read, false, now).await.unwrap());
            let held = OpticalReadReport {
                unreadable: vec![damaged("BDMV/STREAM/00001.m2ts"), damaged("BDMV/STREAM/00002.m2ts")],
                ..Default::default()
            };
            assert!(store.note_optical_read_report("job-1", &held, true, now).await.unwrap());
            let row = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(row.reader_kind, Some(OpticalReaderKind::MakeMkv));
            assert!(row.hashes_unverified);
            let tried: Vec<scryer_domain::OpticalReaderTried> =
                serde_json::from_str(&row.readers_tried_json).unwrap();
            assert_eq!(tried, read.tried);
            assert_eq!(row.read_detail, None, "how the run before ended is past");
            assert_eq!(
                unreadable_paths(&store).await,
                ["BDMV/STREAM/00001.m2ts", "BDMV/STREAM/00002.m2ts"]
            );
        })
        .await
        .expect("bounded");
    }

    /// The files of a run that found all of them held take the place of an
    /// earlier read's, though their records name no reader: nothing said of
    /// the earlier files is left to be taken for theirs.
    #[tokio::test]
    async fn a_delivered_pass_without_a_reader_replaces_what_was_said_of_an_earlier_read() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'reading', read_job_id = 'job-1',
                 reader_kind = 'make_mkv', hashes_unverified = 0,
                 earlier_copy_mode = 'whole_disc', earlier_read_job_id = 'job-0' WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            sqlx::query(
                "INSERT INTO optical_unreadable_files (optical_import_id, path) VALUES ('disc', 'BDMV/STREAM/00001.m2ts')",
            )
            .execute(&pool).await.unwrap();
            let held = OpticalReadReport {
                unreadable: vec![scryer_domain::OpticalUnreadableFile {
                    path: "BDMV/STREAM/00002.m2ts".into(),
                    bytes: Some(2048), doubt: scryer_domain::OpticalFileDoubt::Reported,
                }],
                hashes_unverified: true,
                ..Default::default()
            };
            // One that delivered nothing leaves the earlier read's as it was.
            assert!(store.note_optical_read_report("job-1", &held, false, now).await.unwrap());
            let row = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!((row.reader_kind, row.hashes_unverified), (Some(OpticalReaderKind::MakeMkv), false));
            assert_eq!(unreadable_paths(&store).await, ["BDMV/STREAM/00001.m2ts"]);

            assert!(store.note_optical_read_report("job-1", &held, true, now).await.unwrap());
            let row = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!((row.reader_kind, row.hashes_unverified), (None, true));
            assert_eq!(unreadable_paths(&store).await, ["BDMV/STREAM/00002.m2ts"]);
            let earlier: Option<String> =
                sqlx::query_scalar("SELECT earlier_copy_mode FROM optical_imports WHERE id = 'disc'")
                    .fetch_one(&pool).await.unwrap();
            assert_eq!(earlier, None);
        })
        .await
        .expect("bounded");
    }

    /// A title of a disc MakeMKV read whole waits for an answer; one MakeMKV
    /// wrote in a read of chosen titles does not.
    #[tokio::test]
    async fn a_title_makemkv_wrote_waits_for_no_answer() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO imports (id) VALUES ('import-1')").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "INSERT INTO disc_import_titles
                 (import_id, disc_title_id, episode_ids_json, state, created_at, updated_at)
                 VALUES ('import-1', '00001', '[]', 'pending', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .execute(&pool).await.unwrap();
            for (mode, waits) in [
                (OpticalCopyMode::WholeDisc, true),
                (OpticalCopyMode::SelectedTitles, false),
            ] {
                sqlx::query(
                    "UPDATE optical_imports SET read_phase = 'ready', selection_phase = 'confirmed',
                     import_id = 'import-1', reader_kind = 'make_mkv', copy_mode = ? WHERE id = 'disc'",
                )
                .bind(mode.as_str())
                .execute(&pool).await.unwrap();
                let read = store.optical_import("disc").await.unwrap().unwrap();
                assert_eq!(read.unreadable_pending, waits, "{mode:?}");
            }
        })
        .await
        .expect("bounded");
    }

    /// An import whose earlier read left a file it could not read whole is
    /// read again. Until the new read delivers its files, everything of the
    /// earlier one stands: a read that fails, is cancelled, was never queued
    /// or lost its job goes back to it, and only its own end is told.
    #[tokio::test]
    async fn a_read_again_that_delivers_nothing_goes_back_to_the_earlier_read() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO imports (id) VALUES ('import-1')").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'ready', selection_phase = 'confirmed',
                 import_id = 'import-1', reader_kind = 'free_mkv', read_job_id = 'job-0',
                 received_bytes = 700, total_bytes = 49000 WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            sqlx::query(
                "INSERT INTO disc_import_titles
                 (import_id, disc_title_id, episode_ids_json, state, unreadable_accepted, created_at, updated_at)
                 VALUES ('import-1', '00001', '[]', 'pending', 1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
                        ('import-1', '00002', '[]', 'pending', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .execute(&pool).await.unwrap();
            sqlx::query(
                "INSERT INTO optical_unreadable_files (optical_import_id, path) VALUES ('disc', 'BDMV/STREAM/00002.m2ts')",
            )
            .execute(&pool).await.unwrap();
            let queue = async |job: &str| {
                let queued = store
                    .queue_optical_read(&OpticalReadReservation {
                        id: "disc".into(),
                        job_id: job.into(),
                        title_id: "title".into(),
                        library_id: "library".into(),
                        quality_profile_id: "profile".into(),
                        copy_mode: OpticalCopyMode::SelectedTitles,
                        disc_place: OpticalPlace::default(),
                        chosen_bytes: Some(7700),
                        required_bytes: 1,
                held_bytes: 0,
                        free_bytes: 100,
                        answers: None,
                        at: now,
                    })
                    .await
                    .unwrap();
                assert_eq!(queued, OpticalReadQueued::Queued);
                let read = store.optical_import("disc").await.unwrap().unwrap();
                assert_eq!(read.copy_mode, OpticalCopyMode::SelectedTitles);
                // Not the disc's size: what the chosen titles take of it.
                assert_eq!(read.total_bytes, 7700);
                assert!(!read.earlier_read_kept);
            };
            let change = |job: &str, phase, code: Option<&str>| OpticalReadChange {
                id: "disc".into(),
                job_id: job.into(),
                state: OpticalImportState::Open,
                read_phase: phase,
                attention_code: code.map(str::to_owned),
                attempt: 1,
                received_bytes: 5,
                reader_progress: None,
                attempts: OpticalReadAttempts::default(),
                release_reservation: true,
                at: now,
            };
            let accepted = async || {
                sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM disc_import_titles WHERE unreadable_accepted")
                    .fetch_one(&pool).await.unwrap()
            };
            // Everything the earlier read left, and the code beside it.
            let stands = async |code: Option<&str>| {
                let read = store.optical_import("disc").await.unwrap().unwrap();
                assert_eq!(read.read_phase, OpticalReadPhase::Ready, "{code:?}");
                assert_eq!(read.read_job_id.as_deref(), Some("job-0"));
                assert_eq!(read.copy_mode, OpticalCopyMode::WholeDisc);
                assert_eq!(read.reader_kind, Some(OpticalReaderKind::FreeMkv));
                assert_eq!((read.received_bytes, read.reserved_bytes), (700, 0));
                assert_eq!(read.total_bytes, 49_000);
                assert_eq!(read.attention_code.as_deref(), code);
                assert_eq!(read.earlier_read_kept, code.is_some());
                assert!(!read.hashes_unverified && read.unreadable_pending);
                assert_eq!(
                    unreadable_paths(&store).await,
                    ["BDMV/STREAM/00002.m2ts"]
                );
                assert_eq!(accepted().await, 1);
                read
            };
            let report = OpticalReadReport {
                reader: Some(OpticalReaderKind::MakeMkv),
                hashes_unverified: true,
                detail: Some("the drive went away".into()),
                ..Default::default()
            };

            queue("job-1").await;
            assert!(store.change_optical_read(&change("job-1", OpticalReadPhase::Reading, None)).await.unwrap());
            assert!(store.note_optical_read_report("job-1", &report, false, now).await.unwrap());
            let failed = Some("OPTICAL_READER_FAILED");
            assert!(store.change_optical_read(&change("job-1", OpticalReadPhase::Failed, failed)).await.unwrap());
            let read = stands(failed).await;
            assert_eq!(read.read_detail.as_deref(), Some("the drive went away"));
            // Nothing late of the failed read changes the one kept.
            assert!(!store.change_optical_read(&change("job-1", OpticalReadPhase::Failed, failed)).await.unwrap());

            queue("job-2").await;
            assert!(store.change_optical_read(&change("job-2", OpticalReadPhase::None, None)).await.unwrap());
            stands(None).await;

            queue("job-3").await;
            assert!(store.unqueue_optical_read("disc", "job-3", now).await.unwrap());
            stands(None).await;

            queue("job-4").await;
            let lost = scryer_application::optical::refusal::OpticalReason::ReadIncomplete;
            assert_eq!(
                store.fail_optical_reads_without_job(&["disc".into()], lost, now).await.unwrap(),
                ["disc"]
            );
            stands(Some(lost.code())).await;

            // A read that delivered takes the earlier one's place: failing
            // after that, as when its files cannot be moved, fails the import.
            queue("job-5").await;
            assert!(store.note_optical_read_report("job-5", &report, true, now).await.unwrap());
            assert_eq!(accepted().await, 0);
            assert!(unreadable_paths(&store).await.is_empty());
            // One that never got to read the disc tells only how it ended.
            let before = store.optical_import("disc").await.unwrap().unwrap();
            let unread = OpticalReadReport { detail: Some("no reader ran".into()), ..Default::default() };
            assert!(store.note_optical_read_report("job-5", &unread, false, now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.read_detail.as_deref(), Some("no reader ran"));
            assert_eq!(
                (read.reader_kind, read.hashes_unverified, read.readers_tried_json),
                (before.reader_kind, before.hashes_unverified, before.readers_tried_json)
            );
            // Its attempts are kept with it, waiting for the next as well as
            // out of them.
            let waiting = OpticalReadAttempts {
                attempt: 1,
                finished_files: 4,
                total_files: 9,
                last_failure: Some(OpticalReadFailure::Stalled),
                retry_at: Some(now),
            };
            let spent = OpticalReadAttempts { attempt: 3, retry_at: None, ..waiting };
            for (phase, attempts) in [(OpticalReadPhase::Queued, waiting), (OpticalReadPhase::Paused, spent)] {
                let next = OpticalReadChange { attempts, ..change("job-5", phase, failed) };
                assert!(store.change_optical_read(&next).await.unwrap());
                let read = store.optical_import("disc").await.unwrap().unwrap();
                assert_eq!((read.read_phase, read.attempts), (phase, attempts));
            }
            assert!(!store.optical_drive_busy("worker", "drive").await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.total_bytes, 7700);
            assert_eq!(read.read_job_id.as_deref(), Some("job-5"));
            assert_eq!(read.reader_kind, Some(OpticalReaderKind::MakeMkv));
            assert!(!read.earlier_read_kept);
            // What it left is held for the next one, and only grows.
            for (job, held, noted) in [("job-1", 9, false), ("job-5", 9, true), ("job-5", 7, false)] {
                assert_eq!(
                    store.note_optical_read_held("disc", job, held, now).await.unwrap(),
                    noted,
                    "{job} {held}"
                );
            }
            assert_eq!(store.optical_import("disc").await.unwrap().unwrap().received_bytes, 9);

            // With no earlier read, one never queued leaves no job named.
            queue("job-6").await;
            assert!(store.unqueue_optical_read("disc", "job-6", now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!((read.read_phase, read.read_job_id), (OpticalReadPhase::None, None));
            assert_eq!(read.total_bytes, 49_000);
            // Nor does one taken back once it was queued.
            queue("job-7").await;
            assert!(store.change_optical_read(&change("job-7", OpticalReadPhase::None, None)).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!((read.read_phase, read.total_bytes), (OpticalReadPhase::None, 49_000));
            // A read of the whole disc after one of chosen titles is measured
            // against the disc.
            queue("job-8").await;
            assert!(store.change_optical_read(&change("job-8", OpticalReadPhase::Failed, failed)).await.unwrap());
            assert_eq!(store.optical_import("disc").await.unwrap().unwrap().total_bytes, 7700);
            let whole = OpticalReadReservation {
                id: "disc".into(),
                job_id: "job-9".into(),
                title_id: "title".into(),
                library_id: "library".into(),
                quality_profile_id: "profile".into(),
                copy_mode: OpticalCopyMode::WholeDisc,
                disc_place: OpticalPlace::default(),
                chosen_bytes: None,
                required_bytes: 1,
                held_bytes: 0,
                free_bytes: 100,
                answers: None,
                at: now,
            };
            assert_eq!(store.queue_optical_read(&whole).await.unwrap(), OpticalReadQueued::Queued);
            assert_eq!(store.optical_import("disc").await.unwrap().unwrap().total_bytes, 49_000);
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn a_read_keeps_its_reader_choice_and_its_report() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            create_sqlite(&pool).await;
            sqlx::raw_sql(
                "CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL);
                 CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL);",
            )
            .execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let row = OpticalImport::navigating(
                "disc".into(), "operator".into(), "worker".into(), "drive".into(), now,
            );
            assert!(store.create_optical_import(&row).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!((read.reader_choice, read.hashes_unverified), (None, false));

            // A disc still being inspected names no reader yet.
            assert!(!store.select_optical_reader("disc", Some(OpticalReaderKind::MakeMkv), now).await.unwrap());
            sqlx::query("UPDATE optical_imports SET read_phase = 'none' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            assert!(store.select_optical_reader("disc", Some(OpticalReaderKind::MakeMkv), now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.reader_choice, Some(OpticalReaderKind::MakeMkv));
            assert!(store.select_optical_reader("disc", Some(OpticalReaderKind::DvdCss), now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.reader_choice, Some(OpticalReaderKind::DvdCss));
            assert!(store.select_optical_reader("disc", None, now).await.unwrap());
            assert_eq!(store.optical_import("disc").await.unwrap().unwrap().reader_choice, None);

            sqlx::query("UPDATE optical_imports SET read_phase = 'reading', read_job_id = 'job-1' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            assert!(!store.select_optical_reader("disc", Some(OpticalReaderKind::FreeMkv), now).await.unwrap());
            let report = OpticalReadReport {
                evidence: None,
                reader: Some(OpticalReaderKind::MakeMkv),
                tried: vec![
                    scryer_domain::OpticalReaderTried {
                        reader: OpticalReaderKind::DvdCss,
                        end: Some("OPTICAL_READER_FAILED".into()),
                        cause: Some(scryer_domain::OpticalReadCause::new(
                            scryer_domain::OpticalReadCauseKind::DvdKeyNotFound,
                        )), read_bytes: Some(0), total_bytes: Some(4096) },
                    scryer_domain::OpticalReaderTried {
                        reader: OpticalReaderKind::FreeMkv,
                        end: Some("OPTICAL_READER_CANNOT_OPEN".into()),
                        cause: Some(scryer_domain::OpticalReadCause {
                            error: Some(7012),
                            ..scryer_domain::OpticalReadCause::new(
                                scryer_domain::OpticalReadCauseKind::ReaderError,
                            )
                        }), read_bytes: Some(1024), total_bytes: Some(4096) },
                    scryer_domain::OpticalReaderTried { reader: OpticalReaderKind::MakeMkv, end: None, cause: None, read_bytes: None, total_bytes: None },
                ],
                unreadable: vec![
                    scryer_domain::OpticalUnreadableFile {
                        path: "BDMV/STREAM/00002.m2ts".into(),
                        bytes: Some(4096), doubt: scryer_domain::OpticalFileDoubt::Reported,
                    },
                    scryer_domain::OpticalUnreadableFile {
                        path: "BDMV/STREAM/00001.m2ts".into(),
                        bytes: None, doubt: scryer_domain::OpticalFileDoubt::Reported,
                    },
                ],
                hashes_unverified: true,
                titles: Vec::new(),
                detail: Some("MakeMKV ended PASS_READER_FAILED: 2 of 3 listed files not as listed".into()),
                cause: Some(scryer_domain::OpticalReadCause {
                    file: Some("BDMV/STREAM/00001.m2ts".into()),
                    upload: Some(scryer_domain::OpticalUploadFault {
                        stage: scryer_domain::OpticalUploadStage::Finish,
                        kind: scryer_domain::OpticalUploadFaultKind::TimedOut,
                        status: Some(504),
                        refusal: Some(scryer_domain::OpticalUploadRefusal::StoreFailed),
                    }),
                    ..scryer_domain::OpticalReadCause::new(
                        scryer_domain::OpticalReadCauseKind::UploadFailed,
                    )
                }),
                held: None,
            };
            assert!(!store.note_optical_read_report("job-0", &report, true, now).await.unwrap());
            assert!(store.note_optical_read_report("job-1", &report, true, now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.reader_kind, Some(OpticalReaderKind::MakeMkv));
            assert!(read.hashes_unverified);
            let tried: Vec<scryer_domain::OpticalReaderTried> =
                serde_json::from_str(&read.readers_tried_json).unwrap();
            assert_eq!(tried, report.tried);
            assert_eq!(read.read_detail, report.detail);
            assert_eq!(read.read_cause, report.cause);
            assert_eq!(
                unreadable_paths(&store).await,
                ["BDMV/STREAM/00001.m2ts", "BDMV/STREAM/00002.m2ts"]
            );
            // More files than may be read back is an error, not a shorter
            // list.
            let db = StoreDatastore::sqlite(pool.clone(), Default::default());
            assert_eq!(unreadable_files_up_to(&db, "disc", 2).await.unwrap().len(), 2);
            assert!(unreadable_files_up_to(&db, "disc", 1).await.is_err());
            // Until its titles are confirmed any may play an unreadable
            // file; after that, one not checked yet or held for such files
            // keeps the disc needed, and one accepted does not.
            sqlx::query("INSERT INTO imports (id) VALUES ('import-1')").execute(&pool).await.unwrap();
            sqlx::query(
                "UPDATE optical_imports SET read_phase = 'ready', import_id = 'import-1' WHERE id = 'disc'",
            )
            .execute(&pool).await.unwrap();
            let needed = scryer_domain::OpticalDiscRelease::Needed;
            let removable = scryer_domain::OpticalDiscRelease::Removable;
            let release = || async {
                let read = store.optical_import("disc").await.unwrap().unwrap();
                let summary = store.optical_import_summary("disc").await.unwrap().unwrap();
                assert_eq!(read.unreadable_pending, summary.unreadable_pending);
                read.disc_release()
            };
            assert_eq!(release().await, needed);
            sqlx::query("UPDATE optical_imports SET selection_phase = 'confirmed' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            assert_eq!(release().await, removable, "no title plays an unreadable file");
            sqlx::query(
                "INSERT INTO disc_import_titles
                 (import_id, disc_title_id, episode_ids_json, state, created_at, updated_at)
                 VALUES ('import-1', '00001', '[]', 'pending', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .execute(&pool).await.unwrap();
            for (change, expected) in [
                ("state = 'pending'", needed),
                ("state = 'held', reason_code = 'OPTICAL_DISC_UNREADABLE', reason_facts_json = '{}'", needed),
                ("state = 'pending', unreadable_accepted = 1, reason_code = NULL, reason_facts_json = NULL", removable),
                ("state = 'placed', unreadable_accepted = 0", removable),
            ] {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "UPDATE disc_import_titles SET {change} WHERE import_id = 'import-1'"
                )))
                .execute(&pool).await.unwrap();
                assert_eq!(release().await, expected, "{change}");
            }
            sqlx::query("UPDATE optical_imports SET read_phase = 'reading' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            // The next report replaces the files of the one before, and what
            // was accepted of it for a title that is not placed.
            for (title, state) in [("00002", "pending"), ("00003", "held"), ("00004", "placed")] {
                sqlx::query(
                    "INSERT INTO disc_import_titles
                     (import_id, disc_title_id, episode_ids_json, state, unreadable_accepted, created_at, updated_at)
                     VALUES ('import-1', ?, '[]', ?, 1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                )
                .bind(title).bind(state)
                .execute(&pool).await.unwrap();
            }
            let clean = OpticalReadReport {
                reader: Some(OpticalReaderKind::FreeMkv),
                unreadable: Vec::new(),
                ..report.clone()
            };
            assert!(store.note_optical_read_report("job-1", &clean, true, now).await.unwrap());
            assert!(unreadable_paths(&store).await.is_empty());
            let accepted: Vec<(String,)> = sqlx::query_as(
                "SELECT disc_title_id FROM disc_import_titles WHERE unreadable_accepted = 1",
            )
            .fetch_all(&pool).await.unwrap();
            assert_eq!(accepted, [("00004".to_string(),)]);

            // The disc of a read still running is not noted as ejected.
            let eject = scryer_domain::OpticalDiscEject::Failed;
            assert!(!store.note_optical_disc_eject("disc", eject, Some(OpticalEjectCode::DriveBusy), now).await.unwrap());
            sqlx::query("UPDATE optical_imports SET read_phase = 'ready' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.disc_release(), scryer_domain::OpticalDiscRelease::Removable);
            assert!(store.note_optical_disc_eject("disc", eject, Some(OpticalEjectCode::DriveBusy), now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(
                (read.disc_release(), read.disc_eject_code),
                (scryer_domain::OpticalDiscRelease::EjectFailed, Some(OpticalEjectCode::DriveBusy))
            );
            // How fetching the menu ahead ended is kept beside the read.
            use scryer_domain::OpticalMenuFetch;
            assert_eq!(read.menu_fetch, None);
            let missing = OpticalMenuFetch::LibraryMissing;
            assert!(store.note_optical_menu_fetch("disc", missing, now).await.unwrap());
            assert!(!store.note_optical_menu_fetch("other", missing, now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.menu_fetch, Some(missing));
            // An outcome this build does not know is a fetch that failed.
            sqlx::query("UPDATE optical_imports SET menu_fetch = 'LATER' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.menu_fetch, Some(OpticalMenuFetch::Failed));
            // A code this build does not know is an eject that failed.
            sqlx::query("UPDATE optical_imports SET disc_eject_code = 'OPTICAL_LATER' WHERE id = 'disc'")
                .execute(&pool).await.unwrap();
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.disc_eject_code, Some(OpticalEjectCode::Failed));
            // Once ejected, an eject refused later does not take it back.
            let ejected = scryer_domain::OpticalDiscEject::Ejected;
            assert!(store.note_optical_disc_eject("disc", ejected, None, now).await.unwrap());
            assert!(!store.note_optical_disc_eject("disc", eject, Some(OpticalEjectCode::DriveBusy), now).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(read.disc_release(), scryer_domain::OpticalDiscRelease::Ejected);
            // The next change to the read forgets it.
            let change = OpticalReadChange {
                id: "disc".into(),
                job_id: "job-1".into(),
                state: OpticalImportState::Open,
                read_phase: OpticalReadPhase::Ready,
                attention_code: None,
                attempt: 1,
                received_bytes: 0,
                reader_progress: None,
                attempts: OpticalReadAttempts::default(),
                release_reservation: true,
                at: now,
            };
            assert!(store.change_optical_read(&change).await.unwrap());
            let read = store.optical_import("disc").await.unwrap().unwrap();
            assert_eq!(
                (read.disc_release(), read.disc_eject_code),
                (scryer_domain::OpticalDiscRelease::Removable, None)
            );
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn reads_reserve_space_together_and_expire_only_when_idle() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)")
                .execute(&pool)
                .await
                .unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            for (id, drive) in [("first", "a"), ("second", "b"), ("third", "a")] {
                let mut row = OpticalImport::navigating(
                    id.into(),
                    "operator".into(),
                    "worker".into(),
                    drive.into(),
                    now,
                );
                assert!(store.create_optical_import(&row).await.unwrap());
                row.read_phase = OpticalReadPhase::None;
                row.disc_type = Some(OpticalDiscType::BluRay);
                row.disc_fingerprint = Some("cd".repeat(32));
                row.total_bytes = 30;
                assert!(store.finish_optical_navigation(&row).await.unwrap());
            }
            let reserve = |id: &str, required: u64, free: u64| OpticalReadReservation {
                id: id.into(),
                job_id: format!("job-{id}"),
                title_id: "title".into(),
                library_id: "library".into(),
                quality_profile_id: "profile".into(),
                copy_mode: OpticalCopyMode::WholeDisc,
                disc_place: OpticalPlace::default(),
                chosen_bytes: None,
                required_bytes: required,
                held_bytes: 0,
                free_bytes: free,
                answers: None,
                at: now,
            };
            assert_eq!(
                store
                    .queue_optical_read(&reserve("first", 60, 100))
                    .await
                    .unwrap(),
                OpticalReadQueued::Queued
            );
            assert_eq!(
                store
                    .queue_optical_read(&reserve("first", 60, 100))
                    .await
                    .unwrap(),
                OpticalReadQueued::NotReady
            );
            // The first read holds 60 of the 100 free bytes.
            assert_eq!(
                store
                    .queue_optical_read(&reserve("second", 60, 100))
                    .await
                    .unwrap(),
                OpticalReadQueued::Short {
                    required: 60,
                    available: 40
                }
            );
            // What a read already has takes no more room.
            let resumed = OpticalReadReservation {
                held_bytes: 40,
                ..reserve("second", 90, 100)
            };
            assert_eq!(
                store.queue_optical_read(&resumed).await.unwrap(),
                OpticalReadQueued::Short {
                    required: 50,
                    available: 40
                }
            );
            // Another import on the same drive waits for it.
            assert_eq!(
                store
                    .queue_optical_read(&reserve("third", 1, 100))
                    .await
                    .unwrap(),
                OpticalReadQueued::DriveBusy
            );

            let change = |id: &str, job: &str, phase, received, release| OpticalReadChange {
                id: id.into(),
                job_id: job.into(),
                state: OpticalImportState::Open,
                read_phase: phase,
                attention_code: None,
                attempt: 1,
                received_bytes: received,
                reader_progress: None,
                attempts: OpticalReadAttempts::default(),
                release_reservation: release,
                at: now,
            };
            assert!(
                !store
                    .change_optical_read(&change(
                        "first",
                        "job-other",
                        OpticalReadPhase::Reading,
                        30,
                        false
                    ))
                    .await
                    .unwrap()
            );
            // The reader's progress is kept beside the bytes received.
            let reader =
                OpticalReaderProgress::new(70, 90, Some(OpticalReaderPhase::Finished))
                    .by(Some(OpticalReaderKind::MakeMkv));
            assert!(
                store
                    .change_optical_read(&OpticalReadChange {
                        reader_progress: Some(reader),
                        ..change("first", "job-first", OpticalReadPhase::Reading, 0, false)
                    })
                    .await
                    .unwrap()
            );
            let read = store.optical_import("first").await.unwrap().unwrap();
            assert_eq!((read.received_bytes, read.reader_progress), (0, Some(reader)));
            // A row from before the phase was kept goes by its bytes.
            for (bytes, phase) in [(70, OpticalReaderPhase::Reading), (90, OpticalReaderPhase::Finished)] {
                sqlx::query("UPDATE optical_imports SET reader_phase = NULL, reader_read_bytes = ? WHERE id = 'first'")
                    .bind(bytes)
                    .execute(&pool)
                    .await
                    .unwrap();
                let read = store.optical_import("first").await.unwrap().unwrap();
                assert_eq!(read.reader_progress.map(|progress| progress.phase), Some(phase));
            }
            // Bytes received count against the reservation once.
            assert!(
                store
                    .change_optical_read(&change(
                        "first",
                        "job-first",
                        OpticalReadPhase::Reading,
                        30,
                        false
                    ))
                    .await
                    .unwrap()
            );
            let read = store.optical_import("first").await.unwrap().unwrap();
            assert_eq!(read.reader_progress, None);
            assert_eq!(
                store
                    .queue_optical_read(&reserve("second", 60, 100))
                    .await
                    .unwrap(),
                OpticalReadQueued::Queued
            );
            assert!(
                store
                    .change_optical_read(&change(
                        "first",
                        "job-first",
                        OpticalReadPhase::Ready,
                        30,
                        true
                    ))
                    .await
                    .unwrap()
            );
            assert_eq!(
                store.ready_optical_imports().await.unwrap(),
                [ReadyOpticalImport {
                    id: "first".to_string(),
                    read_job_id: Some("job-first".to_string()),
                    copy_mode: OpticalCopyMode::WholeDisc,
                    disc_place: OpticalDiscPlace::Scryer,
                }]
            );

            let code = scryer_application::optical::refusal::OpticalReason::CopyExpired;
            assert!(
                store
                    .expire_optical_imports(now, code)
                    .await
                    .unwrap()
                    .is_empty()
            );
            let later = now + chrono::Duration::days(scryer_domain::OPTICAL_COPY_LIFETIME_DAYS + 1);
            // A queued read keeps its import open; the others expire.
            let mut expired = store.expire_optical_imports(later, code).await.unwrap();
            expired.sort();
            assert_eq!(expired, ["first", "third"]);
            let first = store.optical_import("first").await.unwrap().unwrap();
            assert_eq!(first.state, OpticalImportState::Expired);
            assert_eq!(first.attention_code.as_deref(), Some(code.code()));
            assert_eq!(
                store.optical_import("second").await.unwrap().unwrap().state,
                OpticalImportState::Open
            );
            assert!(
                store
                    .expire_optical_imports(later, code)
                    .await
                    .unwrap()
                    .is_empty()
            );
        })
        .await
        .expect("bounded optical read fixture");
    }

    #[tokio::test]
    async fn imports_list_newest_first_by_library_and_cancel_once() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)")
                .execute(&pool)
                .await
                .unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let base = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            for (at, (id, drive)) in [("a", "1"), ("b", "2"), ("c", "3"), ("d", "4")]
                .into_iter()
                .enumerate()
            {
                let mut row = OpticalImport::navigating(
                    id.into(),
                    "operator".into(),
                    "worker".into(),
                    drive.into(),
                    base + chrono::Duration::seconds(at as i64),
                );
                assert!(store.create_optical_import(&row).await.unwrap());
                row.selection_json = Some("{}".into());
                row.read_phase = OpticalReadPhase::None;
                row.disc_type = Some(OpticalDiscType::BluRay);
                row.disc_fingerprint = Some("cd".repeat(32));
                assert!(store.finish_optical_navigation(&row).await.unwrap());
            }
            // "b" is started in library one, "c" in library two.
            for (id, library) in [("b", "one"), ("c", "two")] {
                let reservation = OpticalReadReservation {
                    id: id.into(),
                    job_id: format!("job-{id}"),
                    title_id: format!("title-{id}"),
                    library_id: library.into(),
                    quality_profile_id: format!("profile-{id}"),
                    copy_mode: OpticalCopyMode::WholeDisc,
                    disc_place: OpticalPlace::default(),
                    chosen_bytes: None,
                    required_bytes: 1,
                held_bytes: 0,
                    free_bytes: 100,
                        answers: None,
                    at: base,
                };
                assert_eq!(
                    store.queue_optical_read(&reservation).await.unwrap(),
                    OpticalReadQueued::Queued
                );
            }
            let ids =
                |rows: Vec<OpticalImport>| rows.into_iter().map(|row| row.id).collect::<Vec<_>>();
            let mut listing = OpticalImportListing {
                state: None,
                library_ids: None,
                unplaced_owner: None,
                after: None,
                limit: 10,
            };
            assert_eq!(
                ids(store.list_optical_imports(&listing).await.unwrap()),
                ["d", "c", "b", "a"]
            );
            listing.library_ids = Some(vec!["one".into()]);
            let page = store.list_optical_imports(&listing).await.unwrap();
            assert!(page.iter().all(|row| row.selection_json.is_none()));
            assert_eq!(ids(page), ["d", "b", "a"]);
            listing.library_ids = Some(Vec::new());
            assert_eq!(
                ids(store.list_optical_imports(&listing).await.unwrap()),
                ["d", "a"]
            );
            // An import with no library yet is listed to its owner alone.
            listing.unplaced_owner = Some("operator".into());
            assert_eq!(
                ids(store.list_optical_imports(&listing).await.unwrap()),
                ["d", "a"]
            );
            listing.unplaced_owner = Some("someone-else".into());
            assert!(store.list_optical_imports(&listing).await.unwrap().is_empty());
            listing.library_ids = Some(vec!["one".into()]);
            assert_eq!(ids(store.list_optical_imports(&listing).await.unwrap()), ["b"]);
            listing.library_ids = None;
            assert_eq!(
                ids(store.list_optical_imports(&listing).await.unwrap()),
                ["c", "b"]
            );
            listing.unplaced_owner = None;
            listing.library_ids = None;
            listing.limit = 2;
            let first = store.list_optical_imports(&listing).await.unwrap();
            let last = first.last().unwrap();
            listing.after = Some((last.created_at, last.id.clone()));
            assert_eq!(
                ids(store.list_optical_imports(&listing).await.unwrap()),
                ["b", "a"]
            );
            // A long library list is read in chunks and gives the page one
            // statement gives.
            listing.after = None;
            listing.limit = 10;
            listing.library_ids = Some(vec!["two".into(), "one".into(), "one".into()]);
            let whole = ids(list_chunked(&store.datastore, &listing, 10).await.unwrap());
            assert_eq!(whole, ["d", "c", "b", "a"]);
            assert_eq!(ids(list_chunked(&store.datastore, &listing, 1).await.unwrap()), whole);
            listing.limit = 3;
            assert_eq!(
                ids(list_chunked(&store.datastore, &listing, 1).await.unwrap()),
                ["d", "c", "b"]
            );
            listing.library_ids = None;
            listing.limit = 2;

            sqlx::query("INSERT INTO titles (id, name, facet) VALUES ('title-b', 'Synthetic Film', 'movie')")
                .execute(&pool)
                .await
                .unwrap();
            sqlx::query("INSERT INTO quality_profiles (id, name) VALUES ('profile-b', 'Synthetic Profile')")
                .execute(&pool)
                .await
                .unwrap();
            let summary = store.optical_import_summary("b").await.unwrap().unwrap();
            assert_eq!(
                (summary.quality_profile_id.as_deref(), summary.quality_profile_name.as_deref()),
                (Some("profile-b"), Some("Synthetic Profile"))
            );
            let unnamed = store.optical_import_summary("c").await.unwrap().unwrap();
            assert_eq!(
                (unnamed.quality_profile_id.as_deref(), unnamed.quality_profile_name),
                (Some("profile-c"), None)
            );
            assert_eq!(
                (summary.title_id.as_deref(), summary.library_id.as_deref()),
                (Some("title-b"), Some("one"))
            );
            assert_eq!(
                (summary.title_name.as_deref(), summary.title_facet.as_deref()),
                (Some("Synthetic Film"), Some("movie"))
            );
            let listed = store
                .list_optical_imports(&OpticalImportListing {
                    state: None,
                    library_ids: None,
                    unplaced_owner: None,
                    after: None,
                    limit: 10,
                })
                .await
                .unwrap();
            let named: Vec<_> = listed
                .iter()
                .map(|row| (row.id.as_str(), row.title_name.as_deref()))
                .collect();
            assert_eq!(
                named,
                [("d", None), ("c", None), ("b", Some("Synthetic Film")), ("a", None)]
            );
            assert!(summary.selection_json.is_none());
            assert_eq!(
                store
                    .optical_import("a")
                    .await
                    .unwrap()
                    .unwrap()
                    .selection_json
                    .as_deref(),
                Some("{}")
            );

            assert_eq!(
                store
                    .open_optical_import_on_drive("worker", "2")
                    .await
                    .unwrap(),
                Some(("b".into(), "operator".into(), OpticalReadPhase::Queued))
            );
            let asked = ["a".to_owned(), "b".to_owned(), "none".to_owned()];
            assert!(store.ended_optical_imports_among(&asked).await.unwrap().is_empty());
            assert!(store.cancel_optical_import("b", base).await.unwrap());
            assert!(!store.cancel_optical_import("b", base).await.unwrap());
            // Only the ended import: an open one and an id no row has stay out.
            assert_eq!(
                store.ended_optical_imports_among(&asked).await.unwrap(),
                ["b".to_owned()]
            );
            let cancelled = store.optical_import("b").await.unwrap().unwrap();
            assert_eq!(
                (cancelled.state, cancelled.reserved_bytes),
                (OpticalImportState::Cancelled, 0)
            );
            assert_eq!(
                store
                    .open_optical_import_on_drive("worker", "2")
                    .await
                    .unwrap(),
                None
            );
            listing = OpticalImportListing {
                state: Some(OpticalImportState::Cancelled),
                library_ids: None,
                unplaced_owner: None,
                after: None,
                limit: 10,
            };
            assert_eq!(
                ids(store.list_optical_imports(&listing).await.unwrap()),
                ["b"]
            );
            listing.state = Some(OpticalImportState::Open);
            assert_eq!(
                ids(store.list_optical_imports(&listing).await.unwrap()),
                ["d", "c", "a"]
            );
        })
        .await
        .expect("bounded optical listing fixture");
    }

    #[tokio::test]
    async fn stale_navigations_end_unless_a_task_still_runs_them() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)")
                .execute(&pool)
                .await
                .unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let navigating = |id: &str, worker: &str, drive: &str| {
                OpticalImport::navigating(
                    id.into(),
                    "operator".into(),
                    worker.into(),
                    drive.into(),
                    now,
                )
            };
            for row in [
                navigating("a-stale", "worker", "one"),
                navigating("b-running", "worker", "two"),
                navigating("c-elsewhere", "other", "one"),
            ] {
                assert!(store.create_optical_import(&row).await.unwrap());
            }
            let mut inspected = navigating("d-inspected", "worker", "three");
            assert!(store.create_optical_import(&inspected).await.unwrap());
            inspected.read_phase = OpticalReadPhase::None;
            assert!(store.finish_optical_navigation(&inspected).await.unwrap());

            let running: std::collections::HashSet<String> = ["b-running".to_owned()].into();
            let code = scryer_application::optical::refusal::OpticalReason::WorkerDisconnected;
            let later = now + chrono::Duration::minutes(5);
            let ended = store
                .end_stale_optical_navigation(Some("worker"), &running, code, later)
                .await
                .unwrap();
            assert_eq!(
                ended,
                [EndedOpticalNavigation {
                    id: "a-stale".into(),
                    still_open: false
                }]
            );
            let stale = store.optical_import("a-stale").await.unwrap().unwrap();
            assert_eq!(stale.state, OpticalImportState::Failed);
            assert_eq!(stale.read_phase, OpticalReadPhase::NavigationFailed);
            assert_eq!(stale.attention_code.as_deref(), Some(code.code()));
            assert_eq!(stale.updated_at, later);
            assert!(!store.optical_drive_busy("worker", "one").await.unwrap());
            assert!(store.optical_drive_busy("worker", "two").await.unwrap());
            assert!(store.optical_drive_busy("other", "one").await.unwrap());
            assert_eq!(
                store.optical_import("d-inspected").await.unwrap().unwrap(),
                inspected
            );

            // Nothing stale: nothing is written.
            let ended = store
                .end_stale_optical_navigation(Some("worker"), &running, code, later)
                .await
                .unwrap();
            assert!(ended.is_empty());
            // At start-up every navigation nothing runs ends, on any worker.
            let ended = store
                .end_stale_optical_navigation(None, &Default::default(), code, later)
                .await
                .unwrap();
            let ended: Vec<_> = ended.into_iter().map(|each| each.id).collect();
            assert_eq!(ended, ["b-running", "c-elsewhere"]);
        })
        .await
        .expect("bounded optical import fixture");
    }

    #[tokio::test]
    async fn a_title_scan_takes_the_drive_and_leaves_the_import_open_however_it_ends() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)")
                .execute(&pool)
                .await
                .unwrap();
            create_sqlite(&pool).await;
            sqlx::query("CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL)").execute(&pool).await.unwrap();
            sqlx::query("CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)").execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let navigating = |id: &str| {
                OpticalImport::navigating(
                    id.into(),
                    "operator".into(),
                    "worker".into(),
                    "one".into(),
                    now,
                )
            };
            let mut first = navigating("first");
            assert!(store.create_optical_import(&first).await.unwrap());
            // Its disc is not inspected yet.
            assert_eq!(
                store.start_optical_title_scan("first", now).await.unwrap(),
                OpticalTitleScanStart::NotReady
            );
            first.read_phase = OpticalReadPhase::None;
            assert!(store.finish_optical_navigation(&first).await.unwrap());

            // Another inspection holds the drive.
            let mut second = navigating("second");
            assert!(store.create_optical_import(&second).await.unwrap());
            assert_eq!(
                store.start_optical_title_scan("first", now).await.unwrap(),
                OpticalTitleScanStart::DriveBusy
            );
            second.read_phase = OpticalReadPhase::None;
            assert!(store.finish_optical_navigation(&second).await.unwrap());

            // A scan holds the drive, and runs once.
            assert_eq!(
                store.start_optical_title_scan("first", now).await.unwrap(),
                OpticalTitleScanStart::Started
            );
            assert!(store.optical_drive_busy("worker", "one").await.unwrap());
            for id in ["first", "second"] {
                assert_ne!(
                    store.start_optical_title_scan(id, now).await.unwrap(),
                    OpticalTitleScanStart::Started
                );
            }
            let row = store.optical_import("first").await.unwrap().unwrap();
            assert_eq!(row.read_phase, OpticalReadPhase::Navigating);
            assert_eq!(row.title_scan, OpticalTitleScan::Scanning);

            // Failed: the import stays open and says why; it can scan again.
            let code = scryer_application::optical::refusal::OpticalReason::WorkerDisconnected;
            assert!(
                store
                    .finish_optical_title_scan("first", Some(code), now)
                    .await
                    .unwrap()
            );
            let row = store.optical_import("first").await.unwrap().unwrap();
            assert_eq!(row.state, OpticalImportState::Open);
            assert_eq!(row.read_phase, OpticalReadPhase::None);
            assert_eq!(row.title_scan, OpticalTitleScan::Failed);
            assert_eq!(row.title_scan_code.as_deref(), Some(code.code()));
            assert_eq!(row.attention_code, None);
            assert!(!store.optical_drive_busy("worker", "one").await.unwrap());
            // Late: the scan is no longer the import's.
            assert!(
                !store
                    .finish_optical_title_scan("first", None, now)
                    .await
                    .unwrap()
            );

            // One nothing runs any more ends the same way, its folder kept.
            assert_eq!(
                store.start_optical_title_scan("first", now).await.unwrap(),
                OpticalTitleScanStart::Started
            );
            let ended = store
                .end_stale_optical_navigation(Some("worker"), &Default::default(), code, now)
                .await
                .unwrap();
            assert_eq!(
                ended,
                [EndedOpticalNavigation {
                    id: "first".into(),
                    still_open: true
                }]
            );
            let row = store.optical_import("first").await.unwrap().unwrap();
            assert_eq!(row.state, OpticalImportState::Open);
            assert_eq!(row.read_phase, OpticalReadPhase::None);
            assert_eq!(row.title_scan, OpticalTitleScan::Failed);
            assert_eq!(row.title_scan_code.as_deref(), Some(code.code()));

            assert_eq!(
                store.start_optical_title_scan("first", now).await.unwrap(),
                OpticalTitleScanStart::Started
            );
            assert!(
                store
                    .finish_optical_title_scan("first", None, now)
                    .await
                    .unwrap()
            );
            let row = store.optical_import("first").await.unwrap().unwrap();
            assert_eq!(row.title_scan, OpticalTitleScan::Ready);
            assert_eq!(row.title_scan_code, None);
        })
        .await
        .expect("bounded optical import fixture");
    }

    /// The optical import indexes serve the same reads on Postgres. Skipped
    /// unless `SCRYER_TEST_POSTGRES_URL` names a reachable server.
    #[tokio::test]
    async fn postgres_optical_import_reads_use_their_indexes() {
        let Some(url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        else {
            eprintln!(
                "skipping PostgreSQL optical import plans; SCRYER_TEST_POSTGRES_URL is not set"
            );
            return;
        };
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .expect("connect to postgres");
        let mut tx = pool.begin().await.unwrap();
        let schema = format!(
            "scryer_optical_{}",
            scryer_domain::Id::new().0.replace('-', "_")
        );
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SET LOCAL search_path TO {schema}"
        )))
        .execute(&mut *tx)
        .await
        .unwrap();
        sqlx::query("CREATE TABLE imports (id text PRIMARY KEY NOT NULL)")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(POSTGRES))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(POSTGRES_READER_CHOICE))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(POSTGRES_HASHES))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(POSTGRES_DISC_EJECT))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(POSTGRES_READER_PROGRESS))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(POSTGRES_PROFILE))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(disc_titles_table(POSTGRES_DISC_TITLES)))
            .execute(&mut *tx)
            .await
            .unwrap();
        // A small table is read whole by the planner; ask for the plan the
        // indexes give.
        sqlx::query("SET LOCAL enable_seqscan = off")
            .execute(&mut *tx)
            .await
            .unwrap();
        for (sql, index) in [
            (
                "SELECT id FROM optical_imports WHERE worker_id = 'w' AND drive_id = 'd' AND state = 'open' AND read_phase IN ('navigating', 'queued', 'reading') LIMIT 1",
                "idx_optical_imports_active_drive",
            ),
            (
                "SELECT id FROM optical_imports WHERE state = 'open' AND worker_id = 'w' AND read_phase = 'navigating' ORDER BY id",
                "idx_optical_imports_open_worker",
            ),
            (
                "SELECT id FROM optical_imports WHERE state = 'open' AND read_phase = 'navigating'",
                "idx_optical_imports_",
            ),
            (
                "SELECT id FROM optical_imports WHERE state = 'open' AND expires_at < now() ORDER BY expires_at, id LIMIT 1",
                "idx_optical_imports_expires",
            ),
            (
                "SELECT id FROM optical_imports WHERE state <> 'open' AND import_id IS NULL AND updated_at < now() LIMIT 1",
                "idx_optical_imports_history",
            ),
        ] {
            let rows: Vec<(String,)> =
                sqlx::query_as(sqlx::AssertSqlSafe(format!("EXPLAIN {sql}")))
                    .fetch_all(&mut *tx)
                    .await
                    .unwrap();
            let plan = rows
                .into_iter()
                .map(|(line,)| line)
                .collect::<Vec<_>>()
                .join("\n");
            assert!(plan.contains(index), "{sql}: {plan}");
        }
        tx.rollback().await.unwrap();
    }
}
