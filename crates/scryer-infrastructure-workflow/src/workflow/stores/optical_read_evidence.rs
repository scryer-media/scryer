//! What a worker's look at the bytes of an import's whole-disc read found:
//! a header, a row for each title, and one for each check and kind of fault
//! of a title. At most 99 titles, with six checks and eight kinds of fault
//! each, so each table is written by one statement.
use scryer_application::AppResult;
use scryer_domain::{
    OpticalCheckOutcome, OpticalCheckRan, OpticalDescrambleCounts, OpticalReadCheck,
    OpticalReadEvidence, OpticalReread, OpticalSectorFault, OpticalTitleEvidence,
    OpticalTitleFault, OpticalTitleVerdict, OpticalUndecided,
};

use super::optical_import::invalid;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

/// The rows of the titles, checks and faults go with it.
const CLEAR: &str = "DELETE FROM optical_read_evidence WHERE optical_import_id = {}";

/// The header and every title in one statement, so no title is ever missing
/// from an answer that another read is taking the place of. By primary keys.
const TITLES: &str = "SELECT e.undecided AS read_undecided, e.reread, t.title_number, t.verdict,
        t.undecided, t.expected_sectors, t.walked_sectors, t.bad_sectors, t.descramble_passed,
        t.descramble_failed, t.descramble_untested, t.descramble_unproven
    FROM optical_imports o
    JOIN optical_read_evidence e
      ON e.optical_import_id = o.id AND e.read_job_id = o.read_job_id
    LEFT JOIN optical_title_evidence t ON t.optical_import_id = e.optical_import_id
    WHERE o.id = {} ORDER BY t.title_number";

const CHECKS: &str = "SELECT title_number, check_kind, outcome FROM optical_title_checks
    WHERE optical_import_id = {} ORDER BY title_number, check_kind";

const FAULTS: &str = "SELECT title_number, kind, sectors, first_path, first_sector
    FROM optical_title_faults WHERE optical_import_id = {}
    ORDER BY title_number, sectors DESC, kind";

/// Put what the read `job_id` found in the place of what was known of the
/// import's earlier one, in the unit of work that keeps the read's report.
pub(super) async fn replace(
    tx: &mut SqlTx<'_>,
    optical_id: &str,
    job_id: &str,
    evidence: Option<&OpticalReadEvidence>,
) -> AppResult<()> {
    let import = || SqlArg::Text(optical_id.to_owned());
    SqlRuntime::execute(SqlExec::Tx(tx), CLEAR, &[import()]).await?;
    let Some(evidence) = evidence else {
        return Ok(());
    };
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO optical_read_evidence (optical_import_id, read_job_id, undecided, reread)
         VALUES ({}, {}, {}, {})",
        &[
            import(),
            SqlArg::Text(job_id.to_owned()),
            SqlArg::OptText(evidence.undecided.map(|why| why.as_str().to_owned())),
            SqlArg::OptText(evidence.reread.map(|reread| reread.as_str().to_owned())),
        ],
    )
    .await?;
    let titles = evidence
        .titles
        .iter()
        .map(|title| {
            vec![
                import(),
                SqlArg::I64(title.title.into()),
                SqlArg::Text(title.verdict.as_str().to_owned()),
                SqlArg::OptText(title.undecided.map(|why| why.as_str().to_owned())),
                count(title.expected_sectors),
                count(title.walked_sectors),
                count(title.bad_sectors),
                count(title.descramble.passed),
                count(title.descramble.failed),
                count(title.descramble.untested),
                count(title.descramble.unproven),
            ]
        })
        .collect();
    insert(
        tx,
        "optical_title_evidence (optical_import_id, title_number, verdict, undecided,
            expected_sectors, walked_sectors, bad_sectors, descramble_passed, descramble_failed,
            descramble_untested, descramble_unproven)",
        titles,
    )
    .await?;
    let checks = evidence
        .titles
        .iter()
        .flat_map(|title| {
            title.checks.iter().map(|ran| {
                vec![
                    import(),
                    SqlArg::I64(title.title.into()),
                    SqlArg::Text(ran.check.as_str().to_owned()),
                    SqlArg::Text(ran.outcome.as_str().to_owned()),
                ]
            })
        })
        .collect();
    insert(
        tx,
        "optical_title_checks (optical_import_id, title_number, check_kind, outcome)",
        checks,
    )
    .await?;
    let faults = evidence
        .titles
        .iter()
        .flat_map(|title| {
            title.faults.iter().map(|fault| {
                vec![
                    import(),
                    SqlArg::I64(title.title.into()),
                    SqlArg::Text(fault.kind.as_str().to_owned()),
                    count(fault.sectors),
                    SqlArg::OptText(fault.first_path.clone()),
                    count(fault.first_sector),
                ]
            })
        })
        .collect();
    insert(
        tx,
        "optical_title_faults
            (optical_import_id, title_number, kind, sectors, first_path, first_sector)",
        faults,
    )
    .await
}

