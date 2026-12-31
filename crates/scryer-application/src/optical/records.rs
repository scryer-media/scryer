//! The optical import rows' upkeep that runs whatever reads the discs:
//! announcing changes, and ending what no task runs any more.

use std::collections::HashSet;
use std::path::Path;

use chrono::Utc;
use tracing::{debug, warn};

use super::{folder, refusal};
use crate::{AppResult, AppUseCase, User};

pub(crate) fn lock<T>(held: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    held.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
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
                crate::IntegrationReason::LibraryAccessDenied,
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

    /// Announce the optical import whose import record is `import_id`, as a
    /// copy of one of its titles moved on. Read only while someone listens;
    /// a record of another kind of import announces nothing.
    pub(crate) async fn announce_optical_import_of(&self, import_id: &str) {
        let events = &self.runtime.events.optical_import_changed_broadcast;
        if events.receiver_count() == 0 {
            return;
        }
        match self
            .services
            .workflow
            .imports
            .optical_import_of_record(import_id)
            .await
        {
            Ok(Some(changed)) => {
                let _ = events.send(changed);
            }
            Ok(None) => {}
            Err(error) => {
                warn!(import_id, error = %error, "could not read a changed optical import")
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
                refusal::OpticalReason::WorkerDisconnected,
                Utc::now(),
            )
            .await;
        match ended {
            Ok(ended) => {
                for ended in ended {
                    let id = ended.id;
                    debug!(optical_import_id = %id, reason = refusal::OpticalReason::WorkerDisconnected.code(), "ended an optical inspection no worker connection runs");
                    // One that only lost the scan of its titles keeps what
                    // its inspection stored.
                    if !ended.still_open {
                        self.remove_optical_folder(&id).await;
                    }
                    self.announce_optical_import(&id).await;
                }
            }
            Err(error) => {
                warn!(error = %error, "could not end stale optical inspections");
            }
        }
    }

    /// Close the imports whose copy outlived its lifetime, with
    /// [`refusal::OpticalReason::CopyExpired`], and remove their folders. A read that is
    /// queued or running holds its import open.
    pub(crate) async fn expire_optical_imports(&self) {
        self.fail_optical_reads_without_job().await;
        self.end_lapsed_optical_previews(Utc::now()).await;
        let expired = self
            .services
            .workflow
            .imports
            .expire_optical_imports(Utc::now(), refusal::OpticalReason::CopyExpired)
            .await;
        match expired {
            Ok(expired) => {
                // A read held for its disc is still a queued job.
                self.cancel_optical_reads_of(&expired).await;
                for id in expired {
                    debug!(optical_import_id = %id, reason = refusal::OpticalReason::CopyExpired.code(), "an optical import's copy expired");
                    self.end_optical_previews_of(&id, refusal::OpticalReason::CopyExpired)
                        .await;
                    self.remove_optical_folder(&id).await;
                    self.announce_optical_import(&id).await;
                }
            }
            Err(error) => warn!(error = %error, "could not expire optical imports"),
        }
    }

    /// Fail the reads left queued or reading with no read job open, with
    /// [`refusal::OpticalReason::ReadIncomplete`], so their drive and space go free and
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
            .fail_optical_reads_without_job(
                &ids,
                refusal::OpticalReason::ReadIncomplete,
                Utc::now(),
            )
            .await
        {
            Ok(failed) => {
                drop(held);
                for id in failed {
                    debug!(optical_import_id = %id, reason = refusal::OpticalReason::ReadIncomplete.code(), "an optical read had no job; it can be started again");
                    self.announce_optical_import(&id).await;
                    self.hold_titles_of_earlier_read(&id);
                }
            }
            Err(error) => warn!(error = %error, "could not fail the optical reads without a job"),
        }
    }

    /// The titles a read that ended without its files had let go of go back
    /// to what the earlier read decides of them, when the import went back to
    /// one; otherwise it is not ready and nothing happens. From its own task:
    /// their copies queue through the queue's lock.
    pub(crate) fn hold_titles_of_earlier_read(&self, id: &str) {
        let (app, id) = (self.clone(), id.to_owned());
        self.transcode_queue()
            .spawn_optical_until(|stop| async move {
                tokio::select! {
                    biased;
                    () = stop.cancelled() => {}
                    () = app.queue_optical_titles_if_ready(&id) => {}
                }
            });
    }

    /// At start-up, check that every import a read left ready still holds
    /// its stream files at their lengths, or the word of the worker that
    /// holds them; one that does not is marked
    /// failed with [`refusal::OpticalReason::ReadIncomplete`], so it can be read again.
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
                    .filter(|row| match (row.copy_mode, row.disc_place) {
                        (
                            scryer_domain::OpticalCopyMode::WholeDisc,
                            scryer_domain::OpticalDiscPlace::Scryer,
                        ) => {
                            !folder::tree_holds_streams_blocking(&scratch, &row.id).unwrap_or(false)
                        }
                        // The files are its worker's; what it said it holds
                        // is all there is here.
                        (
                            scryer_domain::OpticalCopyMode::WholeDisc,
                            scryer_domain::OpticalDiscPlace::Worker,
                        ) => super::held_copy::read_blocking(&scratch, &row.id).is_err(),
                        (scryer_domain::OpticalCopyMode::SelectedTitles, _) => {
                            super::chosen_titles::titles_read_blocking(&scratch, &row.id)
                                .map_or(true, |read| read.is_empty())
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .await
        };
        let Ok(lost) = checked else {
            return;
        };
        for crate::ReadyOpticalImport {
            id,
            read_job_id: job_id,
            ..
        } in lost
        {
            let change = scryer_domain::OpticalReadChange {
                id: id.clone(),
                job_id: job_id.unwrap_or_default(),
                state: scryer_domain::OpticalImportState::Open,
                read_phase: scryer_domain::OpticalReadPhase::Failed,
                attention_code: Some(refusal::OpticalReason::ReadIncomplete.code().to_owned()),
                attempt: 0,
                received_bytes: 0,
                reader_progress: None,
                attempts: scryer_domain::OpticalReadAttempts::default(),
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
                    debug!(optical_import_id = %id, reason = refusal::OpticalReason::ReadIncomplete.code(), "an optical import's read files are no longer all there");
                    self.announce_optical_import(&id).await;
                }
                Ok(false) => {}
                Err(error) => {
                    warn!(optical_import_id = %id, error = %error, "could not mark an optical import's read incomplete");
                }
            }
        }
    }

    /// At start-up, remove the scratch folders of optical imports that have
    /// ended. An import's row is closed before its folder is removed, so a
    /// stop between the two, or a removal that failed, leaves a folder no
    /// import uses again. Only a folder named by an id whose import has
    /// ended is removed, as [`Self::remove_optical_folder`] removes it; a
    /// name that is not an id, an open import's folder and an id no import
    /// has are left. One listing and one read per 500 folders.
    pub(crate) async fn remove_ended_optical_folders(&self) {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return;
        };
        let Ok(ids) =
            tokio::task::spawn_blocking(move || folder::import_folder_ids_blocking(&scratch)).await
        else {
            return;
        };
        if ids.is_empty() {
            return;
        }
        let ended = match self
            .services
            .workflow
            .imports
            .ended_optical_imports_among(&ids)
            .await
        {
            Ok(ended) => ended,
            Err(error) => {
                warn!(error = %error, "could not read which optical imports with a scratch folder have ended");
                return;
            }
        };
        for id in ended {
            debug!(optical_import_id = %id, "removing the scratch folder an ended optical import left");
            self.remove_optical_folder(&id).await;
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
        self.end_optical_previews_of(id, refusal::OpticalReason::ImportEnded)
            .await;
        // Nothing more is received into its reads, and the workers drop what
        // they kept of them.
        self.services
            .config
            .transcode_worker_connections
            .release_optical_reads(id)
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
            warn!(optical_import_id = %id, reason = reason.code(), "could not remove an optical import's scratch folder");
        }
        self.forget_optical_previews(id).await;
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use crate::optical::folder;
    use crate::optical::test_harness::{Harness, IMPORT_ID};
    use scryer_domain::{OpticalImportState, OpticalReadPhase};

    /// The folder names a sweep may meet, beside the ended import's own.
    const OPEN_OR_UNKNOWN: &str = "5c1d7f3e-2a4b-4c6d-8e9f-0a1b2c3d4e5f";
    const UPPER_CASE: &str = "7E2A9C14-3B5D-4F60-8A71-92C3D4E5F607";

    fn fill(folder: &std::path::Path) {
        std::fs::create_dir_all(folder.join("tree/BDMV/STREAM")).unwrap();
        std::fs::write(folder.join("tree/BDMV/STREAM/00001.m2ts"), b"synthetic").unwrap();
    }

    #[test]
    fn import_folders_are_listed_by_the_ids_scryer_writes_only() {
        let scratch = tempfile::tempdir().unwrap();
        assert!(folder::import_folder_ids_blocking(scratch.path()).is_empty());
        let optical = folder::optical_root(scratch.path());
        for name in [IMPORT_ID, OPEN_OR_UNKNOWN, UPPER_CASE, "not-an-id"] {
            std::fs::create_dir_all(optical.join(name)).unwrap();
        }
        assert_eq!(
            folder::import_folder_ids_blocking(scratch.path()),
            vec![IMPORT_ID.to_owned(), OPEN_OR_UNKNOWN.to_owned()]
        );
    }

    /// A folder left by an import that ended goes at start-up; the folder
    /// of an import that is open, an id no import has, names Scryer does not
    /// write and everything beside `optical` stay.
    #[tokio::test]
    async fn the_folder_an_ended_import_left_is_removed_and_its_neighbours_stay() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        let ended = harness.import_folder();
        fill(&ended);
        let optical = folder::optical_root(harness.scratch());
        for name in [OPEN_OR_UNKNOWN, UPPER_CASE, "not-an-id"] {
            fill(&optical.join(name));
        }
        std::fs::write(optical.join("keep.txt"), b"synthetic").unwrap();
        let job = harness.scratch().join("job-1");
        std::fs::create_dir(&job).unwrap();
        std::fs::write(job.join("title.mkv"), b"synthetic").unwrap();

        // Open: nothing goes.
        harness.app.remove_ended_optical_folders().await;
        assert!(ended.join("tree/BDMV/STREAM/00001.m2ts").exists());

        harness.imports.row.lock().unwrap().as_mut().unwrap().state = OpticalImportState::Completed;
        harness.app.remove_ended_optical_folders().await;
        assert!(!ended.exists());
        for name in [OPEN_OR_UNKNOWN, UPPER_CASE, "not-an-id"] {
            assert!(
                optical
                    .join(name)
                    .join("tree/BDMV/STREAM/00001.m2ts")
                    .exists(),
                "{name}"
            );
        }
        assert!(optical.join("keep.txt").exists());
        assert!(job.join("title.mkv").exists());
    }
}
