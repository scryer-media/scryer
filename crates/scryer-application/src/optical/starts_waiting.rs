//! A start of a read of chosen titles that waits for its disc to be scanned
//! for them. It is stored with the import, so it goes on with no dialog open
//! and after a restart: when the scan ends, or when a scan its worker or
//! this process dropped can be made again.

use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Utc;
use scryer_domain::{
    OpticalAnswersGiven, OpticalCopyMode, OpticalDraftTarget, OpticalImport, OpticalImportState,
    OpticalSelectedTitle, OpticalStartWait, OpticalStartWaiting, OpticalTitleScan, User,
};
use tracing::{info, warn};

use super::draft::chosen_titles;
use super::read::{OpticalReadChoice, PreparedStart, not_ready};
use super::records::lock;
use super::refusal::OpticalReason;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, RefusalFactValue};

/// How many scans in a row a worker may drop before the start goes on
/// without one.
const MAX_LOST_SCANS: u8 = 3;

/// The starts that wait, kept in memory beside their rows so that a worker's
/// check-in reads nothing while none does. One entry per waiting import.
#[derive(Default)]
pub(crate) struct StartsWaiting(Mutex<HashMap<String, Waiting>>);

struct Waiting {
    worker_id: String,
    /// Whether it is being gone on with now.
    resuming: bool,
    /// How often its scan was begun again after its worker dropped it.
    scans_again: u8,
}

/// The one going on with a waiting start, until it is dropped.
struct Resuming<'a> {
    starts: &'a StartsWaiting,
    id: &'a str,
}

impl Drop for Resuming<'_> {
    fn drop(&mut self) {
        if let Some(waiting) = lock(&self.starts.0).get_mut(self.id) {
            waiting.resuming = false;
        }
    }
}

impl StartsWaiting {
    fn note(&self, id: &str, worker_id: &str) {
        lock(&self.0)
            .entry(id.to_owned())
            .or_insert_with(|| Waiting {
                worker_id: worker_id.to_owned(),
                resuming: false,
                scans_again: 0,
            });
    }

    fn forget(&self, id: &str) {
        lock(&self.0).remove(id);
    }

