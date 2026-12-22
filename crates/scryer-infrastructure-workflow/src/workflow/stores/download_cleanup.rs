// Durable automatic removal is independent of import and client visibility.
use scryer_application::{DownloadCleanupClaim, DownloadCleanupRecord};

const CLEANUP_COLUMNS: &str = "c.download_id, c.client_id, c.client_type, c.item_id,
    c.tracked_state, c.attempts, c.history_offset, c.payload_checkpoint,
    c.title_id, c.facet, c.source_title";

fn cleanup_record(row: &SqlRow) -> AppResult<DownloadCleanupRecord> {
    let id = row.text("download_id")?;
    Ok(DownloadCleanupRecord {
        download_id: DownloadId::parse(&id)
            .ok_or_else(|| AppError::Repository("invalid cleanup download id".into()))?,
        client_id: row.text("client_id")?,
        client_type: row.text("client_type")?,
        item_id: row.text("item_id")?,
        tracked_state: row.text("tracked_state")?,
        attempts: row.opt_i64("attempts")?.unwrap_or(0).max(0) as u32,
        history_offset: row.opt_i64("history_offset")?.unwrap_or(0).max(0) as usize,
        payload_checkpoint: row.opt_text("payload_checkpoint")?,
        title_id: blank_to_none(row.opt_text("title_id")?),
        facet: blank_to_none(row.opt_text("facet")?),
        source_title: blank_to_none(row.opt_text("source_title")?),
        previous_failure_retry_seconds: None,
        library_holds_payload: false,
        library_file_unsettled: Vec::new(),
    })
}

/// The imports a cleanup claim waits for: the download's own, and those of any
/// other download of the same client job, which read or keep the same files.
/// An import that is both is listed twice, which changes no answer. Both client
/// ids are expressions because SQLite searches no expression index with a text
/// column.
pub(super) const CLEANUP_CLAIM_IMPORTS_SQL: &str =
    "SELECT import_type, status, payload_json FROM imports WHERE canonical_download_id = {}
     UNION ALL
     SELECT i.import_type, i.status, i.payload_json
       FROM download_cleanup c
       JOIN imports i ON COALESCE(i.source_client_id, '') = COALESCE(c.client_id, '')
        AND i.source_system = c.client_type AND i.source_ref = c.item_id
      WHERE c.download_id = {}";

/// The stored outcome of a retryable cleanup failure. Must equal the
/// application's `CleanupSettlement::CleanupFailed` string.
const CLEANUP_FAILED_OUTCOME: &str = "cleanup_failed";

/// The stored outcome of a claim deferred by a hold on the download (archive
/// delivery, a manual import, an import or password retry). Must equal the
/// application's `CleanupSettlement::ClaimDeferred` string.
const CLAIM_DEFERRED_OUTCOME: &str = "claim_deferred";
/// The settled outcome of a cleanup that keeps the download and removes
/// nothing, as `CleanupSettlement::PolicyRetained` writes it.
const CLEANUP_POLICY_RETAINED_OUTCOME: &str = "policy_retained";

/// How long a deferred claim stays out of the due listing. The claim checks
/// the hold again on its next attempt; a direct claim (a manual import that
/// just settled, a tracked poll) is not held back by it.
const CLEANUP_DEFERRED_RECHECK: chrono::Duration = chrono::Duration::minutes(5);

/// [`CLEANUP_DEFERRED_RECHECK`], held to at most the hold recheck cap.
fn cleanup_deferred_recheck(hold_recheck_max_seconds: Option<i64>) -> chrono::Duration {
    match hold_recheck_max_seconds {
        Some(max) => CLEANUP_DEFERRED_RECHECK.min(chrono::Duration::seconds(max)),
        None => CLEANUP_DEFERRED_RECHECK,
    }
}

