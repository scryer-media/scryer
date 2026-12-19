//! A navigation pass claims the drive, never an encoder or an import record.

use std::path::Path;
use std::time::Duration;

use chrono::Utc;
use scryer_disk::{Access, Disk, EntryKind, Parents, PathReading, Replace};
use scryer_domain::{OpticalDiscType, OpticalImport, OpticalImportState, OpticalReadPhase};
use scryer_transcode_link::checkin::{DriveState, OPTICAL_CONTRACT};
use uuid::Uuid;

use super::inventory::{OpticalDrive, OpticalWorker};
use super::{probe_navigation_blocking, refusal};
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

const NAVIGATION_TIMEOUT: Duration = Duration::from_secs(600);

struct DiscFacts {
    fingerprint: String,
    disc_type: OpticalDiscType,
    total_bytes: u64,
}

impl AppUseCase {
    /// Inspect one worker-scoped drive. The caller receives an optical import
    /// id only after the navigation frame is verified and the claim released.
    pub async fn inspect_optical_disc(&self, actor: &User, drive_id: &str) -> AppResult<String> {
        // The inventory checks ResolveImports before disclosing drive facts.
        let drives = self.optical_drives(actor).await?;
        let Some(drive) = drives.into_iter().find(|d| d.id == drive_id) else {
            if !self.optical_enabled().await? {
                return Err(AppError::validation_refused(
                    refusal::DISABLED,
                    "Optical imports are disabled.",
                ));
            }
            return Err(AppError::validation_refused_with_facts(
                refusal::DRIVE_NOT_FOUND,
                "No connected worker offers this drive.",
                vec![RefusalFact::new("driveId", drive_id)],
            ));
        };
        drive.ensure_ready()?;
        let app = self.clone();
        let creator = actor.id.clone();
        // Keep the bounded operation and its final transition together if
        // the request goes away while the worker holds the drive.
        tokio::spawn(async move { app.inspect_drive(creator, drive).await })
            .await
            .map_err(|_| {
                AppError::validation_refused(
                    refusal::READ_INCOMPLETE,
                    "Disc inspection did not finish.",
                )
            })?
    }

    async fn inspect_drive(&self, creator: String, drive: OpticalDrive) -> AppResult<String> {
        let id = Uuid::new_v4();
        let mut row = OpticalImport::navigating(
            id.to_string(),
            creator,
            drive.worker_id.clone(),
            drive.drive.id.clone(),
            Utc::now(),
        );
        row.disc_label = drive.drive.label.clone();
        let imports = &self.services.workflow.imports;
        if !imports.create_optical_import(&row).await? {
            return Err(drive_refusal(&drive, refusal::DRIVE_BUSY));
        }
        let result = tokio::time::timeout(NAVIGATION_TIMEOUT, self.inspect_navigation(id, &drive))
            .await
            .unwrap_or(Err(refusal::WORKER_DISCONNECTED));
        let result = finish(&mut row, result);
        if !imports.finish_optical_navigation(&row).await? {
            return Err(drive_refusal(&drive, refusal::DISC_CHANGED));
        }
        result
            .map(|_| row.id)
            .map_err(|reason| drive_refusal(&drive, reason))
    }

    async fn inspect_navigation(
        &self,
        id: Uuid,
        drive: &OpticalDrive,
    ) -> Result<DiscFacts, &'static str> {
        let scratch = self
            .transcode_scratch()
            .ok_or(refusal::READ_INCOMPLETE)?
            .to_owned();
        let connections = &self.services.config.transcode_worker_connections;
        let job = format!("optical-nav-{}", Uuid::new_v4());
        let frame = connections
            .optical_navigation(
                &drive.worker_id,
                &job,
                &drive.drive.id,
                drive.drive.generation,
            )
            .await?;
        same_disc(drive, connections.optical_workers())?;
        tokio::task::spawn_blocking(move || {
            let probe = probe_navigation_blocking(&frame, Default::default())
                .map_err(|end| refusal::pass_reason(end).unwrap_or(refusal::DISC_UNREADABLE))?;
            if probe.details.report.budget_exhausted {
                return Err(refusal::NAVIGATION_TOO_LARGE);
            }
            let disc = probe
                .details
                .disc
                .as_ref()
                .ok_or(refusal::DISC_UNREADABLE)?;
            let disc_type = probe.disc_type.ok_or(refusal::DISC_FORMAT_UNSUPPORTED)?;
            if disc.titles.is_empty() {
                return Err(refusal::DISC_UNREADABLE);
            }
            retain_frame(&scratch, id, &frame)?;
            Ok(DiscFacts {
                fingerprint: blake3::Hash::from_bytes(probe.fingerprint)
                    .to_hex()
                    .to_string(),
                disc_type,
                total_bytes: probe.total_bytes,
            })
        })
        .await
        .map_err(|_| refusal::READ_INCOMPLETE)?
    }
}

fn same_disc(drive: &OpticalDrive, workers: Vec<OpticalWorker>) -> Result<(), &'static str> {
    let optical = workers
        .into_iter()
        .find(|worker| worker.worker_id == drive.worker_id && !worker.off)
        .and_then(|worker| worker.optical)
        .filter(|optical| optical.contract == OPTICAL_CONTRACT)
        .ok_or(refusal::WORKER_DISCONNECTED)?;
    let current = optical
        .drives
        .iter()
        .find(|other| other.id == drive.drive.id)
        .ok_or(refusal::DRIVE_NOT_FOUND)?;
    match current.state {
        DriveState::Empty => Err(refusal::DISC_REMOVED),
        _ if current.generation != drive.drive.generation => Err(refusal::DISC_CHANGED),
        DriveState::Ready | DriveState::Reading => Ok(()),
        DriveState::PermissionDenied => Err(refusal::DRIVE_PERMISSION_DENIED),
        _ => Err(refusal::DISC_UNREADABLE),
    }
}

