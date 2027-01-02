//! Expiry of automatic imports nothing will ever finish.
//!
//! An automatic import that failed in a way worth retrying goes back to
//! `pending`, and only its tracked download retries it. Once Scryer stops
//! tracking that download, the row waits for good. Housekeeping marks such a
//! row failed when it is past the history retention.
//!
//! Only the import row changes: no file is touched, nothing is announced and
//! nothing is searched again. A row that is not proven abandoned is kept.

use std::collections::HashSet;

use chrono::{DateTime, Duration, Utc};
use scryer_domain::{ImportDecision, ImportRecord, ImportResult};
use tracing::warn;

use crate::{AppResult, AppUseCase};

/// The most imports one page reads, and so the most one write settles.
const EXPIRY_PAGE: usize = 100;

/// Why housekeeping ended an import that was still pending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportExpiryReason {
    /// Scryer no longer tracks the import's download, so nothing retries it.
    DownloadNoLongerTracked,
}

impl ImportExpiryReason {
    pub const ALL: &'static [Self] = &[Self::DownloadNoLongerTracked];

    /// The stable code stored and sent for this reason.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DownloadNoLongerTracked => "IMPORT_DOWNLOAD_NO_LONGER_TRACKED",
        }
    }

    /// The reason a stored code names; `None` for a code this enum does not own.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|reason| reason.as_str() == code)
    }

    fn message(self) -> &'static str {
        match self {
            Self::DownloadNoLongerTracked => {
                "This import was never finished, and Scryer no longer tracks its download."
            }
        }
    }
}

/// The times an abandoned import is judged against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportExpiryCutoffs {
    /// The import must not have changed, nor its download been seen in its
    /// client, since this time.
    pub untouched_since: DateTime<Utc>,
    /// A download that is merely absent counts as gone only when its client
    /// has listed another job since this time, which is later than
    /// `untouched_since`: a client that does not answer proves nothing.
    pub client_answered_since: DateTime<Utc>,
}

impl ImportExpiryCutoffs {
    pub fn new(now: DateTime<Utc>, retention_days: i64) -> Self {
        let retention = Duration::days(retention_days.max(1));
        let untouched_since = now - retention;
        Self {
            untouched_since,
            client_answered_since: untouched_since + (retention / 2).min(Duration::days(1)),
        }
    }
}

/// An import to mark failed, with the result to store on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpiredImport {
    pub import_id: String,
    pub result_json: String,
}

/// The holds a stored result can carry. Anything it does not name is absent.
#[derive(serde::Deserialize)]
struct StoredHolds {
    #[serde(default)]
    needs_reconciliation: bool,
    #[serde(default)]
    source_cleanup_failed: bool,
}

/// Whether the import itself still says something waits on it: the operator,
/// a disc copy, library files whose link to the download is not settled, or a
/// workspace it works from.
/// A payload or result that cannot be read counts as waiting.
fn import_is_held(record: &ImportRecord) -> bool {
    let Ok(payload) = scryer_codec::json::from_str::<serde_json::Value>(&record.payload_json)
    else {
        return true;
    };
    if payload[crate::LIBRARY_HOLDS_PAYLOAD_KEY].as_bool() == Some(true)
        || !payload[crate::LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY].is_null()
        || super::workflow::WORKSPACE_PAYLOAD_KEYS
            .iter()
            .any(|key| !payload[*key].is_null())
    {
        return true;
    }
    let Some(result_json) = record.result_json.as_deref() else {
        return false;
    };
    match scryer_codec::json::from_str::<StoredHolds>(result_json) {
        Ok(holds) => {
            holds.needs_reconciliation
                || holds.source_cleanup_failed
                || super::workflow::disc_import::result_waits_for_disc_copy(result_json)
        }
        Err(_) => true,
    }
}

