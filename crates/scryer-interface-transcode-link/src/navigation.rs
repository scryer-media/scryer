//! Direct requests of a drive, a disc's navigation data, the list of
//! titles MakeMKV finds on it, its menu and early previews of its titles, live
//! only for the owning control stream.
//! Frames never become scratch pieces or enter the encoder queue.

use super::*;
use scryer_application::optical::early_menu::{self, FetchedMenu, MenuAnswer, MenuFetchEnd};
use scryer_application::optical::early_previews::reported_end;
use scryer_application::optical::refusal::{DriveRequestError, FailedNavigation, PassReason};
use scryer_application::optical::{
    OpticalMenuFetch, OpticalReadCause, OpticalReadCauseKind, read_cause, with_navigation_fault,
};
use scryer_transcode_command::{PassKind, PassSpec};
use scryer_transcode_link::accept::output_budget;
use scryer_transcode_link::api::MAX_NAVIGATION_BYTES;
use scryer_transcode_link::checkin::{DriveState, Optical};
use scryer_transcode_link::early_previews::{self, EarlyPreview, MAX_FRAME_BYTES};
use scryer_transcode_link::menu_pages::{DiscLanguage, MAX_MENU_PAGES_BYTES, MenuPagesState};
use scryer_transcode_link::messages::{DriveSource, PassReport};
use scryer_transcode_link::navigation_fault::IoFaultKind;
use scryer_transcode_link::titles::TitleScan;
use tokio::sync::oneshot;

const RUN: u32 = 0;
type Answer<T> = Result<T, DriveRequestError>;
/// A frame as it arrives, shared with the uploads writing it.
type NavigationBytes = Arc<Mutex<Vec<u8>>>;

/// What a direct request asks of the disc in a drive.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wanted {
    /// The navigation data, uploaded as one frame.
    Frame,
    /// The titles MakeMKV finds on the disc of this fingerprint, which the
    /// pass's report carries.
    Titles([u8; 32]),
    /// The menu of the disc of this fingerprint, its finished pages uploaded
    /// as one frame, in this language where the menu has it; then, where the
    /// last is set, early previews of its titles, each a frame of its own.
    Menu([u8; 32], Option<DiscLanguage>, bool),
}

impl Wanted {
    fn pass(self) -> PassKind {
        match self {
            Self::Frame => PassKind::DiscNavigation,
            Self::Titles(_) => PassKind::DiscTitleScan,
            Self::Menu(..) => PassKind::DiscMenuClips,
        }
    }

    /// The bytes the pass may upload from a worker with this inventory.
    fn budget(self, inventory: &Optical) -> u64 {
        match self {
            Self::Frame => MAX_NAVIGATION_BYTES,
            Self::Titles(_) => 0,
            Self::Menu(..) => output_budget(inventory),
        }
    }

    /// The disc the worker must find in the drive; `None` for the request
    /// that first tells which disc it is.
    fn fingerprint(self) -> Option<[u8; 32]> {
        match self {
            Self::Frame => None,
            Self::Titles(fingerprint) | Self::Menu(fingerprint, ..) => Some(fingerprint),
        }
    }
}

