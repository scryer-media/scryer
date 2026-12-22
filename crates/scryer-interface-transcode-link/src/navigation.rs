//! Direct navigation requests live only for the owning control stream.
//! Frames never become scratch pieces or enter the encoder queue.

use super::*;
use scryer_application::optical::refusal::{self as optical, PassReason};
use scryer_transcode_command::{PassKind, PassSpec};
use scryer_transcode_link::api::MAX_NAVIGATION_BYTES;
use scryer_transcode_link::checkin::DriveState;
use scryer_transcode_link::messages::DriveSource;
use tokio::sync::oneshot;

const RUN: u32 = 0;
type Answer = Result<Vec<u8>, NavigationError>;

/// Why a drive's navigation files did not arrive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationError {
    /// No connected worker offers the drive, or the worker no longer has it.
    DriveNotFound,
    /// Another job holds the drive.
    DriveBusy,
    /// The worker cannot access the drive's device nodes.
    DrivePermissionDenied,
    /// The drive holds another disc than the one asked about.
    DiscChanged,
    /// The drive holds no disc.
    DiscRemoved,
    /// The drive cannot read its disc.
    DiscUnreadable,
    /// The worker's control stream ended before its answer.
    WorkerDisconnected,
    /// The pass ended well without its frame, the worker did not take the
    /// job for a reason of its own, or Scryer could not check the frame.
    ReadIncomplete,
    /// The frame does not match its size or its checksum.
    UploadVerificationFailed,
    /// The worker's pass did not end well.
    Pass(PassReason),
}

impl NavigationError {
    /// The refusal code.
    pub fn code(self) -> &'static str {
        match self {
            Self::DriveNotFound => optical::DRIVE_NOT_FOUND,
            Self::DriveBusy => optical::DRIVE_BUSY,
            Self::DrivePermissionDenied => optical::DRIVE_PERMISSION_DENIED,
            Self::DiscChanged => optical::DISC_CHANGED,
            Self::DiscRemoved => optical::DISC_REMOVED,
            Self::DiscUnreadable => optical::DISC_UNREADABLE,
            Self::WorkerDisconnected => optical::WORKER_DISCONNECTED,
            Self::ReadIncomplete => optical::READ_INCOMPLETE,
            Self::UploadVerificationFailed => optical::UPLOAD_VERIFICATION_FAILED,
            Self::Pass(reason) => reason.code(),
        }
    }

    /// Why the worker did not take the navigation.
    pub(super) fn refused(reason: JobRefusal) -> Self {
        match reason {
            JobRefusal::WorkerHoldsAnother => Self::DriveBusy,
            JobRefusal::ResourceUnavailable => Self::DriveNotFound,
            JobRefusal::SourceSizeOutOfRange | JobRefusal::Unknown => Self::ReadIncomplete,
        }
    }

    /// Why the frame could not be taken: its bytes are wrong, or the check
    /// itself failed.
    pub(super) fn frame(kind: ErrorKind) -> Self {
        if kind == ErrorKind::UploadMismatch {
            Self::UploadVerificationFailed
        } else {
            Self::ReadIncomplete
        }
    }
}

/// Whether a drive in this state can be read now.
pub(super) fn drive_ready(state: DriveState) -> Result<(), NavigationError> {
    match state {
        DriveState::Ready => Ok(()),
        DriveState::Reading => Err(NavigationError::DriveBusy),
        DriveState::PermissionDenied => Err(NavigationError::DrivePermissionDenied),
        DriveState::Empty => Err(NavigationError::DiscRemoved),
        DriveState::Loading
        | DriveState::Unavailable
        | DriveState::Faulted
        | DriveState::Unknown => Err(NavigationError::DiscUnreadable),
    }
}

pub(super) struct Navigation {
    worker: String,
    drive: String,
    connection: ConnectionId,
    bytes: Arc<Mutex<Vec<u8>>>,
    committed: Option<Vec<u8>>,
    answer: Option<oneshot::Sender<Answer>>,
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
        inner.navigation.remove(self.job);
        drop(inner);
        self.jobs.refused_blocks.job_ended(self.worker, self.job);
    }
}