/// Moves a due, unleased pending row out of the due listing after its claim
/// was deferred, so the cleanup tick does not reclaim it every few seconds.
async fn defer_cleanup_claim_tx(tx: &mut SqlTx<'_>, id: &str) -> AppResult<()> {
    let now = Utc::now();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_cleanup SET next_attempt_at = {}, outcome = {}
         WHERE download_id = {} AND status = 'pending' AND next_attempt_at <= {}
           AND (lease_until IS NULL OR lease_until <= {})",
        &[
            SqlArg::Timestamp(
                now + cleanup_deferred_recheck(scryer_application::held_download_recheck_max_seconds()),
            ),
            SqlArg::Text(CLAIM_DEFERRED_OUTCOME.into()),
            SqlArg::Text(id.to_string()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    Ok(())
}

async fn resolve_legacy_cleanup_client_tx(tx: &mut SqlTx<'_>, id: &str) -> AppResult<()> {
    let Some(row) = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
        "SELECT COALESCE(NULLIF(TRIM(c.client_id), ''), NULLIF(TRIM(b.client_config_id), ''),
                         NULLIF(TRIM(s.download_client_id), '')) AS client_id,
                COALESCE(NULLIF(TRIM(b.client_type_snapshot), ''), s.download_client_type) AS client_type,
                COALESCE(b.native_item_id, s.download_client_item_id) AS item_id
         FROM download_submissions s
         LEFT JOIN download_client_bindings b ON b.download_id = s.id
         LEFT JOIN download_cleanup c ON c.download_id = s.id WHERE s.id = {}",
        &[SqlArg::Text(id.to_string())],
    ).await? else { return Ok(()); };
    let client_id = match row.opt_text("client_id")? {
        Some(id) => id,
        None => {
            // Disabled clients still count: a second configured instance makes
            // the original owner ambiguous even when only one is reachable.
            let clients = SqlRuntime::fetch_all(
                SqlExec::Tx(tx),
                "SELECT id FROM download_clients WHERE client_type = {} ORDER BY id LIMIT 2",
                &[SqlArg::Text(row.text("client_type")?)],
            )
            .await?;
            if clients.len() != 1 {
                return Ok(());
            }
            clients[0].text("id")?
        }
    };
    if SqlRuntime::fetch_optional(SqlExec::Tx(tx),
        "SELECT download_id FROM download_client_bindings
         WHERE client_config_id = {} AND native_item_id = {} AND download_id <> {} AND ended_at IS NULL LIMIT 1",
        &[SqlArg::Text(client_id.clone()), SqlArg::OptText(row.opt_text("item_id")?), SqlArg::Text(id.to_string())],
    ).await?.is_some() { return Ok(()); }
    for sql in [
        "UPDATE download_submissions SET download_client_id = {} WHERE id = {} AND TRIM(COALESCE(download_client_id, '')) = ''",
        "UPDATE download_client_bindings SET client_config_id = {} WHERE download_id = {} AND TRIM(COALESCE(client_config_id, '')) = ''",
        "UPDATE download_cleanup SET client_id = {} WHERE download_id = {} AND TRIM(client_id) = ''",
    ] {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            sql,
            &[
                SqlArg::Text(client_id.clone()),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await?;
    }
    Ok(())
}

pub(super) async fn enqueue_cleanup_tx(tx: &mut SqlTx<'_>, id: &str, state: &str) -> AppResult<()> {
    if !matches!(
        state,
        "imported" | "imported_seeding" | "failed" | "ignored"
    ) {
        return Ok(());
    }
    resolve_legacy_cleanup_client_tx(tx, id).await?;
    let now = Utc::now();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO download_cleanup
         (download_id, client_id, client_type, item_id, title_id, facet, source_title, tracked_state,
          next_attempt_at, created_at, updated_at)
         SELECT d.id, COALESCE(NULLIF(TRIM(b.client_config_id), ''), s.download_client_id, ''),
                COALESCE(b.client_type_snapshot, s.download_client_type, ''),
                COALESCE(b.native_item_id, s.download_client_item_id, ''),
                s.title_id, s.facet, s.source_title, {}, {}, {}, {}
           FROM downloads d
           JOIN download_submissions s ON s.id = d.id
           LEFT JOIN download_client_bindings b ON b.download_id = d.id
          WHERE d.id = {}
            AND TRIM(COALESCE(b.native_item_id, s.download_client_item_id, '')) <> ''
         ON CONFLICT(download_id) DO UPDATE SET
             tracked_state = excluded.tracked_state,
             status = CASE WHEN download_cleanup.tracked_state <> excluded.tracked_state
                           AND NOT (download_cleanup.tracked_state = 'imported_seeding' AND excluded.tracked_state = 'imported')
                           THEN 'pending' ELSE download_cleanup.status END,
             next_attempt_at = CASE WHEN download_cleanup.tracked_state <> excluded.tracked_state
                           THEN excluded.next_attempt_at ELSE download_cleanup.next_attempt_at END,
             updated_at = excluded.updated_at",
        &[
            SqlArg::Text(state.to_string()), SqlArg::Timestamp(now),
            SqlArg::Timestamp(now), SqlArg::Timestamp(now), SqlArg::Text(id.to_string()),
        ],
    ).await?;
    Ok(())
}