/// Why the worker did not take the request.
pub(super) fn refused_request(reason: JobRefusal) -> DriveRequestError {
    match reason {
        JobRefusal::WorkerHoldsAnother => DriveRequestError::DriveBusy,
        JobRefusal::ResourceUnavailable => DriveRequestError::DriveNotFound,
        JobRefusal::FfmpegBuild => PassReason::WorkerFfmpegUnsupported.into(),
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

/// Why a pass for the navigation data that ended as `ended` brought none: a
/// drive that keeps back what the disc's copy protection covers is told apart
/// from a disc that does not read.
fn failed_navigation(ended: PassReason, report: &PassReport) -> DriveRequestError {
    let protected = report
        .navigation_fault
        .as_ref()
        .and_then(|fault| fault.io)
        .is_some_and(|io| io.kind == IoFaultKind::CopyProtected);
    if protected && ended == PassReason::DiscUnreadable {
        DriveRequestError::DiscCopyProtected
    } else {
        ended.into()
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
    Frame(Bytes),
    /// The pass for the navigation data ended without it, and what the worker
    /// said of it.
    Failed {
        error: DriveRequestError,
        report: Box<OpticalReadReport>,
    },
    Titles(TitleScan),
    /// What the worker brought of the menu, or why it brought nothing, how
    /// its early previews ended, and whether its pass was done.
    Menu {
        answer: MenuAnswer,
        done: bool,
    },
}

impl Reply {
    /// Whether the worker's pass was done.
    fn done(&self) -> bool {
        match self {
            Self::Frame(_) | Self::Titles(_) => true,
            Self::Failed { .. } => false,
            Self::Menu { done, .. } => *done,
        }
    }
}

/// One frame a worker uploads as it arrives. It grows with what comes, up to
/// the most its target may hold.
#[derive(Default)]
pub(super) struct Arriving {
    bytes: NavigationBytes,
    committed: Option<Bytes>,
}

pub(super) struct Navigation {
    worker: String,
    drive: String,
    connection: ConnectionId,
    /// The navigation frame, or the frame of the menu's pages.
    frame: Arriving,
    /// The early previews on their way, by their index; each goes when it
    /// came. Its lease bounds what a worker may have here.
    stills: HashMap<u32, Arriving>,
    wanted: Wanted,
    answer: Option<oneshot::Sender<Answer<Reply>>>,
}

/// The most the frame of an upload to `target` may hold; `None` for a target
/// whose uploads are files.
fn frame_limit(target: Target) -> Option<u64> {
    match target {
        Target::Navigation { .. } => Some(MAX_NAVIGATION_BYTES),
        Target::MenuPages { .. } => Some(MAX_MENU_PAGES_BYTES),
        Target::EarlyPreview { .. } => Some(MAX_FRAME_BYTES),
        Target::Video { .. }
        | Target::Side { .. }
        | Target::CompareSource { .. }
        | Target::CompareEncode { .. }
        | Target::Disc { .. }
        | Target::Title { .. }
        | Target::Still { .. }
        | Target::Clip { .. } => None,
    }
}

/// Whether an upload to `target` is a frame kept in memory until its pass
/// ends, never a piece: a direct request's, or a disc read's menu.
pub(crate) fn takes(target: Target) -> bool {
    frame_limit(target).is_some()
}

/// What a pass that ended as `report` says brought of the disc's menu, with
/// the frame it uploaded; `None` when nothing is said of a menu, or it says
/// that all of it came and nothing did.
pub(super) fn brought_menu(report: &PassReport, frame: Option<Bytes>) -> Option<FetchedMenu> {
    let state = report.menu_pages.clone();
    match (&state, &frame) {
        (None | Some(MenuPagesState::Complete), None) => None,
        (
            Some(
                MenuPagesState::Partial(_) | MenuPagesState::Failed(_) | MenuPagesState::Unknown(_),
            ),
            None,
        )
        | (_, Some(_)) => Some(FetchedMenu {
            cause: failed_pages_cause(report).map(Box::new),
            state,
            pages: frame,
        }),
    }
}

/// Why the menu's pages failed, where the report says it of them: a fault
/// that comes with no cause of the pass itself.
fn failed_pages_cause(report: &PassReport) -> Option<OpticalReadCause> {
    let failed = matches!(report.menu_pages, Some(MenuPagesState::Failed(_)));
    let fault = report.navigation_fault.as_ref();
    let fault = fault.filter(|_| failed && report.read_cause.is_none())?;
    with_navigation_fault(
        Some(OpticalReadCause::new(OpticalReadCauseKind::MenuClipsFailed)),
        Some(fault),
    )
}

/// What ended a menu fetch, with the file it names and how the worker's
/// system failed at it.
fn menu_cause(report: &PassReport) -> Option<OpticalReadCause> {
    if let Some(cause) = failed_pages_cause(report) {
        return Some(cause);
    }
    // A fetch is given no list of files a cause could point into.
    let cause = report
        .read_cause
        .as_ref()
        .map(|cause| read_cause(cause, |_| None));
    with_navigation_fault(cause, report.navigation_fault.as_ref())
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
            self.jobs.registry.drive_job_ended(
                self.worker,
                &nav.drive,
                self.job,
                StatusAt::default(),
            );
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

/// The frame that came as `bytes`, held to what its worker says of it.
fn whole_frame(bytes: &Mutex<Vec<u8>>, finish: &UploadFinish) -> Result<Bytes, LinkError> {
    let bytes = std::mem::take(&mut *bytes.lock().unwrap_or_else(|e| e.into_inner()));
    if bytes.len() as u64 != finish.size || crc64(&bytes) != finish.crc {
        return Err(LinkError::new(
            ErrorKind::UploadMismatch,
            "invalid navigation frame CRC64-NVMe",
        ));
    }
    Ok(bytes.into())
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
        range_read: None,
    }
}

impl Inner {
    /// Where the frame of `job` for `target` on `worker` goes: a direct
    /// request's that still waits for it, or the menu of a disc read's current
    /// run.
    fn frame_of(&mut self, worker: &str, job: &str, target: Target) -> Option<&mut Arriving> {
        let still = match target {
            Target::EarlyPreview { index, .. } => Some(index),
            _ => None,
        };
        if let Some(nav) = self.navigation.get_mut(job) {
            if nav.worker != worker || nav.answer.is_none() {
                return None;
            }
            return match (still, nav.wanted) {
                (None, _) => Some(&mut nav.frame),
                (Some(index), Wanted::Menu(_, _, true)) => {
                    Some(nav.stills.entry(index).or_default())
                }
                (Some(_), Wanted::Menu(..) | Wanted::Frame | Wanted::Titles(_)) => None,
            };
        }
        if still.is_some() {
            return None;
        }
        self.jobs
            .get_mut(job)
            .filter(|served| served.worker == worker && served.drive.is_some())
            .map(|served| &mut served.menu)
    }
}

impl Arriving {
    /// The frame that came whole, which is then no longer held here.
    pub(super) fn take(&mut self) -> Option<Bytes> {
        self.committed.take()
    }
}

impl LinkJobs {
    pub async fn optical_navigation(
        &self,
        worker: &str,
        job: &str,
        drive_id: &str,
        generation: u64,
    ) -> Result<Vec<u8>, FailedNavigation> {
        match self
            .ask_drive(worker, job, drive_id, generation, Wanted::Frame)
            .await?
        {
            Reply::Frame(frame) => Ok(frame.into()),
            Reply::Failed { error, report } => Err(FailedNavigation {
                error,
                report: Some(report),
            }),
            Reply::Titles(_) | Reply::Menu { .. } => Err(PassReason::ReadIncomplete.into()),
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
            Reply::Failed { error, .. } => Err(error),
            Reply::Frame(_) | Reply::Menu { .. } => Err(PassReason::ReadIncomplete.into()),
        }
    }

    /// The menu of the disc in a drive as its worker drew it, in the
    /// two-letter `language` where the menu has it, or why there is nothing,
    /// with how its early previews of the titles ended where `previews` asks
    /// for them. Dropping the future has the worker stop and free the drive.
    #[allow(clippy::too_many_arguments)]
    pub async fn optical_menu_clips(
        &self,
        worker: &str,
        job: &str,
        drive_id: &str,
        generation: u64,
        fingerprint: [u8; 32],
        language: Option<&str>,
        previews: bool,
    ) -> MenuAnswer {
        let language = language.and_then(DiscLanguage::new);
        let wanted = Wanted::Menu(fingerprint, language, previews);
        match self
            .ask_drive(worker, job, drive_id, generation, wanted)
            .await
        {
            Ok(Reply::Menu { answer, .. }) => answer,
            Ok(Reply::Failed { error, .. }) => early_menu::refused_fetch(error).into(),
            Ok(Reply::Frame(_) | Reply::Titles(_)) => OpticalMenuFetch::Failed.into(),
            Err(error) => early_menu::refused_fetch(error).into(),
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
                if !conn.ffmpeg.does_disc_and_menu_work() {
                    return Err(PassReason::WorkerFfmpegUnsupported.into());
                }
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
                        output_budget: wanted.budget(inventory),
                    },
                );
                let spec = pass_spec(wanted);
                let refused = match wanted {
                    Wanted::Frame => {
                        (!self
                            .leases
                            .allow_navigation(worker, job, RUN, inventory, conn.ffmpeg))
                        .then_some(DriveRequestError::DriveNotFound)
                    }
                    Wanted::Titles(_) => (!self.leases.allow_title_pass(
                        worker,
                        job,
                        RUN,
                        &spec,
                        inventory,
                        conn.ffmpeg,
                    ))
                    .then_some(DriveRequestError::TitlesModeUnavailable),
                    Wanted::Menu(..) => (!self.leases.allow_menu_clips(
                        worker,
                        job,
                        RUN,
                        &spec,
                        inventory,
                        conn.ffmpeg,
                    ))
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
                        frame: Arriving::default(),
                        stills: HashMap::new(),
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
                    menu_language: match wanted {
                        Wanted::Menu(_, language, _) => language,
                        Wanted::Frame | Wanted::Titles(_) => None,
                    },
                    early_previews: matches!(wanted, Wanted::Menu(_, _, true)),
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
        if answer.as_ref().is_ok_and(Reply::done) {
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
        // The registry is asked before this lock is taken, as elsewhere.
        let asked = self
            .lock()
            .navigation
            .get(job)
            .map(|nav| (nav.worker.clone(), nav.drive.clone()));
        // A worker that still lists the drive takes nothing now, as one that
        // was paused as it was asked: the drive is there to ask again.
        let error = if reason == JobRefusal::ResourceUnavailable
            && asked.is_some_and(|(worker, drive)| self.registry.lists_drive(&worker, &drive))
        {
            DriveRequestError::DriveBusy
        } else {
            refused_request(reason)
        };
        if let Some(nav) = self.lock().navigation.get_mut(job) {
            if nav.connection == id
                && let Some(answer) = nav.answer.take()
            {
                let _ = answer.send(Err(error));
            }
            return true;
        }
        // A late refusal after timeout must not trigger encoder reconciliation.
        scryer_application::optical::is_navigation_job(job)
    }

    pub(super) fn navigation_bytes(
        &self,
        worker: &str,
        upload: &UploadLease,
    ) -> Result<(NavigationBytes, u64), LinkError> {
        let limit = frame_limit(upload.target()).ok_or_else(unknown)?;
        self.lock()
            .frame_of(worker, upload.job(), upload.target())
            .map(|arriving| (arriving.bytes.clone(), limit))
            .ok_or_else(unknown)
    }

    pub(super) async fn finish_navigation(
        &self,
        sink: &dyn JobSink,
        worker: &str,
        upload: &UploadLease,
        finish: UploadFinish,
    ) -> Result<u64, LinkError> {
        if let Target::EarlyPreview { index, .. } = upload.target() {
            let taken = self
                .finish_early_preview(sink, worker, upload, finish)
                .await;
            if let Some(nav) = self.lock().navigation.get_mut(upload.job()) {
                nav.stills.remove(&index);
            }
            return taken;
        }
        let (bytes, _) = self.navigation_bytes(worker, upload)?;
        let sealed = match self.leases.seal(upload, &finish) {
            Ok(sealed) => sealed,
            Err(error) if error.kind() == ErrorKind::UploadCommitted => return Ok(KEEP_FROM),
            Err(error) => return Err(error),
        };
        let frame = self.blocking(move || whole_frame(&bytes, &finish)).await;
        let mut inner = self.lock();
        match frame {
            // Nothing but a move in memory, so the runtime does not wait.
            Ok(frame) => {
                // The pass goes on after these pages, for minutes at most, so
                // they are not left to wait for its end.
                let early = inner
                    .navigation
                    .get(upload.job())
                    .is_some_and(|nav| matches!(nav.wanted, Wanted::Menu(_, _, true)))
                    .then(|| frame.clone());
                let arriving = inner
                    .frame_of(worker, upload.job(), upload.target())
                    .ok_or_else(unknown)?;
                match self.leases.commit(sealed, || {
                    arriving.committed = Some(frame);
                    Ok(KEEP_FROM)
                })? {
                    Commit::Stands(keep_from) => {
                        drop(inner);
                        if let Some(pages) = early {
                            sink.optical_menu_pages(worker, upload.job(), pages);
                        }
                        Ok(keep_from)
                    }
                    Commit::LeaseEnded(_) => {
                        arriving.committed = None;
                        Err(unknown())
                    }
                }
            }
            Err(error) => {
                // A read goes on without its menu.
                if let Some(answer) = inner
                    .navigation
                    .get_mut(upload.job())
                    .and_then(|nav| nav.answer.take())
                {
                    let _ = answer.send(Err(refused_frame(error.kind())));
                }
                Err(error)
            }
        }
    }

    /// Take one early preview that came whole. It is kept before the worker is
    /// answered, so what it counts as sent is here; whatever is wrong with it
    /// ends the previews alone, never the request for the menu.
    async fn finish_early_preview(
        &self,
        sink: &dyn JobSink,
        worker: &str,
        upload: &UploadLease,
        finish: UploadFinish,
    ) -> Result<u64, LinkError> {
        let (bytes, _) = self.navigation_bytes(worker, upload)?;
        let sealed = match self.leases.seal(upload, &finish) {
            Ok(sealed) => sealed,
            Err(error) if error.kind() == ErrorKind::UploadCommitted => return Ok(KEEP_FROM),
            Err(error) => return Err(error),
        };
        let preview: EarlyPreview = self
            .blocking(move || {
                early_previews::decode(&whole_frame(&bytes, &finish)?)
                    .map_err(|_| LinkError::new(ErrorKind::UploadMismatch, "invalid early preview"))
            })
            .await?;
        if !sink
            .optical_early_preview(worker, upload.job(), preview)
            .await
        {
            return Err(unknown());
        }
        match self.leases.commit(sealed, || Ok(KEEP_FROM))? {
            Commit::Stands(keep_from) => Ok(keep_from),
            Commit::LeaseEnded(_) => Err(unknown()),
        }
    }

    pub(super) fn navigation_report(
        &self,
        worker: &str,
        job: &str,
        report: &PassReport,
        let_go: StatusAt,
    ) -> bool {
        // Its caller may give the drive its next job once it has the answer.
        let drive = self
            .lock()
            .navigation
            .get(job)
            .filter(|nav| nav.worker == worker)
            .map(|nav| nav.drive.clone());
        if let Some(drive) = drive {
            self.registry.drive_job_ended(worker, &drive, job, let_go);
            held_reads::log_read_causes(worker, job, RUN, report);
        }
        let mut inner = self.lock();
        let Some(nav) = inner.navigation.get_mut(job) else {
            // A caller may drop between checking the lease and receiving a report.
            return scryer_application::optical::is_navigation_job(job);
        };
        if nav.worker == worker
            && let Some(answer) = nav.answer.take()
        {
            let ended = PassReason::of_report(report.end, report.guard.as_deref());
            let done = ended.is_none();
            let result = match nav.wanted {
                Wanted::Menu(..) => {
                    let menu = brought_menu(report, nav.frame.committed.take());
                    let told = report.menu_clips.as_ref().map(early_menu::faulted_fetch);
                    let cause = menu_cause(report);
                    let menu = match menu {
                        Some(menu)
                            if menu.pages.is_some() || (told.is_none() && cause.is_none()) =>
                        {
                            Ok(menu)
                        }
                        menu => {
                            let state = menu.and_then(|menu| menu.state);
                            // Where it says nothing of the menu, its end does.
                            let told = told.or_else(|| {
                                let ended = ended.filter(|_| state.is_none())?;
                                Some(early_menu::refused_fetch(ended.into()))
                            });
                            Err(MenuFetchEnd::without_pages(told, state, cause))
                        }
                    };
                    let previews = report.early_previews.as_ref().map(reported_end);
                    let answer = MenuAnswer { menu, previews };
                    Some(Reply::Menu { answer, done })
                }
                Wanted::Frame => match ended {
                    Some(ended) => Some(Reply::Failed {
                        error: failed_navigation(ended, report),
                        report: Box::new(OpticalReadReport {
                            detail: Some(report.detail.clone()),
                            ..optical_read_report(report, &[])
                        }),
                    }),
                    None => nav.frame.committed.take().map(Reply::Frame),
                },
                Wanted::Titles(_) if !done => None,
                Wanted::Titles(_) => report
                    .title_scan
                    .clone()
                    .filter(|scan| scan.validate().is_ok())
                    .map(Reply::Titles),
            }
            .ok_or(ended.unwrap_or(PassReason::ReadIncomplete).into());
            let _ = answer.send(result);
        }
        true
    }
}