/// Write `rows`, each with as many values as `into` names columns.
async fn insert(tx: &mut SqlTx<'_>, into: &str, rows: Vec<Vec<SqlArg>>) -> AppResult<()> {
    if rows.is_empty() {
        return Ok(());
    }
    let marks = rows
        .iter()
        .map(|row| format!("({})", vec!["{}"; row.len()].join(", ")))
        .collect::<Vec<_>>()
        .join(", ");
    let args: Vec<SqlArg> = rows.into_iter().flatten().collect();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!("INSERT INTO {into} VALUES {marks}"),
        &args,
    )
    .await
    .map(|_| ())
}

fn count(sectors: u64) -> SqlArg {
    SqlArg::I64(i64::try_from(sectors).unwrap_or(i64::MAX))
}

/// What was found of the last read of `optical_id`; `None` when nothing
/// looked at its files.
pub(super) async fn read(
    db: &StoreDatastore,
    optical_id: &str,
) -> AppResult<Option<OpticalReadEvidence>> {
    let import = [SqlArg::Text(optical_id.to_owned())];
    let rows = SqlRuntime::fetch_all(db.read_exec(), TITLES, &import).await?;
    let Some(header) = rows.first() else {
        return Ok(None);
    };
    let mut evidence = OpticalReadEvidence {
        undecided: undecided(header, "read_undecided")?,
        reread: header
            .opt_text("reread")?
            .map(|code| OpticalReread::parse(&code).ok_or_else(|| invalid("disc re-read")))
            .transpose()?,
        titles: Vec::with_capacity(rows.len()),
    };
    for row in &rows {
        // A header without titles is one row without any.
        if let Some(number) = row.opt_i64("title_number")? {
            evidence.titles.push(title(row, number)?);
        }
    }
    if evidence.titles.is_empty() {
        return Ok(Some(evidence));
    }
    // In order of the title's number, as the titles are.
    let place = |titles: &[OpticalTitleEvidence], row: &SqlRow| -> AppResult<Option<usize>> {
        let number = title_number(row.i64("title_number")?)?;
        Ok(titles
            .binary_search_by_key(&number, |title| title.title)
            .ok())
    };
    for row in SqlRuntime::fetch_all(db.read_exec(), CHECKS, &import).await? {
        if let Some(at) = place(&evidence.titles, &row)? {
            evidence.titles[at].checks.push(OpticalCheckRan {
                check: OpticalReadCheck::parse(&row.text("check_kind")?)
                    .ok_or_else(|| invalid("disc read check"))?,
                outcome: OpticalCheckOutcome::parse(&row.text("outcome")?)
                    .ok_or_else(|| invalid("disc read check outcome"))?,
            });
        }
    }
    for row in SqlRuntime::fetch_all(db.read_exec(), FAULTS, &import).await? {
        if let Some(at) = place(&evidence.titles, &row)? {
            evidence.titles[at].faults.push(OpticalTitleFault {
                kind: OpticalSectorFault::parse(&row.text("kind")?)
                    .ok_or_else(|| invalid("disc sector fault"))?,
                sectors: sectors(&row, "sectors")?,
                first_path: row.opt_text("first_path")?,
                first_sector: sectors(&row, "first_sector")?,
            });
        }
    }
    Ok(Some(evidence))
}

fn title(row: &SqlRow, number: i64) -> AppResult<OpticalTitleEvidence> {
    Ok(OpticalTitleEvidence {
        title: title_number(number)?,
        verdict: OpticalTitleVerdict::parse(&row.text("verdict")?)
            .ok_or_else(|| invalid("disc title verdict"))?,
        undecided: undecided(row, "undecided")?,
        checks: Vec::new(),
        expected_sectors: sectors(row, "expected_sectors")?,
        walked_sectors: sectors(row, "walked_sectors")?,
        bad_sectors: sectors(row, "bad_sectors")?,
        faults: Vec::new(),
        descramble: OpticalDescrambleCounts {
            passed: sectors(row, "descramble_passed")?,
            failed: sectors(row, "descramble_failed")?,
            untested: sectors(row, "descramble_untested")?,
            unproven: sectors(row, "descramble_unproven")?,
        },
    })
}

fn title_number(number: i64) -> AppResult<u32> {
    u32::try_from(number).map_err(|_| invalid("disc title number"))
}

fn sectors(row: &SqlRow, column: &str) -> AppResult<u64> {
    u64::try_from(row.i64(column)?).map_err(|_| invalid("disc sector count"))
}

fn undecided(row: &SqlRow, column: &str) -> AppResult<Option<OpticalUndecided>> {
    row.opt_text(column)?
        .map(|code| OpticalUndecided::parse(&code).ok_or_else(|| invalid("disc read cause")))
        .transpose()
}