/// How far before the recorded watermark a narrowed seed looks again, so a
/// transaction that stamped its change before the last seed read but committed
/// after it is still examined.
const CLEANUP_SEED_CHANGE_OVERLAP: chrono::Duration = chrono::Duration::minutes(5);

/// How long a narrowed seed may stand in for a full one. A blank client item id
/// that is filled in later carries no change timestamp, so only a full pass can
/// see that it made an old terminal download eligible.
const CLEANUP_SEED_FULL_SCAN_INTERVAL: chrono::Duration = chrono::Duration::minutes(15);

/// Selects downloads with no cleanup intent whose client item is known and
/// whose tracked state (the latest identity state, else the submission's own)
/// is terminal. `{changed}` is empty for a full pass, or narrows the read to
/// downloads whose state, submission state, or row changed since a bound.
const CLEANUP_SEED_SQL_TEMPLATE: &str = "SELECT d.id, COALESCE(st.tracked_state, s.tracked_state) AS tracked_state
     FROM downloads d JOIN download_submissions s ON s.id = d.id
     LEFT JOIN download_client_bindings b ON b.download_id = d.id
     LEFT JOIN download_identity_states st ON st.id = (
         SELECT latest.id FROM download_identity_states latest
          WHERE latest.canonical_download_id = d.id
          ORDER BY latest.updated_at DESC, latest.id DESC LIMIT 1)
     WHERE {changed}NOT EXISTS (SELECT 1 FROM download_cleanup c WHERE c.download_id = d.id)
       AND TRIM(COALESCE(b.native_item_id, s.download_client_item_id, '')) <> ''
       AND COALESCE(st.tracked_state, s.tracked_state) IN ('imported', 'imported_seeding', 'failed', 'ignored')
     ORDER BY d.created_at, d.id LIMIT {}";

/// Any identity state row changing moves the latest one's `updated_at` to at
/// least that bound, so this covers the latest-state input exactly. The
/// branches are `UNION ALL`: `IN` ignores duplicates, and a plain `UNION`
/// lets SQLite merge the branches in id order, scanning every table instead of
/// searching each date index.
const CLEANUP_SEED_CHANGED_FILTER: &str = "d.id IN (
           SELECT changed.canonical_download_id FROM download_identity_states changed
            WHERE changed.updated_at >= {}
           UNION ALL SELECT changed.id FROM download_submissions changed
            WHERE changed.tracked_state_at >= {}
           UNION ALL SELECT changed.id FROM downloads changed
            WHERE changed.created_at >= {})
       AND ";

fn cleanup_seed_sql(narrowed: bool) -> String {
    CLEANUP_SEED_SQL_TEMPLATE.replace(
        "{changed}",
        if narrowed { CLEANUP_SEED_CHANGED_FILTER } else { "" },
    )
}

/// The persisted seed progress: changes up to `changed_through` have been
/// examined, and the last complete full pass started at `full_scan_at`.
struct CleanupSeedWatermark {
    changed_through: chrono::DateTime<Utc>,
    full_scan_at: chrono::DateTime<Utc>,
}

/// The lower change bound for a narrowed pass, or `None` when this pass must
/// read every download: no watermark yet, a stale full pass, or a clock that
/// moved backwards past either recorded instant.
fn cleanup_seed_since(
    watermark: Option<&CleanupSeedWatermark>,
    now: chrono::DateTime<Utc>,
) -> Option<chrono::DateTime<Utc>> {
    let watermark = watermark?;
    if watermark.full_scan_at > now
        || watermark.changed_through > now
        || now - watermark.full_scan_at >= CLEANUP_SEED_FULL_SCAN_INTERVAL
    {
        return None;
    }
    Some(watermark.changed_through - CLEANUP_SEED_CHANGE_OVERLAP)
}

