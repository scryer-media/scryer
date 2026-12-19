//! The optical import rows' upkeep that runs whatever reads the discs:
//! announcing changes, and ending what no task runs any more.

use std::collections::HashSet;
use std::path::Path;

use chrono::Utc;
use tracing::{debug, warn};

use super::{folder, refusal};
use crate::{AppResult, AppUseCase, User};

pub(crate) fn lock(
    set: &std::sync::Mutex<HashSet<String>>,
) -> std::sync::MutexGuard<'_, HashSet<String>> {
    set.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The optical import changes one subscriber may see, from its permissions
/// as they stood when it subscribed: a change in a library where it may
/// resolve imports, and a change with no library yet when the import is
/// its own or it is an administrator.
#[derive(Clone, Debug)]
pub struct OpticalImportChangeFilter {
    viewer: super::OpticalImportViewer,
    library_ids: HashSet<String>,
}

impl OpticalImportChangeFilter {
    /// Whether the subscriber may see `change`.
    pub fn passes(&self, change: &super::OpticalImportChanged) -> bool {
        match change.library_id.as_deref() {
            Some(library_id) => self.library_ids.contains(library_id),
            None => self.viewer.may_see_unplaced(&change.created_by),
        }
    }
}

impl AppUseCase {
    /// Changes to optical imports, each with the library and owner that
    /// decide who may see it, for those who may see any, with the filter
    /// that passes on only the changes this actor may see. The actor's
    /// permissions are read once, here, never per change. Refused with
    /// `LIBRARY_ACCESS_DENIED` when it may resolve imports in no library.
    pub async fn subscribe_optical_import_changes(
        &self,
        actor: &User,
    ) -> AppResult<(
        tokio::sync::broadcast::Receiver<super::OpticalImportChanged>,
        OpticalImportChangeFilter,
    )> {
        let library_ids: HashSet<String> = self
            .authorized_library_ids(
                actor,
                None,
                scryer_domain::LibraryPermission::ResolveImports,
            )
            .await?
            .into_iter()
            .collect();
        if library_ids.is_empty() {
            return Err(crate::AppError::unauthorized_reason(
                crate::error_reasons::integration::LIBRARY_ACCESS_DENIED,
                "You do not have access to this library".to_string(),
            ));
        }
        let filter = OpticalImportChangeFilter {
            viewer: self.optical_import_viewer(actor).await?,
            library_ids,
        };
        let receiver = self
            .runtime
            .events
            .optical_import_changed_broadcast
            .subscribe();
        Ok((receiver, filter))
    }

    /// Announce that the import `id` changed, with its library and owner.
    /// Read only while someone listens; an import no longer there is not
    /// announced.
    pub(crate) async fn announce_optical_import(&self, id: &str) {
        let events = &self.runtime.events.optical_import_changed_broadcast;
        if events.receiver_count() == 0 {
            return;
        }
        match self
            .services
            .workflow
            .imports
            .optical_import_summary(id)
            .await
        {
            Ok(Some(row)) => {
                let _ = events.send(super::OpticalImportChanged {
                    id: row.id,
                    library_id: row.library_id,
                    created_by: row.created_by,
                });
            }
            Ok(None) => {}
            Err(error) => {
                warn!(optical_import_id = id, error = %error, "could not read a changed optical import")
            }
        }
    }

    /// End the navigations an earlier process, or a worker's earlier
    /// connection, left open, so they no longer hold a drive: every one at
    /// start-up (`worker` `None`), and a worker's own when its control
    /// stream opens. A navigation a task of this process still runs is left
    /// to that task.
    pub async fn end_stale_optical_navigation(&self, worker: Option<&str>) {
        let running: HashSet<String> = lock(&self.runtime.imports.optical_inspections).clone();
        let ended = self
            .services
            .workflow
            .imports
            .end_stale_optical_navigation(
                worker,
                &running,
                refusal::WORKER_DISCONNECTED,
                Utc::now(),
            )
            .await;
        match ended {
            Ok(ended) => {
                for id in ended {
                    debug!(optical_import_id = %id, reason = refusal::WORKER_DISCONNECTED, "ended an optical inspection no worker connection runs");
                    self.remove_optical_folder(&id).await;
                    self.announce_optical_import(&id).await;
                }
            }
            Err(error) => {
                warn!(error = %error, "could not end stale optical inspections");
            }
        }
    }

    /// Close the imports whose copy outlived its lifetime, with
    /// [`refusal::COPY_EXPIRED`], and remove their folders. A read that is
    /// queued or running holds its import open.
    pub(crate) async fn expire_optical_imports(&self) {
        self.fail_optical_reads_without_job().await;
        self.end_lapsed_optical_previews(Utc::now()).await;
        let expired = self
            .services
            .workflow
            .imports
            .expire_optical_imports(Utc::now(), refusal::COPY_EXPIRED)
            .await;
        match expired {
            Ok(expired) => {
                for id in expired {
                    debug!(optical_import_id = %id, reason = refusal::COPY_EXPIRED, "an optical import's copy expired");
                    self.end_optical_previews_of(&id, refusal::COPY_EXPIRED)
                        .await;
                    self.remove_optical_folder(&id).await;
                    self.announce_optical_import(&id).await;
                }
            }
            Err(error) => warn!(error = %error, "could not expire optical imports"),
        }
    }

