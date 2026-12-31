//! A navigation pass claims the drive, never an encoder or an import record.
//! It runs behind the request: the caller gets the optical import's id at
//! once, and the outcome is recorded on that row and announced.

use chrono::Utc;
use scryer_domain::{
    OpticalDiscType, OpticalImport, OpticalImportState, OpticalReadPhase, OpticalReadReport,
};
use scryer_transcode_link::checkin::{DriveState, OPTICAL_CONTRACT};
use tracing::{info, warn};
use uuid::Uuid;

use super::inventory::{OpticalDrive, OpticalWorker};
use super::records::lock;
use super::{NAVIGATION_DEADLINE, folder, navigation_job_id, probe_navigation_blocking, refusal};
use crate::transcoding::jobs::bounded_detail;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

struct DiscFacts {
    fingerprint: String,
    disc_type: OpticalDiscType,
    total_bytes: u64,
}

/// Why an inspection failed, with what the worker said of its pass.
struct FailedInspection {
    reason: refusal::OpticalReason,
    report: Option<Box<OpticalReadReport>>,
}

impl From<refusal::OpticalReason> for FailedInspection {
    fn from(reason: refusal::OpticalReason) -> Self {
        Self {
            reason,
            report: None,
        }
    }
}

impl From<refusal::FailedNavigation> for FailedInspection {
    fn from(failed: refusal::FailedNavigation) -> Self {
        Self {
            reason: failed.error.reason(),
            report: failed.report,
        }
    }
}

impl AppUseCase {
    /// Start inspecting one worker-scoped drive and return the optical
    /// import's id: the open import of the disc in it when it has one, which
    /// goes on as it was left, else a new one. The navigation pass runs behind
    /// the request; its outcome is recorded on the row (`read_phase`,
    /// `attention_code`) and announced on
    /// [`Self::subscribe_optical_import_changes`].
    pub async fn inspect_optical_disc(&self, actor: &User, drive_id: &str) -> AppResult<String> {
        // The inventory checks ResolveImports before disclosing drive facts.
        let listed = |drives: Vec<OpticalDrive>| drives.into_iter().find(|d| d.id == drive_id);
        let Some(mut drive) = listed(self.optical_drives(actor).await?) else {
            return Err(self.unlisted_drive_refusal(drive_id).await?);
        };
        if let Some(kept) = self.open_import_of_disc_in(&drive).await? {
            return match self.optical_import(actor, &kept).await {
                Ok(_) => Ok(kept),
                // Another's: the disc has its one import.
                Err(AppError::NotFound(_) | AppError::NotFoundReason { .. }) => {
                    Err(drive_refusal(&drive, refusal::OpticalReason::DriveBusy))
                }
                Err(error) => Err(error),
            };
        }
        self.ensure_optical_worker_takes_work(&drive.worker_id)
            .await?;
        // A menu fetched ahead of a read gives way to a new inspection.
        if self
            .take_drive_from_menu_fetch(&drive.worker_id, &drive.drive.id, drive.drive.generation)
            .await
        {
            drive = match listed(self.optical_drives(actor).await?) {
                Some(drive) => drive,
                None => return Err(self.unlisted_drive_refusal(drive_id).await?),
            };
        }
        drive.ensure_ready()?;
        let id = Uuid::new_v4().to_string();
        let mut row = OpticalImport::navigating(
            id.clone(),
            actor.id.clone(),
            drive.worker_id.clone(),
            drive.drive.id.clone(),
            Utc::now(),
        );
        row.disc_label = drive.drive.label.clone();
        row.drive_generation = Some(drive.drive.generation);
        // Counted as running before the row exists, so a reconciliation
        // never takes this inspection for one an earlier process left.
        let running = self.runtime.imports.optical_inspections.clone();
        lock(&running).insert(id.clone());
        let created = self
            .services
            .workflow
            .imports
            .create_optical_import(&row)
            .await;
        match created {
            Ok(true) => (),
            Ok(false) => {
                lock(&running).remove(&id);
                return Err(drive_refusal(&drive, refusal::OpticalReason::DriveBusy));
            }
            Err(error) => {
                lock(&running).remove(&id);
                return Err(error);
            }
        }
        self.announce_optical_import(&id).await;
        let app = self.clone();
        let task_id = id.clone();
        tokio::spawn(async move {
            let generation = drive.drive.generation;
            let inspected = app.inspect_drive(row, drive).await;
            lock(&running).remove(&task_id);
            if let Some(row) = inspected {
                app.fetch_optical_menu_ahead(row, generation);
            }
            app.announce_optical_import(&task_id).await;
        });
        Ok(id)
    }