impl DownloadSubmissionStore {
    async fn cleanup_seed_watermark(&self) -> AppResult<Option<CleanupSeedWatermark>> {
        let Some(row) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT changed_through, full_scan_at FROM download_cleanup_seed_state WHERE id = 1",
            &[],
        )
        .await?
        else {
            return Ok(None);
        };
        Ok(Some(CleanupSeedWatermark {
            changed_through: row.timestamp("changed_through")?,
            full_scan_at: row.timestamp("full_scan_at")?,
        }))
    }

    async fn seed_cleanup(&self, limit: usize) -> AppResult<()> {
        if limit == 0 {
            return Ok(());
        }
        let limit = limit.min(100);
        // Taken before the read: whatever changes after this instant is past
        // the watermark this pass records.
        let started = Utc::now();
        let watermark = self.cleanup_seed_watermark().await?;
        let since = cleanup_seed_since(watermark.as_ref(), started);
        let mut args = Vec::with_capacity(4);
        if let Some(since) = since {
            args.extend(std::iter::repeat_n(SqlArg::Timestamp(since), 3));
        }
        args.push(SqlArg::I64(limit as i64));
        // Keyset-like progress through the missing-intent set: completed and
        // failing cleanup rows cannot monopolize this backfill's first page.
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &cleanup_seed_sql(since.is_some()),
            &args,
        )
        .await?;
        let drained = rows.len() < limit;
        let seeds = rows
            .iter()
            .map(|row| Ok((row.text("id")?, row.text("tracked_state")?)))
            .collect::<AppResult<Vec<(String, String)>>>()?;
        if !seeds.is_empty() {
            // One write transaction for the page; a failure retries row by row
            // so one bad row cannot hold back the rest.
            let batch = seeds.clone();
            let batched = SqlRuntime::run_in_transaction(
                &self.datastore,
                "seed_download_cleanup",
                move |tx| {
                    let batch = batch.clone();
                    Box::pin(async move {
                        for (id, state) in &batch {
                            enqueue_cleanup_tx(tx, id, state).await?;
                        }
                        Ok(())
                    })
                },
            )
            .await;
            if batched.is_err() {
                for (id, state) in seeds.iter() {
                    SqlRuntime::run_in_transaction(
                        &self.datastore,
                        "seed_download_cleanup",
                        move |tx| {
                            let id = id.clone();
                            let state = state.clone();
                            Box::pin(async move { enqueue_cleanup_tx(tx, &id, &state).await })
                        },
                    )
                    .await?;
                }
            }
        }
        // A full page may have left eligible rows behind, so the bound stays
        // where it was until a pass drains its candidate set; every seed
        // transaction above has committed by now. A narrowed pass that seeded
        // nothing leaves the stored bound where it is: the next narrowed pass
        // then rereads a wider window, never a narrower one, and the full pass
        // that the stale `full_scan_at` forces records the advance.
        let idle_narrowed_pass = since.is_some() && seeds.is_empty();
        if drained && !idle_narrowed_pass {
            let full_scan_at = match (&since, &watermark) {
                (Some(_), Some(watermark)) => watermark.full_scan_at,
                _ => started,
            };
            SqlRuntime::execute_write(
                &self.datastore,
                "advance_download_cleanup_seed",
                "INSERT INTO download_cleanup_seed_state (id, changed_through, full_scan_at)
                 VALUES (1, {}, {})
                 ON CONFLICT(id) DO UPDATE SET
                     changed_through = excluded.changed_through,
                     full_scan_at = excluded.full_scan_at",
                vec![SqlArg::Timestamp(started), SqlArg::Timestamp(full_scan_at)],
            )
            .await?;
        }
        Ok(())
    }

    async fn due_cleanup(&self, limit: usize) -> AppResult<Vec<DownloadCleanupRecord>> {
        let now = Utc::now();
        let sql = format!(
            "SELECT * FROM (SELECT {CLEANUP_COLUMNS}, c.next_attempt_at,
             ROW_NUMBER() OVER (PARTITION BY c.client_id ORDER BY c.next_attempt_at, c.download_id) AS client_rank
             FROM download_cleanup c
             WHERE c.status = 'pending' AND c.next_attempt_at <= {{}}
               AND c.tracked_state IN ('imported', 'imported_seeding', 'failed', 'ignored')
               AND (c.lease_until IS NULL OR c.lease_until <= {{}})
               AND NOT EXISTS (SELECT 1 FROM download_identity_states st
                   WHERE st.canonical_download_id = c.download_id AND st.reason IN ({{}}, {{}}, {{}}, {{}}))) due
             ORDER BY client_rank, next_attempt_at, download_id LIMIT {{}}"
        );
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
                SqlArg::Text(scryer_application::IMPORT_RETRY_TRACKED_STATE_REASON.into()),
                SqlArg::Text(DOWNLOAD_PASSWORD_RETRY_REASON.into()),
                SqlArg::Text(DOWNLOAD_PASSWORD_REQUIRED_REASON.into()),
                SqlArg::Text(DOWNLOAD_PASSWORD_AMBIGUOUS_REASON.into()),
                SqlArg::I64(limit.min(100) as i64),
            ],
        )
        .await?
        .iter()
        .map(cleanup_record)
        .collect()
    }

    async fn claim_cleanup(&self, id: &DownloadId) -> AppResult<DownloadCleanupClaim> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "claim_download_cleanup", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                super::import_store::lock_retry_download(tx, &id).await?;
                let imports = SqlRuntime::fetch_all(SqlExec::Tx(tx),
                    CLEANUP_CLAIM_IMPORTS_SQL,
                    &[SqlArg::Text(id.clone()), SqlArg::Text(id.clone())],
                ).await?;
                let mut disc_kept = false;
                let mut delivery_pending = false;
                let mut manual_import_active = false;
                for import in imports {
                    disc_kept |= super::import_store::import_keeps_disc_download(&import)?;
                    delivery_pending |= super::import_store::import_delivery_pending(&import)?;
                    manual_import_active |= import.text("import_type")? == "manual_import"
                        && matches!(import.text("status")?.as_str(), "pending" | "running" | "processing");
                }
                // A manual import queued against this client job reads its
                // files, and an archive or subtitle delivery still holds
                // them; cleanup waits until that settles. A disc import's
                // download carries the delivery flag too, and is kept for
                // good below instead of waiting for an end that never comes.
                if manual_import_active || (delivery_pending && !disc_kept) {
                    defer_cleanup_claim_tx(tx, &id).await?;
                    return Ok(DownloadCleanupClaim::Deferred);
                }
                if SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT id FROM download_identity_states WHERE canonical_download_id = {} AND reason IN ({}, {}, {}, {}) LIMIT 1",
                    &[SqlArg::Text(id.clone()), SqlArg::Text(scryer_application::IMPORT_RETRY_TRACKED_STATE_REASON.into()),
                      SqlArg::Text(DOWNLOAD_PASSWORD_RETRY_REASON.into()), SqlArg::Text(DOWNLOAD_PASSWORD_REQUIRED_REASON.into()),
                      SqlArg::Text(DOWNLOAD_PASSWORD_AMBIGUOUS_REASON.into())],
                ).await?.is_some() {
                    defer_cleanup_claim_tx(tx, &id).await?;
                    return Ok(DownloadCleanupClaim::Deferred);
                }
                // A disc import keeps its download for good: the cleanup is
                // finished once, as retained, and removes nothing. It is not
                // deferred, which would rewrite it on every recheck.
                if disc_kept {
                    let now = Utc::now();
                    let retained = SqlRuntime::execute(SqlExec::Tx(tx),
                        "UPDATE download_cleanup SET status = 'completed', outcome = {}, last_error = NULL,
                         lease_until = NULL, updated_at = {}
                         WHERE download_id = {} AND status = 'pending'
                           AND tracked_state IN ('imported', 'imported_seeding', 'failed', 'ignored')
                           AND (lease_until IS NULL OR lease_until <= {})",
                        &[SqlArg::Text(CLEANUP_POLICY_RETAINED_OUTCOME.into()), SqlArg::Timestamp(now),
                          SqlArg::Text(id.clone()), SqlArg::Timestamp(now)],
                    ).await?;
                    if retained > 0 {
                        return Ok(DownloadCleanupClaim::Settled { outcome: CLEANUP_POLICY_RETAINED_OUTCOME.into() });
                    }
                    // Already finished, or not finishable now: either way a
                    // kept download is never claimed for removal.
                    let settled = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                        "SELECT outcome FROM download_cleanup WHERE download_id = {} AND status = 'completed'",
                        &[SqlArg::Text(id.clone())],
                    ).await?;
                    return match settled {
                        Some(row) => Ok(DownloadCleanupClaim::Settled { outcome: row.text("outcome")? }),
                        None => Ok(DownloadCleanupClaim::Deferred),
                    };
                }
                // Read before the claim stamps the row: a failed previous
                // attempt was rescheduled `next_attempt_at - updated_at` ahead.
                let previous_failure_retry_seconds = match SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT outcome, next_attempt_at, updated_at FROM download_cleanup WHERE download_id = {} AND status = 'pending'",
                    &[SqlArg::Text(id.clone())],
                ).await? {
                    Some(row) if row.opt_text("outcome")?.as_deref() == Some(CLEANUP_FAILED_OUTCOME) => Some(
                        (row.timestamp("next_attempt_at")? - row.timestamp("updated_at")?).num_seconds().max(0),
                    ),
                    _ => None,
                };
                let now = Utc::now();
                // A deferred claim is out of the due listing, not out of reach:
                // a direct claim after its hold clears proceeds at once.
                let changed = SqlRuntime::execute(SqlExec::Tx(tx),
                    "UPDATE download_cleanup SET attempts = attempts + 1, lease_until = {}, updated_at = {}
                     WHERE download_id = {} AND status = 'pending' AND tracked_state IN ('imported', 'imported_seeding', 'failed', 'ignored')
                       AND (next_attempt_at <= {} OR outcome = {})
                       AND (lease_until IS NULL OR lease_until <= {})",
                    &[SqlArg::Timestamp(now + chrono::Duration::minutes(5)), SqlArg::Timestamp(now),
                      SqlArg::Text(id.clone()), SqlArg::Timestamp(now), SqlArg::Text(CLAIM_DEFERRED_OUTCOME.into()),
                      SqlArg::Timestamp(now)],
                ).await?;
                if changed == 0 {
                    let settled = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                        "SELECT outcome FROM download_cleanup WHERE download_id = {} AND status = 'completed'",
                        &[SqlArg::Text(id.clone())],
                    ).await?;
                    return match settled {
                        Some(row) => Ok(DownloadCleanupClaim::Settled { outcome: row.text("outcome")? }),
                        None => Ok(DownloadCleanupClaim::Deferred),
                    };
                }
                resolve_legacy_cleanup_client_tx(tx, &id).await?;
                let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    &format!("SELECT {CLEANUP_COLUMNS} FROM download_cleanup c WHERE c.download_id = {{}}"),
                    &[SqlArg::Text(id)],
                ).await?.ok_or_else(|| AppError::Repository("claimed cleanup disappeared".into()))?;
                let mut record = cleanup_record(&row)?;
                record.previous_failure_retry_seconds = previous_failure_retry_seconds;
                Ok(DownloadCleanupClaim::Claimed(Box::new(record)))
            })
        }).await
    }

    async fn checkpoint_cleanup(&self, id: &DownloadId, checkpoint: &str) -> AppResult<()> {
        SqlRuntime::execute_write(&self.datastore, "checkpoint_download_cleanup",
            "UPDATE download_cleanup SET payload_checkpoint = {}, updated_at = {} WHERE download_id = {}",
            vec![SqlArg::Text(checkpoint.to_string()), SqlArg::Timestamp(Utc::now()), SqlArg::Text(id.to_string())],
        ).await?;
        Ok(())
    }

    async fn finish_cleanup(
        &self,
        id: &DownloadId,
        outcome: &str,
        complete: bool,
        retry_seconds: i64,
        history_offset: usize,
        error: Option<&str>,
    ) -> AppResult<()> {
        let now = Utc::now();
        SqlRuntime::execute_write(
            &self.datastore,
            "finish_download_cleanup",
            "UPDATE download_cleanup SET status = {}, outcome = {}, last_error = {},
             history_offset = {}, next_attempt_at = {}, lease_until = NULL, updated_at = {}
             WHERE download_id = {}",
            vec![
                SqlArg::Text(if complete { "completed" } else { "pending" }.into()),
                SqlArg::Text(outcome.into()),
                SqlArg::OptText(error.map(|e| e.chars().take(2048).collect())),
                SqlArg::I64(history_offset as i64),
                SqlArg::Timestamp(now + chrono::Duration::seconds(retry_seconds.max(0))),
                SqlArg::Timestamp(now),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod download_cleanup_deferred_recheck_tests {
    use super::*;

    #[test]
    fn deferred_recheck_is_five_minutes_without_a_cap() {
        assert_eq!(cleanup_deferred_recheck(None), chrono::Duration::minutes(5));
    }

    #[test]
    fn deferred_recheck_is_held_to_the_cap() {
        assert_eq!(cleanup_deferred_recheck(Some(5)), chrono::Duration::seconds(5));
        assert_eq!(cleanup_deferred_recheck(Some(3_600)), chrono::Duration::minutes(5));
    }
}
