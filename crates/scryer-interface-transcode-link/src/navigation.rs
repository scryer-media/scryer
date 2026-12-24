//! Direct requests of a drive, a disc's navigation data, the list of
//! titles MakeMKV finds on it and its menu's clips, live only for the owning
//! control stream.
//! Frames never become scratch pieces or enter the encoder queue.

use super::*;
use scryer_application::optical::OpticalMenuFetch;
use scryer_application::optical::early_menu::{self, FetchedMenu};
use scryer_application::optical::refusal::{DriveRequestError, PassReason};
use scryer_transcode_command::{PassKind, PassSpec};
use scryer_transcode_link::api::MAX_NAVIGATION_BYTES;
use scryer_transcode_link::checkin::DriveState;
use scryer_transcode_link::menu_clips::MAX_MENU_CLIPS_BYTES;
use scryer_transcode_link::messages::{DriveSource, PassReport};
use scryer_transcode_link::titles::TitleScan;
use tokio::sync::oneshot;

const RUN: u32 = 0;
type Answer<T> = Result<T, DriveRequestError>;
/// The navigation frame as it arrives, shared with the uploads writing it.
type NavigationBytes = Arc<Mutex<Vec<u8>>>;

/// What a direct request asks of the disc in a drive.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wanted {
    /// The navigation data, uploaded as one frame.
    Frame,
    /// The titles MakeMKV finds on the disc of this fingerprint, which the
    /// pass's report carries.
    Titles([u8; 32]),
    /// The menu's clips of the disc of this fingerprint, uploaded as one
    /// frame.
    MenuClips([u8; 32]),
}

impl Wanted {
    fn pass(self) -> PassKind {
        match self {
            Self::Frame => PassKind::DiscNavigation,
            Self::Titles(_) => PassKind::DiscTitleScan,
            Self::MenuClips(_) => PassKind::DiscMenuClips,
        }
    }

    /// The bytes the pass may upload.
    fn budget(self) -> u64 {
        match self {
            Self::Frame => MAX_NAVIGATION_BYTES,
            Self::Titles(_) => 0,
            Self::MenuClips(_) => MAX_MENU_CLIPS_BYTES,
        }
    }

    /// The disc the worker must find in the drive; `None` for the request
    /// that first tells which disc it is.
    fn fingerprint(self) -> Option<[u8; 32]> {
        match self {
            Self::Frame => None,
            Self::Titles(fingerprint) | Self::MenuClips(fingerprint) => Some(fingerprint),
        }
    }
}

/// Why the worker did not take the request.
pub(super) fn refused_request(reason: JobRefusal) -> DriveRequestError {
    match reason {
        JobRefusal::WorkerHoldsAnother => DriveRequestError::DriveBusy,
        JobRefusal::ResourceUnavailable => DriveRequestError::DriveNotFound,
        JobRefusal::SourceSizeOutOfRange | JobRefusal::Unknown => PassReason::ReadIncomplete.into(),
    }
}

/// Why a frame could not be taken: its bytes are wrong, or the check itself
/// failed.
pub(super) fn refused_frame(kind: ErrorKind) -> DriveRequestError {
    if kind == ErrorKind::UploadMismatch {
        DriveRequestError::UploadVerificationFailed
    } else {
        PassReason::ReadIncomplete.into()
    }
}

/// Whether a drive in this state can be read now.
pub(super) fn drive_ready(state: DriveState) -> Result<(), DriveRequestError> {
    match state {
        DriveState::Ready => Ok(()),
        DriveState::Reading => Err(DriveRequestError::DriveBusy),
        DriveState::PermissionDenied => Err(DriveRequestError::DrivePermissionDenied),
        DriveState::Empty => Err(PassReason::DiscRemoved.into()),
        DriveState::Loading
        | DriveState::Unavailable
        | DriveState::Faulted
        | DriveState::Unknown => Err(PassReason::DiscUnreadable.into()),
    }
}

/// The answer to a [`Wanted`] request.
enum Reply {
    Frame(Vec<u8>),
    Titles(TitleScan),
    /// The frame of the menu's files, or why the worker brought none.
    MenuClips(Result<FetchedMenu, OpticalMenuFetch>),
}

pub(super) struct Navigation {
    worker: String,
    drive: String,
    connection: ConnectionId,
    bytes: NavigationBytes,
    committed: Option<Vec<u8>>,
    wanted: Wanted,
    answer: Option<oneshot::Sender<Answer<Reply>>>,
}