    /// Inspect the drive's disc and record the outcome; the row once the
    /// disc is known and recorded.
    async fn inspect_drive(
        &self,
        mut row: OpticalImport,
        drive: OpticalDrive,
    ) -> Option<OpticalImport> {
        // One that began before this inspection's row was there.
        self.take_drive_from_menu_fetch(&drive.worker_id, &drive.drive.id, drive.drive.generation)
            .await;
        let result = match tokio::time::timeout(
            NAVIGATION_DEADLINE,
            self.inspect_navigation(&row.id, &drive),
        )
        .await
        {
            Ok(result) => result,
            Err(_) if self.optical_worker_connected(&drive.worker_id) => {
                Err(refusal::OpticalReason::NavigationTimedOut.into())
            }
            Err(_) => Err(refusal::OpticalReason::WorkerDisconnected.into()),
        };
        let failed = finish(&mut row, result).is_err();
        if failed {
            self.remove_optical_folder(&row.id).await;
        } else if self.gives_way(&row).await {
            // Its own copy of the navigation goes; the kept import has its.
            self.remove_optical_folder(&row.id).await;
            return None;
        }
        match self
            .services
            .workflow
            .imports
            .finish_optical_navigation(&row)
            .await
        {
            Ok(true) => return (!failed).then_some(row),
            // A reconciliation ended it first; its folder went with it.
            Ok(false) => {
                if !failed {
                    self.remove_optical_folder(&row.id).await;
                }
            }
            Err(error) => {
                warn!(optical_import_id = %row.id, error = %error, "could not record an optical inspection's outcome");
            }
        }
        None
    }

    /// End the inspection `row` in favour of an open import of the same disc
    /// in the same drive, from before the disc was taken out or its worker
    /// restarted. Returns whether there was one that goes on.
    async fn gives_way(&self, row: &OpticalImport) -> bool {
        let Some(fingerprint) = row.disc_fingerprint.as_deref() else {
            return false;
        };
        let imports = &self.services.workflow.imports;
        let continued = async {
            let Some(kept) = imports
                .open_optical_import_of_disc(&row.worker_id, &row.drive_id, fingerprint, &row.id)
                .await?
            else {
                return Ok(None);
            };
            let went_on = imports
                .continue_optical_import(&row.id, &kept, row.drive_generation, Utc::now())
                .await?;
            AppResult::Ok(went_on.then_some(kept))
        };
        match continued.await {
            Ok(Some(kept)) => {
                info!(optical_import_id = %row.id, kept = %kept, "a disc has an open import already, which goes on");
                self.announce_optical_import(&kept).await;
                true
            }
            Ok(None) => false,
            Err(error) => {
                warn!(optical_import_id = %row.id, error = %error, "could not look for a disc's open import");
                false
            }
        }
    }

    fn optical_worker_connected(&self, worker_id: &str) -> bool {
        self.services
            .config
            .transcode_worker_connections
            .optical_workers()
            .iter()
            .any(|worker| worker.worker_id == worker_id)
    }

    async fn inspect_navigation(
        &self,
        id: &str,
        drive: &OpticalDrive,
    ) -> Result<DiscFacts, FailedInspection> {
        let scratch = self
            .transcode_scratch()
            .ok_or(refusal::OpticalReason::ReadIncomplete)?
            .to_owned();
        let connections = &self.services.config.transcode_worker_connections;
        let job = navigation_job_id();
        let frame = connections
            .optical_navigation(
                &drive.worker_id,
                &job,
                &drive.drive.id,
                drive.drive.generation,
            )
            .await?;
        same_disc(drive, connections.optical_workers())?;
        let id = id.to_owned();
        tokio::task::spawn_blocking(move || -> Result<DiscFacts, refusal::OpticalReason> {
            let probe = probe_navigation_blocking(&frame, Default::default()).map_err(|end| {
                refusal::pass_reason(end).unwrap_or(refusal::OpticalReason::DiscUnreadable)
            })?;
            if probe.details.report.budget_exhausted {
                return Err(refusal::OpticalReason::NavigationTooLarge);
            }
            let disc = probe
                .details
                .disc
                .as_ref()
                .ok_or(refusal::OpticalReason::DiscUnreadable)?;
            let disc_type = probe
                .disc_type
                .ok_or(refusal::OpticalReason::DiscFormatUnsupported)?;
            if disc.titles.is_empty() {
                return Err(refusal::OpticalReason::DiscUnreadable);
            }
            folder::store_navigation_blocking(&scratch, &id, &frame)?;
            Ok(DiscFacts {
                fingerprint: blake3::Hash::from_bytes(probe.fingerprint)
                    .to_hex()
                    .to_string(),
                disc_type,
                total_bytes: probe.total_bytes,
            })
        })
        .await
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)?
        .map_err(FailedInspection::from)
    }
}

