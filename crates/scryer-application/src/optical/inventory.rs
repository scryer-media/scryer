//! Live drive facts belong to the connection that reported them.
use super::refusal;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};
use chrono::{DateTime, Utc};
use scryer_domain::{
    OpticalDiscKind, OpticalDriveDisc, OpticalDriveImport, OpticalImportState,
    OpticalOpenImportDisc,
};
use scryer_transcode_link::checkin::{
    DiscFormat, DiscKind, Drive, DriveState, OPTICAL_CONTRACT, Optical,
};
use std::collections::{HashMap, HashSet};

/// A checked-in worker can have reading turned off, lack the protocol,
/// or report a list of drives, including an empty list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalWorker {
    pub worker_id: String,
    pub name: String,
    pub off: bool,
    pub optical: Option<Optical>,
    /// When the worker's process started, by what it said of how long it
    /// runs. Its drives' generations count from then. `None` until it says.
    pub started_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalDrive {
    pub id: String,
    pub worker_id: String,
    pub worker_name: String,
    /// When the worker's process started; see [`OpticalWorker`].
    pub worker_started_at: Option<DateTime<Utc>>,
    pub drive: Drive,
}

/// What is on the disc in `drive`; `None` when its worker does not say, as
/// before it looked and as one that never does.
pub fn disc_kind(drive: &Drive) -> Option<OpticalDiscKind> {
    drive.disc_kind.as_ref().map(|kind| match kind {
        DiscKind::DvdVideo => OpticalDiscKind::DvdVideo,
        DiscKind::BlurayVideo => OpticalDiscKind::BlurayVideo,
        DiscKind::UhdBlurayVideo => OpticalDiscKind::UhdBlurayVideo,
        DiscKind::AudioCd => OpticalDiscKind::AudioCd,
        DiscKind::Other => OpticalDiscKind::Other,
        DiscKind::Unknown(_) => OpticalDiscKind::Unknown,
    })
}

/// Whether the disc in `drive` is a film or series disc rather than, say, an
/// audio CD. The one place that decides it: by the disc's kind, and only
/// where its worker does not say it by the formats read there.
fn is_video_disc(drive: &Drive) -> bool {
    if let Some(kind) = disc_kind(drive) {
        return match kind {
            OpticalDiscKind::DvdVideo
            | OpticalDiscKind::BlurayVideo
            | OpticalDiscKind::UhdBlurayVideo => true,
            OpticalDiscKind::AudioCd | OpticalDiscKind::Other | OpticalDiscKind::Unknown => false,
        };
    }
    drive.formats.iter().any(|format| match format {
        DiscFormat::BluRay | DiscFormat::Uhd | DiscFormat::Dvd => true,
        DiscFormat::Unknown => false,
    })
}

/// The refusal for a drive that cannot scan its disc now.
pub(super) fn cannot_scan(reason: refusal::OpticalReason) -> AppError {
    AppError::validation_refused(reason, "The drive cannot scan its disc now.")
}

impl OpticalDrive {
    /// The disc in the drive as imports name it; `None` when there is none
    /// or it cannot be told from one an earlier process of the worker saw.
    fn disc(&self) -> Option<OpticalDriveDisc> {
        match self.drive.state {
            DriveState::Ready | DriveState::Reading => {}
            _ => return None,
        }
        // The store counts with a signed number.
        i64::try_from(self.drive.generation).ok()?;
        Some(OpticalDriveDisc {
            worker_id: self.worker_id.clone(),
            drive_id: self.drive.id.clone(),
            generation: self.drive.generation,
            since: self.worker_started_at?,
        })
    }

    fn has(&self, import: &OpticalDriveImport) -> bool {
        import.worker_id == self.worker_id
            && import.drive_id == self.drive.id
            && import.generation == self.drive.generation
    }

    pub fn ensure_ready(&self) -> AppResult<()> {
        let (code, message) = match self.drive.state {
            DriveState::Ready => return Ok(()),
            DriveState::Reading => (refusal::OpticalReason::DriveBusy, "The drive is busy."),
            DriveState::PermissionDenied => (
                refusal::OpticalReason::DrivePermissionDenied,
                "The worker needs access to the optical drive.",
            ),
            DriveState::Empty => (refusal::OpticalReason::DiscRemoved, "The drive is empty."),
            _ => (
                refusal::OpticalReason::DiscUnreadable,
                "The disc is not ready to read.",
            ),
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
                worker_started_at: worker.started_at,
                drive,
            });
        }
    }
    result.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    result
}