    fn of_worker(&self, worker_id: &str) -> Vec<String> {
        lock(&self.0)
            .iter()
            .filter(|(_, waiting)| waiting.worker_id == worker_id && !waiting.resuming)
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Go on with the start of `id`; `None` when none waits or someone does.
    fn resume<'a>(&'a self, id: &'a str) -> Option<Resuming<'a>> {
        let mut starts = lock(&self.0);
        let waiting = starts.get_mut(id).filter(|waiting| !waiting.resuming)?;
        waiting.resuming = true;
        Some(Resuming { starts: self, id })
    }

    fn may_scan_again(&self, id: &str) -> bool {
        lock(&self.0)
            .get(id)
            .is_some_and(|waiting| waiting.scans_again < MAX_LOST_SCANS)
    }

    fn scans_again(&self, id: &str) {
        if let Some(waiting) = lock(&self.0).get_mut(id) {
            waiting.scans_again = waiting.scans_again.saturating_add(1);
        }
    }
}

/// A start whose every other check passed, and whose titles MakeMKV has to
/// list first.
pub(super) struct ScanFirst {
    pub row: OpticalImport,
    pub target: OpticalDraftTarget,
    pub mode: Option<OpticalCopyMode>,
    pub titles: Vec<OpticalSelectedTitle>,
    pub answers: Option<OpticalAnswersGiven>,
}

/// Whether a start refused with `error` may well go on later by itself: the
/// drive or its worker is busy, away or without the disc for now.
fn passes_by_itself(error: &AppError) -> bool {
    match error {
        AppError::Repository(_)
        | AppError::RepositoryFailed { .. }
        | AppError::RepositoryFailedWithFacts { .. }
        | AppError::TemporaryUnavailable { .. } => true,
        _ => error
            .reason()
            .and_then(OpticalReason::parse)
            .is_some_and(|reason| {
                matches!(
                    reason,
                    OpticalReason::DriveBusy
                        | OpticalReason::DiscRemoved
                        | OpticalReason::DiscUnreadable
                        | OpticalReason::DrivePermissionDenied
                        | OpticalReason::WorkerDisconnected
                        | OpticalReason::WorkerPaused
                )
            }),
    }
}

/// `facts` as they are stored with a code: a JSON object of name to a string
/// or a list of strings.
fn facts_json(facts: &[RefusalFact]) -> Option<String> {
    #[derive(serde::Serialize)]
    #[serde(untagged)]
    enum Value<'a> {
        Text(&'a str),
        List(&'a [String]),
    }
    if facts.is_empty() {
        return None;
    }
    let named: std::collections::BTreeMap<&str, Value<'_>> = facts
        .iter()
        .map(|fact| {
            let value = match &fact.value {
                RefusalFactValue::Text(value) => Value::Text(value),
                RefusalFactValue::List(values) => Value::List(values),
            };
            (fact.key, value)
        })
        .collect();
    scryer_codec::json::to_string(&named).ok()
}

impl AppUseCase {
    /// Keep a start until its disc is scanned, and have the disc scanned
    /// when no scan runs. The start is stored before the scan begins, so
    /// whatever ends this process in between leaves it to go on.
    pub(super) async fn start_after_scan(&self, actor: &User, start: ScanFirst) -> AppResult<()> {
        let ScanFirst {
            row,
            target,
            mode,
            titles,
            answers,
        } = start;
        let now = Utc::now();
        let imports = &self.runtime.imports;
        {
            let _edit = imports.optical_import_locks.lock(&row.id).await;
            let picked = self
                .optical_draft_as_started(&row.id, Some(target.clone()), &titles)
                .await?;
            let wait = OpticalStartWait {
                id: row.id.clone(),
                target,
                titles: picked.titles,
                answers,
                waiting: OpticalStartWaiting {
                    by: actor.id.clone(),
                    at: now,
                    mode,
                },
            };
            if !self
                .services
                .workflow
                .imports
                .wait_optical_start(&wait, now)
                .await?
            {
                return Err(not_ready());
            }
            imports.optical_starts_waiting.note(&row.id, &row.worker_id);
        }
        if row.title_scan == OpticalTitleScan::Scanning {
            // The scan may have ended since the row was read, before there
            // was a start for its end to go on with.
            if !lock(&imports.optical_inspections).contains(&row.id) {
                self.resume_optical_starts(vec![row.id.clone()]);
            }
        } else if let Err(error) = self.begin_title_scan(&row).await
            // A start that waited already goes on waiting for its worker.
            && row.start_waiting.is_none()
        {
            self.end_waiting_start(&row.id, None).await?;
            return Err(error);
        }
        self.announce_optical_import(&row.id).await;
        Ok(())
    }

    /// Take note of the starts an earlier process left waiting. Each goes on
    /// once its worker reports the drive.
    pub(crate) async fn restore_waiting_optical_starts(&self) {
        match self
            .services
            .workflow
            .imports
            .optical_starts_waiting()
            .await
        {
            Ok(waiting) => {
                for (id, worker_id) in waiting {
                    self.runtime
                        .imports
                        .optical_starts_waiting
                        .note(&id, &worker_id);
                }
            }
            Err(error) => {
                warn!(error = %error, "could not read the optical imports whose start waits")
            }
        }
    }

    /// The worker `worker_id` reported its drives: go on with the starts
    /// that wait there and have no scan running. Reads nothing when none
    /// does.
    pub(crate) fn resume_optical_starts_of(&self, worker_id: &str) {
        let imports = &self.runtime.imports;
        let mut due = imports.optical_starts_waiting.of_worker(worker_id);
        if due.is_empty() || self.transcode_worker_paused(worker_id) {
            return;
        }
        {
            let scanning = lock(&imports.optical_inspections);
            due.retain(|id| !scanning.contains(id));
        }
        self.resume_optical_starts(due);
    }

    fn resume_optical_starts(&self, ids: Vec<String>) {
        if ids.is_empty() {
            return;
        }
        let app = self.clone();
        self.transcode_queue()
            .spawn_optical_until(move |stop| async move {
                for id in ids {
                    if stop.is_cancelled() {
                        return;
                    }
                    app.resume_optical_start(&id).await;
                }
            });
    }

    /// Go on with the start of the import `id` that waits for its scan, if
    /// one does: queue its read when the scan ended, or scan the disc again
    /// when the scan was dropped. A scan that failed has the whole disc read,
    /// as a start after it would. What passes by itself is waited out; any
    /// other refusal ends the start and is kept on the import as what needs
    /// the operator.
    ///
    /// Boxed: the end of a scan goes on with the start, and a start begins
    /// scans.
    pub(crate) fn resume_optical_start<'a>(
        &'a self,
        id: &'a str,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            let Some(_resuming) = self.runtime.imports.optical_starts_waiting.resume(id) else {
                return;
            };
            let refused = match self.go_on_with_start(id).await {
                Ok(()) => return,
                Err(error) if passes_by_itself(&error) => {
                    tracing::debug!(optical_import_id = id, error = %error, "an optical import's start still waits");
                    return;
                }
                Err(error) => error,
            };
            warn!(optical_import_id = id, error = %refused, "an optical import's start could not go on after its scan");
            if let Err(error) = self.end_waiting_start(id, Some(&refused)).await {
                warn!(optical_import_id = id, error = %error, "could not end an optical import's waiting start");
            }
        })
    }

    async fn go_on_with_start(&self, id: &str) -> AppResult<()> {
        let starts = &self.runtime.imports.optical_starts_waiting;
        let row = self
            .services
            .workflow
            .imports
            .optical_import(id)
            .await?
            .filter(|row| row.state == OpticalImportState::Open);
        let Some((row, waiting)) = row.and_then(|row| {
            let waiting = row.start_waiting.clone()?;
            Some((row, waiting))
        }) else {
            // Queued, cancelled or expired meanwhile.
            starts.forget(id);
            return Ok(());
        };
        // Nothing is decided of a drive no worker reports: that its worker
        // is away does not make a chosen title a whole disc.
        if self
            .optical_drive_now(&row.worker_id, &row.drive_id)
            .is_none()
        {
            return Ok(());
        }
        let dropped = match row.title_scan {
            OpticalTitleScan::Scanning => return Ok(()),
            OpticalTitleScan::Ready => false,
            OpticalTitleScan::None => true,
            OpticalTitleScan::Failed => {
                row.title_scan_code
                    .as_deref()
                    .and_then(OpticalReason::parse)
                    == Some(OpticalReason::WorkerDisconnected)
            }
        };
        // A read of clip stretches needs no scan; a start that comes to need
        // one asks for it.
        if dropped
            && starts.may_scan_again(id)
            && !self.optical_ranges_mode(&row)
            && self.optical_titles_mode(&row).is_ok()
        {
            self.begin_title_scan(&row).await?;
            starts.scans_again(id);
            return Ok(());
        }
        let actor = self
            .services
            .identity
            .users
            .get_by_id(&waiting.by)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    OpticalReason::StartFailed,
                    "The user who started the import is gone.",
                )
            })?;
        let draft = self.optical_draft(id).await?;
        let titles = chosen_titles(&draft);
        let Some(title_id) = draft.title_id.filter(|_| !titles.is_empty()) else {
            return Err(AppError::validation_refused(
                OpticalReason::SelectionInvalid,
                "No title is chosen any more.",
            ));
        };
        let choice = OpticalReadChoice {
            mode: waiting
                .mode
                .filter(|_| row.title_scan == OpticalTitleScan::Ready),
            titles,
            answers: None,
        };
        match self
            .prepare_optical_start(
                &actor,
                id,
                &title_id,
                draft.quality_profile_id.as_deref(),
                choice,
            )
            .await?
        {
            PreparedStart::Started(_) => {}
            PreparedStart::Ready(ready) => {
                self.start_prepared_read(&actor, *ready).await?;
                info!(
                    optical_import_id = id,
                    "queued a disc's read after its scan"
                );
            }
            PreparedStart::Scan(_) => {
                return Err(AppError::validation_refused(
                    OpticalReason::TitleScanRequired,
                    "The disc's scan is not there any more.",
                ));
            }
        }
        starts.forget(id);
        Ok(())
    }

    /// End the waiting start of `id`: taken back, or refused for good.
    async fn end_waiting_start(&self, id: &str, refused: Option<&AppError>) -> AppResult<()> {
        let refused = refused.map(|error| {
            let reason = error
                .reason()
                .and_then(OpticalReason::parse)
                .unwrap_or(OpticalReason::StartFailed);
            (reason, facts_json(error.refusal_facts()))
        });
        self.services
            .workflow
            .imports
            .end_optical_start_wait(id, refused, Utc::now())
            .await?;
        self.runtime.imports.optical_starts_waiting.forget(id);
        self.announce_optical_import(id).await;
        Ok(())
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    #[test]
    fn a_waiting_start_is_gone_on_with_by_one_at_a_time() {
        let starts = StartsWaiting::default();
        assert!(starts.resume("disc").is_none());
        starts.note("disc", "worker");
        starts.note("other", "elsewhere");
        assert_eq!(starts.of_worker("worker"), ["disc"]);
        let resuming = starts.resume("disc").expect("it waits");
        assert!(starts.resume("disc").is_none());
        assert!(starts.of_worker("worker").is_empty());
        drop(resuming);
        assert_eq!(starts.of_worker("worker"), ["disc"]);
        for _ in 0..MAX_LOST_SCANS {
            assert!(starts.may_scan_again("disc"));
            starts.scans_again("disc");
        }
        assert!(!starts.may_scan_again("disc"));
        starts.forget("disc");
        assert!(starts.of_worker("worker").is_empty());
    }

    #[test]
    fn only_what_passes_by_itself_is_waited_out() {
        let refused = |reason: OpticalReason| AppError::validation_refused(reason, "refused");
        assert!(passes_by_itself(&refused(OpticalReason::DriveBusy)));
        assert!(passes_by_itself(&AppError::Repository("away".into())));
        assert!(!passes_by_itself(&refused(
            OpticalReason::ExistingFilesUnanswered
        )));
        assert!(!passes_by_itself(&refused(
            OpticalReason::ScratchInsufficient
        )));
    }

    #[test]
    fn a_refusals_facts_are_kept_by_name() {
        assert_eq!(facts_json(&[]), None);
        assert_eq!(
            facts_json(&[
                RefusalFact::new("requiredBytes", "10"),
                RefusalFact::list("titleIds", vec!["00001".into()]),
            ])
            .as_deref(),
            Some(r#"{"requiredBytes":"10","titleIds":["00001"]}"#)
        );
    }
}