// Reserve the cancellation slot before either push, including for the
// case where the caller drops its future while the queue is full.
struct Request<'a> {
    jobs: &'a LinkJobs,
    worker: &'a str,
    job: &'a str,
    cancel: Option<mpsc::OwnedPermit<Push>>,
}

impl Drop for Request<'_> {
    fn drop(&mut self) {
        let mut inner = self.jobs.lock();
        self.jobs.leases.end(self.worker, self.job);
        if let Some(permit) = self.cancel.take() {
            permit.send(Push::Cancel {
                job: self.job.to_owned(),
            });
        }
        let ended = inner.navigation.remove(self.job);
        // The registry's lock is taken before this one, never under it.
        drop(inner);
        if let Some(nav) = ended {
            self.jobs
                .registry
                .drive_job_ended(self.worker, &nav.drive, self.job);
        }
        self.jobs.refusals.job_ended(self.worker, self.job);
    }
}

pub(super) fn write_block(
    bytes: &Mutex<Vec<u8>>,
    limit: u64,
    offset: u64,
    data: Bytes,
    crc: Option<u64>,
) -> Result<(), LinkError> {
    let end = offset
        .checked_add(data.len() as u64)
        .filter(|end| *end <= limit)
        .ok_or_else(|| LinkError::new(ErrorKind::UploadQuota, "navigation frame too large"))?
        as usize;
    if crc != Some(crc64(&data)) {
        return Err(LinkError::new(
            ErrorKind::UploadMismatch,
            "invalid navigation block CRC64-NVMe",
        ));
    }
    let mut bytes = bytes.lock().unwrap_or_else(|e| e.into_inner());
    if end > bytes.len() {
        bytes.resize(end, 0);
    }
    bytes[offset as usize..end].copy_from_slice(&data);
    Ok(())
}

fn pass_spec(wanted: Wanted) -> PassSpec {
    PassSpec {
        kind: wanted.pass(),
        source: None,
        video: None,
        tracks: vec![],
        attachments: false,
        covers: false,
        threads: None,
        audio_arguments: vec![],
        length_us: None,
        compare: None,
        disc_read: None,
        stills: None,
        preview_clip: None,
        menu_text: None,
        title_read: None,
    }
}

impl LinkJobs {
    pub async fn optical_navigation(
        &self,
        worker: &str,
        job: &str,
        drive_id: &str,
        generation: u64,
    ) -> Answer<Vec<u8>> {
        match self
            .ask_drive(worker, job, drive_id, generation, Wanted::Frame)
            .await?
        {
            Reply::Frame(frame) => Ok(frame),
            Reply::Titles(_) | Reply::MenuClips(_) => Err(PassReason::ReadIncomplete.into()),
        }
    }

    /// The titles MakeMKV finds on the disc in a drive, for reading some of
    /// them alone. Refused when the worker cannot read titles.
    pub async fn optical_title_scan(
        &self,
        worker: &str,
        job: &str,
        drive_id: &str,
        generation: u64,
        fingerprint: [u8; 32],
    ) -> Answer<TitleScan> {
        match self
            .ask_drive(
                worker,
                job,
                drive_id,
                generation,
                Wanted::Titles(fingerprint),
            )
            .await?
        {
            Reply::Titles(scan) => Ok(scan),
            Reply::Frame(_) | Reply::MenuClips(_) => Err(PassReason::ReadIncomplete.into()),
        }
    }

    /// The frame of the menu's clips of the disc in a drive, or why there is
    /// none. Dropping the future has the worker stop and free the drive.
    pub async fn optical_menu_clips(
        &self,
        worker: &str,
        job: &str,
        drive_id: &str,
        generation: u64,
        fingerprint: [u8; 32],
    ) -> Result<FetchedMenu, OpticalMenuFetch> {
        let wanted = Wanted::MenuClips(fingerprint);
        match self
            .ask_drive(worker, job, drive_id, generation, wanted)
            .await
        {
            Ok(Reply::MenuClips(clips)) => clips,
            Ok(Reply::Frame(_) | Reply::Titles(_)) => Err(OpticalMenuFetch::Failed),
            Err(error) => Err(early_menu::refused_fetch(error)),
        }
    }