/// The failed result of an expired import. The last attempt's own facts and
/// message are kept.
fn expired_result(
    record: &ImportRecord,
    reason: ImportExpiryReason,
    now: DateTime<Utc>,
) -> ImportResult {
    let previous = record
        .result_json
        .as_deref()
        .and_then(|json| scryer_codec::json::from_str::<ImportResult>(json).ok());
    let error_message = match previous
        .as_ref()
        .and_then(|result| result.error_message.as_deref())
    {
        Some(last) => format!("{} Last attempt: {last}", reason.message()),
        None => reason.message().to_string(),
    };
    let mut result = previous.unwrap_or_else(|| ImportResult {
        import_id: record.id.clone(),
        decision: ImportDecision::Failed,
        skip_reason: None,
        title_id: crate::lifecycle_rules::safety::queued_import_title_id(record),
        source_system: Some(record.source_system.clone()),
        source_ref: Some(record.source_ref.clone()),
        source_title: None,
        source_path: String::new(),
        dest_path: None,
        quality: None,
        episode_ids: Vec::new(),
        file_size_bytes: None,
        link_type: None,
        error_message: None,
        reason_code: None,
        declared_extent: None,
        source_fault: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        release_burned: false,
        release_refused: false,
        started_at: now,
        completed_at: now,
        upgrade: false,
        upgrade_previous_path: None,
    });
    result.decision = ImportDecision::Failed;
    result.skip_reason = None;
    result.error_message = Some(error_message);
    result.reason_code = Some(reason.as_str().to_string());
    result.completed_at = now;
    result
}

/// The stored result of a pending import that ends because Scryer no longer
/// tracks its download.
fn untracked_import_result_json(
    record: &ImportRecord,
    now: DateTime<Utc>,
) -> Result<String, scryer_codec::json::JsonError> {
    scryer_codec::json::to_string(&expired_result(
        record,
        ImportExpiryReason::DownloadNoLongerTracked,
        now,
    ))
}

/// How an import ends when its download is over and another grab of the same
/// client job takes its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndedImport {
    /// The result to store with it.
    pub result_json: String,
    /// The last attempt left open whether the download's file is the library
    /// file, so the client must keep the job's data.
    pub library_may_hold_payload: bool,
}

/// An attempt that placed its files and could not remove their sources, or
/// that waits for the operator, keeps its result as it is: that, and not the
/// end of its download, is what became of the import.
pub fn ended_import(
    record: &ImportRecord,
    now: DateTime<Utc>,
) -> Result<EndedImport, scryer_codec::json::JsonError> {
    if let Some(stored) = record.result_json.as_deref() {
        match scryer_codec::json::from_str::<StoredHolds>(stored) {
            Ok(holds) if holds.needs_reconciliation || holds.source_cleanup_failed => {
                return Ok(EndedImport {
                    result_json: stored.to_string(),
                    library_may_hold_payload: true,
                });
            }
            Ok(_) => {}
            Err(_) => {
                return Ok(EndedImport {
                    result_json: untracked_import_result_json(record, now)?,
                    library_may_hold_payload: true,
                });
            }
        }
    }
    Ok(EndedImport {
        result_json: untracked_import_result_json(record, now)?,
        library_may_hold_payload: false,
    })
}

impl AppUseCase {
    /// Mark failed every automatic import that is past `retention_days` and
    /// whose download is proven to be no longer tracked. Returns how many.
    /// With none to expire it only reads.
    pub(crate) async fn expire_untracked_pending_imports(
        &self,
        retention_days: i64,
    ) -> AppResult<u32> {
        let imports = &self.services.workflow.imports;
        let now = self.runtime.environment.now();
        let cutoffs = ImportExpiryCutoffs::new(now, retention_days);
        let tracked: HashSet<(String, String)> = self
            .runtime
            .acquisition
            .tracked_download_snapshot
            .read()
            .await
            .values()
            .map(|tracked| {
                (
                    tracked.client_id.clone(),
                    tracked.client_item.download_client_item_id.clone(),
                )
            })
            .collect();
        let is_tracked = |record: &ImportRecord| {
            tracked.contains(&(
                record.source_client_id.clone().unwrap_or_default(),
                record.source_ref.clone(),
            ))
        };
        let mut after = None;
        let mut expired_total = 0u64;
        loop {
            let page = imports
                .list_untracked_pending_imports(&cutoffs, after.as_ref(), EXPIRY_PAGE)
                .await?;
            let mut expired = Vec::new();
            for record in &page.imports {
                if is_tracked(record) || import_is_held(record) {
                    continue;
                }
                match untracked_import_result_json(record, now) {
                    Ok(result_json) => expired.push(ExpiredImport {
                        import_id: record.id.clone(),
                        result_json,
                    }),
                    Err(error) => {
                        warn!(import_id = %record.id, %error, "kept a stuck import: its result could not be written")
                    }
                }
            }
            if !expired.is_empty() {
                expired_total += imports
                    .expire_untracked_pending_imports(&cutoffs, &expired)
                    .await?;
            }
            after = page.next_after;
            if after.is_none() {
                break;
            }
        }
        Ok(u32::try_from(expired_total).unwrap_or(u32::MAX))
    }
}

#[cfg(all(test, unit_test_group = "2"))]
#[path = "expiry_tests.rs"]
mod tests;