fn same_disc(
    drive: &OpticalDrive,
    workers: Vec<OpticalWorker>,
) -> Result<(), refusal::OpticalReason> {
    let optical = workers
        .into_iter()
        .find(|worker| worker.worker_id == drive.worker_id && !worker.off)
        .and_then(|worker| worker.optical)
        .filter(|optical| optical.contract == OPTICAL_CONTRACT)
        .ok_or(refusal::OpticalReason::WorkerDisconnected)?;
    let current = optical
        .drives
        .iter()
        .find(|other| other.id == drive.drive.id)
        .ok_or(refusal::OpticalReason::DriveNotFound)?;
    match current.state {
        DriveState::Empty => Err(refusal::OpticalReason::DiscRemoved),
        _ if current.generation != drive.drive.generation => {
            Err(refusal::OpticalReason::DiscChanged)
        }
        DriveState::Ready | DriveState::Reading => Ok(()),
        DriveState::PermissionDenied => Err(refusal::OpticalReason::DrivePermissionDenied),
        _ => Err(refusal::OpticalReason::DiscUnreadable),
    }
}

fn finish(
    row: &mut OpticalImport,
    result: Result<DiscFacts, FailedInspection>,
) -> Result<(), refusal::OpticalReason> {
    row.updated_at = Utc::now();
    match result {
        Ok(facts) => {
            row.disc_type = Some(facts.disc_type);
            row.disc_fingerprint = Some(facts.fingerprint);
            row.total_bytes = facts.total_bytes;
            row.read_phase = OpticalReadPhase::None;
            Ok(())
        }
        Err(FailedInspection { reason, report }) => {
            row.state = OpticalImportState::Failed;
            row.read_phase = OpticalReadPhase::NavigationFailed;
            row.attention_code = Some(reason.code().to_owned());
            if let Some(report) = report {
                row.read_detail = report.detail.as_deref().and_then(bounded_detail);
                row.read_cause = report.cause;
            }
            Err(reason)
        }
    }
}

/// The refusal for a drive, with the facts its code promises.
fn drive_refusal(drive: &OpticalDrive, reason: refusal::OpticalReason) -> AppError {
    AppError::validation_refused_with_facts(
        reason,
        "The worker could not inspect this disc.",
        vec![
            RefusalFact::new("driveId", drive.id.clone()),
            RefusalFact::new("workerId", drive.worker_id.clone()),
        ],
    )
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use scryer_transcode_link::checkin::{Drive, Optical};

    #[test]
    fn navigation_requires_the_same_worker_drive_and_insertion() {
        let drive = OpticalDrive {
            id: "worker:tray".into(),
            worker_id: "worker".into(),
            worker_name: "worker".into(),
            worker_started_at: None,
            drive: Drive {
                id: "tray".into(),
                state: DriveState::Ready,
                generation: 7,
                label: None,
                formats: vec![],
                disc_kind: None,
            },
        };
        let checked = |worker: &str, generation, state| {
            same_disc(
                &drive,
                vec![OpticalWorker {
                    worker_id: worker.into(),
                    name: worker.into(),
                    off: false,
                    started_at: None,
                    optical: Some(Optical {
                        resume_reads: false,
                        hold_reads: false,
                        early_previews: false,
                        clip_ranges: false,
                        title_builds: None,
                        menu_clips: false,
                        menu_pages: false,
                        contract: OPTICAL_CONTRACT,
                        readers: vec![],
                        drives: vec![Drive {
                            generation,
                            state,
                            ..drive.drive.clone()
                        }],
                    }),
                }],
            )
        };
        assert_eq!(checked("worker", 7, DriveState::Ready), Ok(()));
        assert_eq!(checked("worker", 7, DriveState::Reading), Ok(()));
        assert_eq!(
            checked("worker", 8, DriveState::Ready),
            Err(refusal::OpticalReason::DiscChanged)
        );
        assert_eq!(
            checked("worker", 8, DriveState::Empty),
            Err(refusal::OpticalReason::DiscRemoved)
        );
        assert_eq!(
            checked("other", 7, DriveState::Ready),
            Err(refusal::OpticalReason::WorkerDisconnected)
        );
    }

    #[test]
    fn success_and_failure_both_leave_the_exclusive_navigation_phase() {
        let mut row = OpticalImport::navigating(
            "id".into(),
            "actor".into(),
            "worker".into(),
            "tray".into(),
            Utc::now(),
        );
        let mut failed = row.clone();
        let facts = DiscFacts {
            fingerprint: "ab".repeat(32),
            disc_type: OpticalDiscType::BluRay,
            total_bytes: 4096,
        };
        finish(&mut row, Ok(facts)).unwrap();
        assert_eq!(row.read_phase, OpticalReadPhase::None);
        assert_eq!(row.total_bytes, 4096);
        assert_eq!(row.disc_type, Some(OpticalDiscType::BluRay));
        assert_eq!(row.disc_fingerprint, Some("ab".repeat(32)));
        assert_eq!(row.import_id, None);
        assert_eq!(
            finish(&mut failed, Err(refusal::OpticalReason::DiscChanged.into())),
            Err(refusal::OpticalReason::DiscChanged)
        );
        assert_eq!(failed.state, OpticalImportState::Failed);
        assert_eq!(failed.read_phase, OpticalReadPhase::NavigationFailed);
        assert_eq!(
            failed.attention_code.as_deref(),
            Some(refusal::OpticalReason::DiscChanged.code())
        );
        assert!(failed.disc_fingerprint.is_none());
    }
}