    async fn ask_drive(
        &self,
        worker: &str,
        job: &str,
        drive_id: &str,
        generation: u64,
        wanted: Wanted,
    ) -> Answer<Reply> {
        let (answer, waiting) = oneshot::channel();
        let (control, cancel) = self
            .registry
            .with_optical_control(worker, |conn| {
                let inventory = conn
                    .worker
                    .optical
                    .as_ref()
                    .filter(|_| !conn.worker.off)
                    .ok_or(DriveRequestError::DriveNotFound)?;
                let drive = inventory
                    .drives
                    .iter()
                    .find(|drive| drive.id == drive_id)
                    .ok_or(DriveRequestError::DriveNotFound)?;
                if drive.generation != generation {
                    return Err(PassReason::DiscChanged.into());
                }
                if drive.state == DriveState::Ready && conn.releasing(drive_id) {
                    return Err(DriveRequestError::DriveBusy);
                }
                drive_ready(drive.state)?;
                let cancel = conn
                    .control
                    .clone()
                    .try_reserve_owned()
                    .map_err(|_| DriveRequestError::Pass(PassReason::WorkerDisconnected))?;
                let slots = conn
                    .control
                    .try_reserve_many(2)
                    .map_err(|_| DriveRequestError::Pass(PassReason::WorkerDisconnected))?;
                let mut inner = self.lock();
                if inner.jobs.contains_key(job)
                    || inner.navigation.contains_key(job)
                    || inner
                        .navigation
                        .values()
                        .any(|nav| nav.worker == worker && nav.drive == drive_id)
                {
                    return Err(DriveRequestError::DriveBusy);
                }
                self.leases.grant(
                    worker,
                    JobGrant {
                        job: job.to_owned(),
                        handle: String::new(),
                        size: 0,
                        output_budget: wanted.budget(),
                    },
                );
                let spec = pass_spec(wanted);
                let refused = match wanted {
                    Wanted::Frame => (!self.leases.allow_navigation(worker, job, RUN, inventory))
                        .then_some(DriveRequestError::DriveNotFound),
                    Wanted::Titles(_) => (!self
                        .leases
                        .allow_title_pass(worker, job, RUN, &spec, inventory))
                    .then_some(DriveRequestError::TitlesModeUnavailable),
                    Wanted::MenuClips(_) => (!self
                        .leases
                        .allow_menu_clips(worker, job, RUN, &spec, inventory))
                    .then_some(PassReason::ReaderUnavailable.into()),
                };
                if let Some(refused) = refused {
                    self.leases.end(worker, job);
                    return Err(refused);
                }
                inner.navigation.insert(
                    job.to_owned(),
                    Navigation {
                        worker: worker.to_owned(),
                        drive: drive_id.to_owned(),
                        connection: conn.id,
                        bytes: Arc::default(),
                        committed: None,
                        wanted,
                        answer: Some(answer),
                    },
                );
                let grant = Push::Job {
                    job: job.to_owned(),
                    handle: String::new(),
                    size: 0,
                    prefetch: vec![],
                    slice_units: None,
                    resource: Some(format!("drive:{drive_id}")),
                    drive: Some(DriveSource {
                        drive: drive_id.to_owned(),
                        generation,
                        fingerprint: wanted.fingerprint(),
                    }),
                    kept: None,
                    title: None,
                };
                let pass = Push::Pass {
                    job: job.to_owned(),
                    run: RUN,
                    spec: Box::new(spec),
                    keep_from: None,
                    mapped: None,
                    resume: None,
                    title: None,
                };
                for (slot, push) in slots.zip([grant, pass]) {
                    slot.send(push);
                }
                Ok((conn.control.clone(), cancel))
            })
            .ok_or(DriveRequestError::Pass(PassReason::WorkerDisconnected))??;
        let mut request = Request {
            jobs: self,
            worker,
            job,
            cancel: Some(cancel),
        };
        // The caller bounds the whole pass; dropping this future cancels it.
        let answer = tokio::select! {
            reply = waiting => reply.unwrap_or(Err(PassReason::WorkerDisconnected.into())),
            _ = control.closed() => Err(PassReason::WorkerDisconnected.into()),
        };
        // The worker lets go of the job by itself only when its pass was
        // done. After any other end it holds the drive until it is told.
        if matches!(&answer, Ok(reply) if !matches!(reply, Reply::MenuClips(Err(_)))) {
            request.cancel = None;
        }
        answer
    }

    pub(super) fn disconnect_worker_navigation(&self, worker: &str) {
        for nav in self
            .lock()
            .navigation
            .values_mut()
            .filter(|nav| nav.worker == worker)
        {
            nav.answer.take();
        }
    }

    pub fn disconnect_navigation(&self, id: ConnectionId) {
        for (job, nav) in &mut self.lock().navigation {
            if nav.connection == id {
                self.leases.end(&nav.worker, job);
                nav.answer.take();
            }
        }
    }

