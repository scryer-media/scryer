//! File deletes of the Sonarr/Radarr compatibility API.
//!
//! A delete removes only the named media file, through the file-only delete
//! job ([`AppUseCase::start_remove_media_file_only_job`]), and answers once
//! that job has ended, as the Arr's own delete answers once the file is gone.
//! Whether that stops monitoring what the file belonged to follows the
//! `afterFileDelete` setting of its library, as the Arr's own delete follows
//! its unmonitor setting.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use scryer_domain::User;
use tokio::sync::broadcast::error::RecvError;

use super::{ARR_COMPAT_TITLE_PROJECTION, ArrCompatScope, ArrIdKind, refusal};
use crate::{AppError, AppResult, AppUseCase, JobRunStatus};

/// The most files one delete may name.
pub const ARR_FILE_DELETE_MAX_IDS: usize = 1_000;

/// How long a delete waits for its job before answering that it is still
/// running. Far above any single-file move or removal.
const DELETE_WAIT: Duration = Duration::from_secs(600);

/// How the deletes of one request ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArrFileDeleteOutcome {
    /// Every named file was removed.
    Removed,
    /// A job ended in failure; files after it were not started. `message` is
    /// the job's own error text.
    Failed { message: Option<String> },
    /// A job was still running when the wait ended; files after it were not
    /// started.
    Unfinished,
}

impl AppUseCase {
    /// Removes the media files `arr_ids` name, one file-only delete job at a
    /// time, in the order named, each answered only once its job has ended.
    ///
    /// `None` when any id names no live file `scope` may read; nothing is
    /// started then. The ids are read in batches. A refusal from a job's
    /// start (permission, a shared film file, a running delete of the file,
    /// a path outside its title's folder) is returned as the error, and a
    /// failed or unfinished job ends the request; files named after either
    /// are not started, files before it are already removed.
    pub async fn arr_compat_remove_files(
        &self,
        actor: &User,
        arr_ids: &[i64],
        ids_field: &str,
        scope: &ArrCompatScope,
    ) -> AppResult<Option<ArrFileDeleteOutcome>> {
        let mut seen = HashSet::new();
        let ids: Vec<i64> = arr_ids
            .iter()
            .copied()
            .filter(|id| seen.insert(*id))
            .collect();
        if ids.is_empty() {
            return Err(AppError::validation_refused(
                refusal::ArrCompatRefusal::FileIdsRequired.code(),
                format!("{ids_field} must name at least one id"),
            ));
        }
        if ids.len() > ARR_FILE_DELETE_MAX_IDS {
            return Err(AppError::validation_refused(
                refusal::ArrCompatRefusal::FileTooManyIds.code(),
                format!("{ids_field} may name at most {ARR_FILE_DELETE_MAX_IDS} ids"),
            ));
        }
        let Some(file_ids) = self.arr_compat_scoped_file_ids(&ids, scope).await? else {
            return Ok(None);
        };
        for file_id in &file_ids {
            let outcome = self.arr_compat_remove_file(actor, file_id).await?;
            if outcome != ArrFileDeleteOutcome::Removed {
                return Ok(Some(outcome));
            }
        }
        Ok(Some(ArrFileDeleteOutcome::Removed))
    }

    /// The live files `ids` name, in that order, when every one names a live
    /// file whose title `scope` may read.
    async fn arr_compat_scoped_file_ids(
        &self,
        ids: &[i64],
        scope: &ArrCompatScope,
    ) -> AppResult<Option<Vec<String>>> {
        let scryer = self
            .arr_compat()
            .scryer_ids(ArrIdKind::MediaFile, ids)
            .await?;
        let Some(file_ids) = ids
            .iter()
            .map(|id| scryer.get(id).cloned())
            .collect::<Option<Vec<String>>>()
        else {
            return Ok(None);
        };
        let files: HashMap<String, String> = self
            .arr_compat()
            .live_files(&file_ids)
            .await?
            .into_iter()
            .map(|file| (file.id, file.title_id))
            .collect();
        if files.len() != file_ids.len() {
            return Ok(None);
        }
        let mut title_ids: Vec<String> = files.values().cloned().collect();
        title_ids.sort_unstable();
        title_ids.dedup();
        let readable: HashSet<String> = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(&title_ids, ARR_COMPAT_TITLE_PROJECTION)
            .await?
            .into_iter()
            .filter(|title| scope.allows(title))
            .map(|title| title.id)
            .collect();
        if files.values().any(|title_id| !readable.contains(title_id)) {
            return Ok(None);
        }
        Ok(Some(file_ids))
    }

    /// Starts the file-only delete of `file_id` and waits for its job to end.
    async fn arr_compat_remove_file(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<ArrFileDeleteOutcome> {
        // Subscribed before the start, so the job's end cannot be missed.
        let tracker = &self.runtime.jobs.job_run_tracker;
        let mut events = tracker.subscribe();
        let run_id = self
            .start_remove_media_file_only_job(actor, file_id)
            .await?
            .job_run
            .id;
        let ended = async {
            loop {
                match events.recv().await {
                    Ok(run) if run.id == run_id && run.status.is_terminal() => {
                        return Some(outcome(run.status, run.error_text));
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return None,
                }
                // Its end may have been among events dropped on a lag. A run
                // that is no longer active has ended; its record says how once
                // it is written. The tracker drops a run before it announces
                // the end, so a record not yet terminal means the end is still
                // on its way: keep listening.
                if !tracker.is_run_active(&run_id).await
                    && let Some(outcome) = self.arr_compat_stored_delete_outcome(&run_id).await
                {
                    return Some(outcome);
                }
            }
        };
        if let Ok(Some(outcome)) = tokio::time::timeout(DELETE_WAIT, ended).await {
            return Ok(outcome);
        }
        let stored = self.services.events.job_runs.get_job_run(&run_id).await?;
        Ok(match stored {
            Some(run) if run.status.is_terminal() => outcome(run.status, run.error_text),
            _ => ArrFileDeleteOutcome::Unfinished,
        })
    }

    /// How the stored run `run_id` ended, when its record says it has.
    async fn arr_compat_stored_delete_outcome(&self, run_id: &str) -> Option<ArrFileDeleteOutcome> {
        let run = self
            .services
            .events
            .job_runs
            .get_job_run(run_id)
            .await
            .ok()??;
        run.status
            .is_terminal()
            .then(|| outcome(run.status, run.error_text))
    }
}

fn outcome(status: JobRunStatus, error_text: Option<String>) -> ArrFileDeleteOutcome {
    if status == JobRunStatus::Failed {
        ArrFileDeleteOutcome::Failed {
            message: error_text,
        }
    } else {
        ArrFileDeleteOutcome::Removed
    }
}