pub(super) fn write_block(
    bytes: &Mutex<Vec<u8>>,
    offset: u64,
    data: Bytes,
    crc: Option<u64>,
) -> Result<(), LinkError> {
    let end = offset
        .checked_add(data.len() as u64)
        .filter(|end| *end <= MAX_NAVIGATION_BYTES)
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

fn pass(job: &str) -> Push {
    Push::Pass {
        job: job.to_owned(),
        run: RUN,
        spec: Box::new(PassSpec {
            kind: PassKind::DiscNavigation,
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
            title_read: None,
            stills: None,
            preview_clip: None,
        }),
        keep_from: None,
        mapped: None,
        resume: None,
    }
}

impl LinkJobs {
    pub async fn optical_navigation(
        &self,
        worker: &str,
        job: &str,
        drive_id: &str,
        generation: u64,
    ) -> Answer {
        let (answer, waiting) = oneshot::channel();
        let (control, cancel) = self
            .registry
            .with_optical_control(worker, |conn| {
                let inventory = conn
                    .worker
                    .optical
                    .as_ref()
                    .filter(|_| !conn.worker.off)
                    .ok_or(NavigationError::DriveNotFound)?;
                let drive = inventory
                    .drives
                    .iter()
                    .find(|drive| drive.id == drive_id)
                    .ok_or(NavigationError::DriveNotFound)?;
                if drive.generation != generation {
                    return Err(NavigationError::DiscChanged);
                }
                drive_ready(drive.state)?;
                let cancel = conn
                    .control
                    .clone()
                    .try_reserve_owned()
                    .map_err(|_| NavigationError::WorkerDisconnected)?;
                let slots = conn
                    .control
                    .try_reserve_many(2)
                    .map_err(|_| NavigationError::WorkerDisconnected)?;
                let mut inner = self.lock();
                if inner.jobs.contains_key(job)
                    || inner.navigation.contains_key(job)
                    || inner
                        .navigation
                        .values()
                        .any(|nav| nav.worker == worker && nav.drive == drive_id)
                {
                    return Err(NavigationError::DriveBusy);
                }
                self.leases.grant(
                    worker,
                    JobGrant {
                        job: job.to_owned(),
                        handle: String::new(),
                        size: 0,
                        output_budget: MAX_NAVIGATION_BYTES,
                    },
                );
                if !self.leases.allow_navigation(worker, job, RUN, inventory) {
                    self.leases.end(worker, job);
                    return Err(NavigationError::DriveNotFound);
                }
                inner.navigation.insert(
                    job.to_owned(),
                    Navigation {
                        worker: worker.to_owned(),
                        drive: drive_id.to_owned(),
                        connection: conn.id,
                        bytes: Arc::default(),
                        committed: None,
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
                        fingerprint: None,
                    }),
                };
                for (slot, push) in slots.zip([grant, pass(job)]) {
                    slot.send(push);
                }
                Ok((conn.control.clone(), cancel))
            })
            .ok_or(NavigationError::WorkerDisconnected)??;
        let mut request = Request {
            jobs: self,
            worker,
            job,
            cancel: Some(cancel),
        };
        // The caller bounds the whole pass; dropping this future cancels it.
        let answer = tokio::select! {
            reply = waiting => reply.unwrap_or(Err(NavigationError::WorkerDisconnected)),
            _ = control.closed() => Err(NavigationError::WorkerDisconnected),
        };
        if answer.is_ok() {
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
                let _ = answer.send(Err(NavigationError::refused(reason)));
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
    ) -> Result<Arc<Mutex<Vec<u8>>>, LinkError> {
        self.lock()
            .navigation
            .get(job)
            .filter(|nav| nav.worker == worker && nav.answer.is_some())
            .map(|nav| nav.bytes.clone())
            .ok_or_else(unknown)
    }

    pub(super) async fn finish_navigation(
        &self,
        worker: &str,
        upload: &UploadLease,
        finish: UploadFinish,
    ) -> Result<u64, LinkError> {
        let bytes = self.navigation_bytes(worker, upload.job())?;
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
            Ok(frame) => self.leases.commit(sealed, || {
                nav.committed = Some(frame);
                Ok(KEEP_FROM)
            }),
            Err(error) => {
                if let Some(answer) = nav.answer.take() {
                    let _ = answer.send(Err(NavigationError::frame(error.kind())));
                }
                Err(error)
            }
        }
    }

    pub(super) fn navigation_report(&self, worker: &str, job: &str, end: PassEnd) -> bool {
        let mut inner = self.lock();
        let Some(nav) = inner.navigation.get_mut(job) else {
            // A caller may drop between checking the lease and receiving a report.
            return scryer_application::optical::is_navigation_job(job);
        };
        if nav.worker == worker
            && let Some(answer) = nav.answer.take()
        {
            let result = match PassReason::of(end) {
                Some(reason) => Err(NavigationError::Pass(reason)),
                None => nav.committed.take().ok_or(NavigationError::ReadIncomplete),
            };
            let _ = answer.send(result);
        }
        true
    }
}