    /// Fail the reads left queued or reading with no read job open, with
    /// [`refusal::READ_INCOMPLETE`], so their drive and space go free and
    /// they can be read again. At start-up and in each expiry pass. A read
    /// being started holds its import's lock until its job is queued, so it
    /// is not taken for one.
    pub(crate) async fn fail_optical_reads_without_job(&self) {
        let imports = &self.services.workflow.imports;
        let ids = match imports.optical_reads_without_job().await {
            Ok(ids) => ids,
            Err(error) => {
                warn!(error = %error, "could not read the optical reads without a job");
                return;
            }
        };
        if ids.is_empty() {
            return;
        }
        let locks = &self.runtime.imports.optical_import_locks;
        let mut held = Vec::with_capacity(ids.len());
        for id in &ids {
            held.push(locks.lock(id).await);
        }
        match imports
            .fail_optical_reads_without_job(&ids, refusal::READ_INCOMPLETE, Utc::now())
            .await
        {
            Ok(failed) => {
                drop(held);
                for id in failed {
                    debug!(optical_import_id = %id, reason = refusal::READ_INCOMPLETE, "an optical read had no job; it can be started again");
                    self.announce_optical_import(&id).await;
                }
            }
            Err(error) => warn!(error = %error, "could not fail the optical reads without a job"),
        }
    }

    /// At start-up, check that every import a read left ready still holds
    /// its stream files at their lengths; one that does not is marked
    /// failed with [`refusal::READ_INCOMPLETE`], so it can be read again.
    /// Nothing is re-hashed.
    pub(crate) async fn reconcile_ready_optical_imports(&self) {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return;
        };
        let ready = match self.services.workflow.imports.ready_optical_imports().await {
            Ok(ready) => ready,
            Err(error) => {
                warn!(error = %error, "could not read the ready optical imports");
                return;
            }
        };
        if ready.is_empty() {
            return;
        }
        let checked = {
            let scratch = scratch.clone();
            tokio::task::spawn_blocking(move || {
                ready
                    .into_iter()
                    .filter(|(id, _)| {
                        !folder::tree_holds_streams_blocking(&scratch, id).unwrap_or(false)
                    })
                    .collect::<Vec<_>>()
            })
            .await
        };
        let Ok(lost) = checked else {
            return;
        };
        for (id, job_id) in lost {
            let change = scryer_domain::OpticalReadChange {
                id: id.clone(),
                job_id: job_id.unwrap_or_default(),
                state: scryer_domain::OpticalImportState::Open,
                read_phase: scryer_domain::OpticalReadPhase::Failed,
                attention_code: Some(refusal::READ_INCOMPLETE.to_owned()),
                attempt: 0,
                received_bytes: 0,
                release_reservation: true,
                at: Utc::now(),
            };
            match self
                .services
                .workflow
                .imports
                .change_optical_read(&change)
                .await
            {
                Ok(true) => {
                    debug!(optical_import_id = %id, reason = refusal::READ_INCOMPLETE, "an optical import's read files are no longer all there");
                    self.announce_optical_import(&id).await;
                }
                Ok(false) => {}
                Err(error) => {
                    warn!(optical_import_id = %id, error = %error, "could not mark an optical import's read incomplete");
                }
            }
        }
    }

    /// Remove an optical import's own scratch folder, naming it. Previews
    /// of the import still open end first, with `OPTICAL_IMPORT_ENDED`
    /// unless the caller ended them with its own reason. Called once the
    /// import's row is closed. The import's folder lock is held from ending
    /// its previews to forgetting them, so no menu draw, preview request,
    /// arriving preview file or keep writes into the folder as it goes;
    /// each of those reads under the same lock that the import is open, or
    /// that its preview still runs, and does nothing otherwise.
    pub(crate) async fn remove_optical_folder(&self, id: &str) {
        let _folder = self.optical_previews_state().folders.lock(id).await;
        self.end_optical_previews_of(id, refusal::IMPORT_ENDED)
            .await;
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            self.forget_optical_previews(id).await;
            return;
        };
        let removed_id = id.to_owned();
        let removed = tokio::task::spawn_blocking(move || {
            folder::remove_import_folder_blocking(&scratch, &removed_id)
                .map_err(|reason| (removed_id, reason))
        })
        .await;
        if let Ok(Err((id, reason))) = removed {
            warn!(optical_import_id = %id, reason, "could not remove an optical import's scratch folder");
        }
        self.forget_optical_previews(id).await;
    }
}