/// The finished import of each of `drives` that has one and no open one.
fn finished_in(
    drives: &[OpticalDrive],
    imports: Vec<OpticalDriveImport>,
) -> HashMap<String, String> {
    drives
        .iter()
        .filter_map(|drive| {
            let mut finished = None;
            for import in imports.iter().filter(|import| drive.has(import)) {
                match import.state {
                    OpticalImportState::Open => return None,
                    OpticalImportState::Completed => finished = Some(import.id.clone()),
                    OpticalImportState::Cancelled
                    | OpticalImportState::Expired
                    | OpticalImportState::Failed => {}
                }
            }
            Some((drive.id.clone(), finished?))
        })
        .collect()
}

/// How many of `drives` hold a disc nobody imports or has imported: neither
/// one of `imports`, which are of the discs as they were put in this time,
/// nor one of `open`, the open imports on the drives, is of it.
fn waiting_among(
    drives: &[OpticalDrive],
    imports: &[OpticalDriveImport],
    open: &[OpticalOpenImportDisc],
) -> usize {
    let known: HashSet<(&str, &str, u64)> = imports
        .iter()
        .map(|import| {
            (
                import.worker_id.as_str(),
                import.drive_id.as_str(),
                import.generation,
            )
        })
        .collect();
    let mut open_on: HashMap<(&str, &str), Vec<&OpticalOpenImportDisc>> = HashMap::new();
    for import in open {
        open_on
            .entry((import.worker_id.as_str(), import.drive_id.as_str()))
            .or_default()
            .push(import);
    }
    drives
        .iter()
        .filter(|drive| {
            let (worker, tray) = (drive.worker_id.as_str(), drive.drive.id.as_str());
            !known.contains(&(worker, tray, drive.drive.generation))
                && !open_on.get(&(worker, tray)).is_some_and(|open| {
                    open.iter()
                        .any(|import| import.is_of_disc(drive.drive.label.as_deref()))
                })
        })
        .count()
}

