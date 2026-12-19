//! Live drive facts belong to the connection that reported them.
use super::refusal;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};
use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};

/// A checked-in worker can have reading turned off, lack the protocol,
/// or report a list of drives, including an empty list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalWorker {
    pub worker_id: String,
    pub name: String,
    pub off: bool,
    pub optical: Option<Optical>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalDrive {
    pub id: String,
    pub worker_id: String,
    pub worker_name: String,
    pub drive: Drive,
}

impl OpticalDrive {
    pub fn ensure_ready(&self) -> AppResult<()> {
        let (code, message) = match self.drive.state {
            DriveState::Ready => return Ok(()),
            DriveState::Reading => (refusal::DRIVE_BUSY, "The drive is busy."),
            DriveState::PermissionDenied => (
                refusal::DRIVE_PERMISSION_DENIED,
                "The worker needs access to the optical drive.",
            ),
            DriveState::Empty => (refusal::DISC_REMOVED, "The drive is empty."),
            _ => (refusal::DISC_UNREADABLE, "The disc is not ready to read."),
        };
        Err(AppError::validation_refused_with_facts(
            code,
            message,
            vec![RefusalFact::new("driveId", self.id.clone())],
        ))
    }
}

fn drives(workers: Vec<OpticalWorker>) -> Vec<OpticalDrive> {
    let mut result = Vec::new();
    for worker in workers {
        let Some(optical) = worker
            .optical
            .filter(|o| !worker.off && o.contract == OPTICAL_CONTRACT)
        else {
            continue;
        };
        for drive in optical.drives {
            // The worker-local opaque id alone is not unique across machines.
            let id = format!("{}:{}", worker.worker_id, drive.id);
            result.push(OpticalDrive {
                id,
                worker_id: worker.worker_id.clone(),
                worker_name: worker.name.clone(),
                drive,
            });
        }
    }
    result.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    result
}

impl AppUseCase {
    pub async fn optical_drives(&self, actor: &User) -> AppResult<Vec<OpticalDrive>> {
        self.require_any_library_permission(
            actor,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        if !self.optical_enabled().await? {
            return Ok(Vec::new());
        }
        Ok(drives(
            self.services
                .config
                .transcode_worker_connections
                .optical_workers(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_worker_scoped_and_require_the_live_contract() {
        let worker = |id: &str, off, contract| OpticalWorker {
            worker_id: id.into(),
            name: id.into(),
            off,
            optical: Some(Optical {
                contract,
                readers: vec![],
                drives: vec![Drive {
                    id: "drive".into(),
                    generation: 3,
                    label: None,
                    formats: vec![],
                    state: DriveState::PermissionDenied,
                }],
            }),
        };
        let found = drives(vec![
            worker("b", false, 1),
            worker("a", false, 1),
            worker("off", true, 1),
            worker("future", false, 2),
        ]);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].id, "a:drive");
        assert_eq!(found[1].id, "b:drive");
        assert_eq!(
            found[0].ensure_ready().unwrap_err().validation_reason(),
            Some(refusal::DRIVE_PERMISSION_DENIED)
        );
    }
}