    pub fn wrong_navigation_connection(&self, id: ConnectionId, job: &str) -> bool {
        self.lock()
            .navigation
            .get(job)
            .is_some_and(|nav| nav.connection != id)
    }

    pub fn refuse_navigation(&self, id: ConnectionId, job: &str, reason: JobRefusal) -> bool {
        if let Some(nav) = self.lock().navigation.get_mut(job) {
            if nav.connection == id
                && let Some(answer) = nav.answer.take()
            {
                let _ = answer.send(Err(refused_request(reason)));
            }
            return true;
        }
        // A late refusal after timeout must not trigger encoder reconciliation.
        scryer_application::optical::is_navigation_job(job)
    }

    pub(super) fn navigation_bytes(
        &self,
        worker: &str,
        job: &str,
    ) -> Result<(NavigationBytes, u64), LinkError> {
        self.lock()
            .navigation
            .get(job)
            .filter(|nav| nav.worker == worker && nav.answer.is_some())
            .map(|nav| (nav.bytes.clone(), nav.wanted.budget()))
            .ok_or_else(unknown)
    }

    pub(super) async fn finish_navigation(
        &self,
        worker: &str,
        upload: &UploadLease,
        finish: UploadFinish,
    ) -> Result<u64, LinkError> {
        let (bytes, _) = self.navigation_bytes(worker, upload.job())?;
        let sealed = match self.leases.seal(upload, &finish) {
            Ok(sealed) => sealed,
            Err(error) if error.kind() == ErrorKind::UploadCommitted => return Ok(KEEP_FROM),
            Err(error) => return Err(error),
        };
        let frame = self
            .blocking(move || {
                let bytes = std::mem::take(&mut *bytes.lock().unwrap_or_else(|e| e.into_inner()));
                if bytes.len() as u64 != finish.size || crc64(&bytes) != finish.crc {
                    return Err(LinkError::new(
                        ErrorKind::UploadMismatch,
                        "invalid navigation frame CRC64-NVMe",
                    ));
                }
                Ok(bytes)
            })
            .await;
        let mut inner = self.lock();
        let nav = inner.navigation.get_mut(upload.job()).ok_or_else(unknown)?;
        match frame {
            // Nothing but a move in memory, so the runtime does not wait.
            Ok(frame) => match self.leases.commit(sealed, || {
                nav.committed = Some(frame);
                Ok(KEEP_FROM)
            })? {
                Commit::Stands(keep_from) => Ok(keep_from),
                Commit::LeaseEnded(_) => {
                    nav.committed = None;
                    Err(unknown())
                }
            },
            Err(error) => {
                if let Some(answer) = nav.answer.take() {
                    let _ = answer.send(Err(refused_frame(error.kind())));
                }
                Err(error)
            }
        }
    }

    pub(super) fn navigation_report(&self, worker: &str, job: &str, report: &PassReport) -> bool {
        // Its caller may give the drive its next job once it has the answer.
        let drive = self
            .lock()
            .navigation
            .get(job)
            .filter(|nav| nav.worker == worker)
            .map(|nav| nav.drive.clone());
        if let Some(drive) = drive {
            self.registry.drive_job_ended(worker, &drive, job);
        }
        let mut inner = self.lock();
        let Some(nav) = inner.navigation.get_mut(job) else {
            // A caller may drop between checking the lease and receiving a report.
            return scryer_application::optical::is_navigation_job(job);
        };
        if nav.worker == worker
            && let Some(answer) = nav.answer.take()
        {
            let result = match PassReason::of(report.end) {
                Some(reason) => match (&nav.wanted, &report.menu_clips) {
                    (Wanted::MenuClips(_), Some(fault)) => {
                        Ok(Reply::MenuClips(Err(early_menu::faulted_fetch(fault))))
                    }
                    _ => Err(reason.into()),
                },
                None => match nav.wanted {
                    Wanted::Frame => nav.committed.take().map(Reply::Frame),
                    Wanted::Titles(_) => report
                        .title_scan
                        .clone()
                        .filter(|scan| scan.validate().is_ok())
                        .map(Reply::Titles),
                    Wanted::MenuClips(_) => nav.committed.take().map(|frame| {
                        Reply::MenuClips(Ok(FetchedMenu {
                            frame,
                            java_left_out: report
                                .menu_clips
                                .as_ref()
                                .map(early_menu::faulted_fetch),
                        }))
                    }),
                }
                .ok_or(PassReason::ReadIncomplete.into()),
            };
            let _ = answer.send(result);
        }
        true
    }
}