impl AppUseCase {
    pub async fn optical_drives(&self, actor: &User) -> AppResult<Vec<OpticalDrive>> {
        self.require_any_library_permission(
            actor,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        self.offered_drives(self.reported_drives()).await
    }

    /// The drives the connected workers report, in memory.
    fn reported_drives(&self) -> Vec<OpticalDrive> {
        drives(
            self.services
                .config
                .transcode_worker_connections
                .optical_workers(),
        )
    }

    /// Those of `drives` whose discs Scryer imports: none while optical
    /// imports are off, and none of a worker it reads no disc on.
    async fn offered_drives(&self, mut drives: Vec<OpticalDrive>) -> AppResult<Vec<OpticalDrive>> {
        if !self.optical_enabled().await? {
            return Ok(Vec::new());
        }
        let disabled = self.optical_disabled_workers().await?;
        drives.retain(|drive| !disabled.contains(&drive.worker_id));
        Ok(drives)
    }

    /// The open and finished imports of the discs now in `drives`: one
    /// query, and none without a disc that can be told apart.
    async fn imports_of_discs_in(
        &self,
        drives: &[OpticalDrive],
    ) -> AppResult<Vec<OpticalDriveImport>> {
        let discs: Vec<OpticalDriveDisc> = drives.iter().filter_map(OpticalDrive::disc).collect();
        if discs.is_empty() {
            return Ok(Vec::new());
        }
        self.services
            .workflow
            .imports
            .optical_imports_in_drives(&discs)
            .await
    }

    #[cfg(feature = "runtime-media-analysis")]
    /// The open import of the disc now in `drive`, if it has one.
    pub(super) async fn open_import_of_disc_in(
        &self,
        drive: &OpticalDrive,
    ) -> AppResult<Option<String>> {
        Ok(self
            .imports_of_discs_in(std::slice::from_ref(drive))
            .await?
            .into_iter()
            .find(|import| import.state == OpticalImportState::Open)
            .map(|import| import.id))
    }

    /// The finished import of the disc now in each of `drives`, by drive,
    /// for those with one and no open import. The caller was given `drives`
    /// already.
    pub async fn finished_optical_imports(
        &self,
        drives: &[OpticalDrive],
    ) -> AppResult<HashMap<String, String>> {
        Ok(finished_in(drives, self.imports_of_discs_in(drives).await?))
    }

    /// How many drives hold a film or series disc, ready to read, that has
    /// no open and no finished import. A disc put back in while its import
    /// is open still has it: [`OpticalOpenImportDisc::is_of_disc`] decides,
    /// as it does where the discs are listed. 0 while optical imports or
    /// transcoding are off. Reads nothing when no drive holds one.
    pub(crate) async fn optical_discs_waiting(&self) -> AppResult<i64> {
        let mut waiting = self.reported_drives();
        waiting
            .retain(|drive| drive.drive.state == DriveState::Ready && is_video_disc(&drive.drive));
        if waiting.is_empty() || !self.transcoding_turned_on().await? {
            return Ok(0);
        }
        let waiting = self.offered_drives(waiting).await?;
        if waiting.is_empty() {
            return Ok(0);
        }
        let on: Vec<(String, String)> = waiting
            .iter()
            .map(|drive| (drive.worker_id.clone(), drive.drive.id.clone()))
            .collect();
        let imports = self.imports_of_discs_in(&waiting).await?;
        let open = self
            .services
            .workflow
            .imports
            .open_optical_imports_on_drives(&on)
            .await?;
        let count = waiting_among(&waiting, &imports, &open);
        Ok(i64::try_from(count).unwrap_or(i64::MAX))
    }

    /// The generation of the disc in the drive, when it can be scanned now;
    /// else the drive's reason why not.
    pub(super) fn optical_drive_to_scan(&self, worker_id: &str, drive_id: &str) -> AppResult<u64> {
        let reason = match self.optical_drive_now(worker_id, drive_id) {
            Some((generation, DriveState::Ready)) => return Ok(generation),
            Some((_, DriveState::Reading | DriveState::Loading)) => {
                refusal::OpticalReason::DriveBusy
            }
            Some((_, DriveState::PermissionDenied)) => {
                refusal::OpticalReason::DrivePermissionDenied
            }
            Some((_, DriveState::Empty)) => refusal::OpticalReason::DiscRemoved,
            Some((_, DriveState::Unavailable | DriveState::Faulted | DriveState::Unknown)) => {
                refusal::OpticalReason::DiscUnreadable
            }
            None => refusal::OpticalReason::WorkerDisconnected,
        };
        Err(cannot_scan(reason))
    }

    /// The refusal for a drive id no listed drive has: `OPTICAL_DISABLED`
    /// while optical imports are off, `OPTICAL_WORKER_DISABLED` when it
    /// names a drive of a worker Scryer reads no disc on, else
    /// `OPTICAL_DRIVE_NOT_FOUND`.
    pub(crate) async fn unlisted_drive_refusal(&self, drive_id: &str) -> AppResult<AppError> {
        if !self.optical_enabled().await? {
            return Ok(AppError::validation_refused(
                refusal::OpticalReason::Disabled,
                "Optical imports are disabled.",
            ));
        }
        // A drive's own id has no colon, so the worker's id is all before
        // the last one.
        if let Some((worker_id, _)) = drive_id.rsplit_once(':')
            && !self.optical_worker_enabled(worker_id).await?
        {
            return Ok(super::settings::worker_disabled(worker_id));
        }
        Ok(AppError::validation_refused_with_facts(
            refusal::OpticalReason::DriveNotFound,
            "No connected worker offers this drive.",
            vec![RefusalFact::new("driveId", drive_id)],
        ))
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    #[test]
    fn ids_are_worker_scoped_and_require_the_live_contract() {
        let worker = |id: &str, off, contract| OpticalWorker {
            worker_id: id.into(),
            name: id.into(),
            off,
            started_at: None,
            optical: Some(Optical {
                menu_clips: false,
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract,
                readers: vec![],
                drives: vec![Drive {
                    id: "drive".into(),
                    generation: 3,
                    label: None,
                    formats: vec![],
                    disc_kind: None,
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
            Some(refusal::OpticalReason::DrivePermissionDenied.code())
        );
    }

    fn drive(id: &str, state: DriveState, generation: u64) -> OpticalDrive {
        OpticalDrive {
            id: format!("worker:{id}"),
            worker_id: "worker".into(),
            worker_name: "worker".into(),
            worker_started_at: Some(Utc::now()),
            drive: Drive {
                id: id.into(),
                generation,
                label: None,
                formats: vec![DiscFormat::Dvd],
                disc_kind: None,
                state,
            },
        }
    }

    #[test]
    fn a_disc_is_told_apart_only_since_its_worker_started() {
        let ready = drive("tray", DriveState::Ready, 3);
        assert_eq!(ready.disc().expect("a disc").generation, 3);
        assert!(drive("tray", DriveState::Reading, 3).disc().is_some());
        assert!(drive("tray", DriveState::Empty, 3).disc().is_none());
        let unsaid = OpticalDrive {
            worker_started_at: None,
            ..ready
        };
        assert!(unsaid.disc().is_none());
    }

    #[test]
    fn only_a_drive_that_reads_video_discs_holds_one() {
        let mut drive = drive("tray", DriveState::Ready, 1).drive;
        for (formats, video) in [
            (vec![DiscFormat::Dvd], true),
            (vec![DiscFormat::Unknown, DiscFormat::BluRay], true),
            (vec![DiscFormat::Uhd], true),
            (vec![DiscFormat::Unknown], false),
            (vec![], false),
        ] {
            drive.formats = formats;
            assert_eq!(is_video_disc(&drive), video, "{:?}", drive.formats);
        }
    }

    #[test]
    fn a_disc_of_a_known_kind_is_told_by_it_and_not_by_its_drive() {
        let mut drive = drive("tray", DriveState::Ready, 1).drive;
        for (kind, video) in [
            (DiscKind::DvdVideo, true),
            (DiscKind::BlurayVideo, true),
            (DiscKind::UhdBlurayVideo, true),
            (DiscKind::AudioCd, false),
            (DiscKind::Other, false),
            (DiscKind::Unknown("DISC_KIND_LATER".into()), false),
        ] {
            // A drive that reads DVDs plays CDs too.
            drive.formats = vec![DiscFormat::Dvd];
            drive.disc_kind = Some(kind.clone());
            assert_eq!(is_video_disc(&drive), video, "{kind:?}");
            // What another drive reads says nothing against the disc.
            drive.formats = vec![];
            assert_eq!(is_video_disc(&drive), video, "{kind:?}");
        }
        let kinds: HashSet<_> = DiscKind::ALL
            .iter()
            .map(|kind| {
                drive.disc_kind = Some(kind.clone());
                disc_kind(&drive).map(OpticalDiscKind::as_str)
            })
            .collect();
        assert_eq!(kinds.len(), DiscKind::ALL.len());
    }

    #[test]
    fn a_disc_is_finished_only_without_an_open_import_of_it() {
        let import = |id: &str, tray: &str, generation, state| OpticalDriveImport {
            id: id.into(),
            worker_id: "worker".into(),
            drive_id: tray.into(),
            generation,
            state,
            read_phase: scryer_domain::OpticalReadPhase::None,
            title_scan: scryer_domain::OpticalTitleScan::None,
        };
        let drives = [
            drive("a", DriveState::Ready, 1),
            drive("b", DriveState::Ready, 1),
            drive("c", DriveState::Ready, 2),
        ];
        let found = finished_in(
            &drives,
            vec![
                import("done", "a", 1, OpticalImportState::Completed),
                import("earlier", "b", 1, OpticalImportState::Completed),
                import("again", "b", 1, OpticalImportState::Open),
                import("another-disc", "c", 1, OpticalImportState::Completed),
            ],
        );
        assert_eq!(
            found,
            HashMap::from([("worker:a".to_owned(), "done".to_owned())])
        );
    }
    #[test]
    fn a_disc_put_back_in_during_its_open_import_is_not_waiting() {
        // The disc the import was made of went in as the first.
        let mut again = drive("tray", DriveState::Ready, 2);
        again.drive.label = Some("SAMPLE_DISC".into());
        let import = |tray: &str, read_phase, label: Option<&str>| OpticalOpenImportDisc {
            worker_id: "worker".into(),
            drive_id: tray.into(),
            read_phase,
            disc_label: label.map(str::to_owned),
        };
        let ready = scryer_domain::OpticalReadPhase::Ready;
        let queued = scryer_domain::OpticalReadPhase::Queued;
        let waiting =
            |open: &[OpticalOpenImportDisc]| waiting_among(std::slice::from_ref(&again), &[], open);
        assert_eq!(waiting(&[]), 1);
        assert_eq!(waiting(&[import("tray", ready, Some("SAMPLE_DISC"))]), 0);
        assert_eq!(waiting(&[import("tray", ready, Some("ANOTHER_DISC"))]), 1);
        assert_eq!(waiting(&[import("tray", queued, Some("ANOTHER_DISC"))]), 0);
        assert_eq!(waiting(&[import("other", ready, Some("SAMPLE_DISC"))]), 1);
        // One of several on the drive is enough.
        assert_eq!(
            waiting(&[
                import("tray", ready, Some("ANOTHER_DISC")),
                import("tray", ready, Some("SAMPLE_DISC")),
            ]),
            0
        );
        // A finished import counts for the disc as it was put in then.
        let finished = |generation| OpticalDriveImport {
            id: "done".into(),
            worker_id: "worker".into(),
            drive_id: "tray".into(),
            generation,
            state: OpticalImportState::Completed,
            read_phase: ready,
            title_scan: scryer_domain::OpticalTitleScan::None,
        };
        for (generation, count) in [(1, 1), (2, 0)] {
            let found = waiting_among(std::slice::from_ref(&again), &[finished(generation)], &[]);
            assert_eq!(found, count, "{generation}");
        }
    }
}