fn retain_frame(scratch: &Path, id: Uuid, frame: &[u8]) -> Result<(), &'static str> {
    let disk = Disk::process();
    let root = scratch.join("optical");
    let folder = root.join(id.to_string());
    if !crate::transcoding::jobs::inside_transcode_scratch(scratch, &folder) {
        return Err(refusal::READ_INCOMPLETE);
    }
    let failed = |_| refusal::READ_INCOMPLETE;
    disk.create_dir_as_blocking(&root, Parents::Create, Access::OwnerOnly)
        .map_err(failed)?;
    // This shared parent alone can already exist. Check it without following
    // links before exclusively creating the fresh inspection's directories.
    if !matches!(
        disk.uncached_blocking(&root),
        PathReading::Known {
            kind: EntryKind::Directory,
            ..
        }
    ) {
        return Err(refusal::READ_INCOMPLETE);
    }
    disk.create_dir_as_blocking(&folder, Parents::MustExist, Access::OwnerOnly)
        .map_err(failed)?;
    let nav = folder.join("nav");
    disk.create_dir_as_blocking(&nav, Parents::MustExist, Access::OwnerOnly)
        .map_err(failed)?;
    disk.write_durable_blocking(&nav.join("frame"), frame, Replace::Never, Access::OwnerOnly)
        .map_err(failed)
}

fn finish(
    row: &mut OpticalImport,
    result: Result<DiscFacts, &'static str>,
) -> Result<(), &'static str> {
    row.updated_at = Utc::now();
    match result {
        Ok(facts) => {
            row.disc_type = Some(facts.disc_type);
            row.disc_fingerprint = Some(facts.fingerprint);
            row.total_bytes = facts.total_bytes;
            row.read_phase = OpticalReadPhase::None;
            Ok(())
        }
        Err(reason) => {
            row.state = OpticalImportState::Failed;
            row.read_phase = OpticalReadPhase::NavigationFailed;
            row.attention_code = Some(reason.to_owned());
            Err(reason)
        }
    }
}

fn drive_refusal(drive: &OpticalDrive, reason: &'static str) -> AppError {
    let facts = match reason {
        refusal::WORKER_DISCONNECTED => vec![RefusalFact::new("workerId", drive.worker_id.clone())],
        refusal::DISC_FORMAT_UNSUPPORTED => vec![RefusalFact::new("discType", "unknown")],
        refusal::NAVIGATION_TOO_LARGE | refusal::READ_INCOMPLETE => vec![],
        _ => vec![RefusalFact::new("driveId", drive.id.clone())],
    };
    AppError::validation_refused_with_facts(
        reason,
        "The worker could not inspect this disc.",
        facts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_transcode_link::checkin::{Drive, Optical};

    #[test]
    fn navigation_requires_the_same_worker_drive_and_insertion() {
        let drive = OpticalDrive {
            id: "worker:tray".into(),
            worker_id: "worker".into(),
            worker_name: "worker".into(),
            drive: Drive {
                id: "tray".into(),
                state: DriveState::Ready,
                generation: 7,
                label: None,
                formats: vec![],
            },
        };
        let checked = |worker: &str, generation, state| {
            same_disc(
                &drive,
                vec![OpticalWorker {
                    worker_id: worker.into(),
                    name: worker.into(),
                    off: false,
                    optical: Some(Optical {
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
            Err(refusal::DISC_CHANGED)
        );
        assert_eq!(
            checked("worker", 8, DriveState::Empty),
            Err(refusal::DISC_REMOVED)
        );
        assert_eq!(
            checked("other", 7, DriveState::Ready),
            Err(refusal::WORKER_DISCONNECTED)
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
            finish(&mut failed, Err(refusal::DISC_CHANGED)),
            Err(refusal::DISC_CHANGED)
        );
        assert_eq!(failed.state, OpticalImportState::Failed);
        assert_eq!(failed.read_phase, OpticalReadPhase::NavigationFailed);
        assert_eq!(
            failed.attention_code.as_deref(),
            Some(refusal::DISC_CHANGED)
        );
        assert!(failed.disc_fingerprint.is_none());
    }

    #[test]
    fn frame_is_retained_only_in_a_fresh_inspection_folder() {
        let root = tempfile::tempdir().unwrap();
        let id = Uuid::new_v4();
        retain_frame(root.path(), id, b"verified").unwrap();
        assert_eq!(
            retain_frame(root.path(), id, b"other"),
            Err(refusal::READ_INCOMPLETE)
        );
        let frame = root
            .path()
            .join("optical")
            .join(id.to_string())
            .join("nav/frame");
        assert_eq!(std::fs::read(frame).unwrap(), b"verified");
    }

    #[cfg(unix)]
    #[test]
    fn redirected_optical_parent_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(other.path(), root.path().join("optical")).unwrap();
        assert_eq!(
            retain_frame(root.path(), Uuid::new_v4(), b"verified"),
            Err(refusal::READ_INCOMPLETE)
        );
        assert_eq!(std::fs::read_dir(other.path()).unwrap().count(), 0);
    }
}
