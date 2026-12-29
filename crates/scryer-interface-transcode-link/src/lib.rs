//! The accepting side of the worker link.
//!
//! It opens no port. Scryer's web server brings an enrolled worker's bytes to
//! [`TranscodeLink::serve_stream`], and a worker Scryer starts itself is
//! served over the streams it was started with.
//!
//! The handshake, the record layer, the h2 limits, the wire types and the caps
//! on handshakes, busy answers and connections are the link crate's. This adapter decides who a worker is through the worker
//! use cases: a worker presenting a key is looked up by the key's
//! fingerprint, an enrolling worker's token is checked and burned in the
//! worker store, check-ins and heartbeats update the worker's record and the
//! live state the list shows, and log records go into Scryer's own logging.
//! Revoking or removing a worker ends its connections. A worker's park
//! reports are kept by the use cases and its metrics snapshots go to their
//! in-memory hub; releasing a parked job is pushed down the worker's control
//! stream, or at its next connection when it has none.
//!
//! Jobs the queue gives a worker are served by [`jobs`]: the source is
//! read through an opaque handle, output pieces are uploaded into Scryer's
//! scratch, and the end of each pass goes back to the queue. A worker that
//! drops off keeps its job; it is given again when the worker reconnects.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

mod assemble;
mod chunk_store;
mod convert;
mod crc;
mod gate;
mod handler;
mod jobs;
mod policy;
mod read_evidence;
mod read_record;
mod refusals;
mod registry;
mod released;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use scryer_application::optical::OpticalEjectCode;
use scryer_application::transcoding::started_workers::{self, StartedWorker, WorkerStream};
use scryer_application::transcoding::trials::{TrialStop, TrialUnavailable};
use scryer_application::transcoding::workers::link::{LinkAddress, LinkFailure, LinkState};
use scryer_application::transcoding::workers::{
    self, LiveTranscodeWorker, TranscodeWorkerConnections,
};
use scryer_application::{AppResult, AppUseCase};
use scryer_transcode_link::Identity;
use scryer_transcode_link::accept::{Door, ServeLimits, serve_one};
use scryer_transcode_link::enrol::Enrolment;
use scryer_transcode_link::log::LogIntake;
use scryer_transcode_link::messages::Push;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::watch;
use tracing::info;

pub use assemble::MatroskaJoinAssembler;
/// The pass spec a worker runs, as the link sends it.
pub use scryer_transcode_command as command;
/// The link crate, and the h2 and bytes it speaks, for a caller that drives
/// a worker's side against this one.
pub use scryer_transcode_link as link;
pub use {bytes, h2};

use handler::LinkHandler;
use jobs::LinkJobs;
use policy::{LinkPolicy, StartedPolicy};
use registry::Registry;

/// What serving one more connection needs, kept once the link is ready.
struct Serving {
    app: AppUseCase,
    identity: Identity,
    handler: Arc<LinkHandler>,
    limits: ServeLimits,
}

/// The way in for enrolled workers.
struct Entrance {
    door: Door,
    policy: LinkPolicy,
}

/// The worker link: its live connections, and the way in once opened. Built
/// before the use cases, which hold it as their
/// [`TranscodeWorkerConnections`]; opened once they exist.
pub struct TranscodeLink {
    registry: Arc<Registry>,
    logs: Arc<LogIntake>,
    jobs: Arc<LinkJobs>,
    state: watch::Sender<LinkState>,
    serving: OnceLock<Serving>,
    entrance: OnceLock<Entrance>,
    stopped: watch::Sender<bool>,
}

impl Default for TranscodeLink {
    fn default() -> Self {
        Self::new()
    }
}

impl TranscodeLink {
    pub fn new() -> Self {
        let registry = Arc::new(Registry::default());
        Self {
            jobs: Arc::new(LinkJobs::new(registry.clone(), None)),
            registry,
            logs: Arc::new(LogIntake::default()),
            state: watch::Sender::new(LinkState::Off),
            serving: OnceLock::new(),
            entrance: OnceLock::new(),
            stopped: watch::Sender::new(false),
        }
    }

    /// Serve jobs, uploading their pieces under `root`: one folder per job.
    /// Without it no job is given to a worker.
    pub fn with_scratch(mut self, root: PathBuf) -> Self {
        self.jobs = Arc::new(LinkJobs::new(self.registry.clone(), Some(root)));
        self
    }

    /// Load or create Scryer's link identity and let enrolled workers in,
    /// from now until [`TranscodeLink::stop`]. A failure is returned and kept
    /// for administrators to see, and the link may be opened again.
    pub async fn open(&self, app: AppUseCase) -> AppResult<()> {
        self.open_with(app, ServeLimits::default()).await
    }

    /// [`TranscodeLink::open`] with the given limits. The caps count every
    /// connection together, so the first call decides them.
    pub async fn open_with(&self, app: AppUseCase, limits: ServeLimits) -> AppResult<()> {
        let serving = match self.prepare(app.clone(), limits).await {
            Ok(serving) => serving,
            Err(error) => {
                self.state
                    .send_replace(LinkState::Failed(LinkFailure::IdentityUnavailable));
                return Err(error);
            }
        };
        self.entrance.get_or_init(|| Entrance {
            door: Door::new(limits),
            policy: LinkPolicy::new(app, self.registry.clone()),
        });
        let opened = self.state.send_if_modified(|state| {
            let opened = !state.is_open();
            *state = LinkState::Open;
            opened
        });
        if opened {
            info!(
                fingerprint = %serving.identity.fingerprint(),
                "transcode workers can connect"
            );
        }
        Ok(())
    }

    /// Whether enrolled workers are let in. It is not closed by turning
    /// transcoding off, which would cut off connected workers and their jobs.
    pub fn is_open(&self) -> bool {
        self.state.borrow().is_open() && !*self.stopped.borrow()
    }

    /// Serve one enrolled worker on `io`, the byte stream another server
    /// carries. Returns when the connection ends: by either side, at the
    /// handshake deadlines for a peer that stays silent, or at
    /// [`TranscodeLink::stop`]. A stream that comes while the link is not open,
    /// or when even the busy answers are used up, is closed.
    ///
    /// `peer` is the network address the stream came from.
    pub async fn serve_stream<S>(&self, io: S, peer: String)
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        if !self.is_open() {
            return;
        }
        let Some((serving, entrance)) = self.serving.get().zip(self.entrance.get()) else {
            return;
        };
        let Some(admitted) = entrance.door.admit() else {
            return;
        };
        let mut stopped = self.stopped.subscribe();
        // The wait fails only when the link itself is gone. A refused worker
        // was answered in the handshake, and a connection that broke says so
        // when its handler closes it.
        tokio::select! {
            _ = stopped.wait_for(|stopped| *stopped) => {}
            _ = admitted.serve(
                io,
                &peer,
                &serving.identity,
                &entrance.policy,
                serving.handler.clone(),
            ) => {}
        }
    }

    /// End every enrolled worker's connection and let no more in. For when
    /// Scryer ends; a stopped link is not started again.
    pub fn stop(&self) {
        self.stopped.send_replace(true);
    }

    /// Make the link ready for the workers Scryer starts itself, without
    /// opening it: they reach it over their own streams, not the network.
    /// Enrolled workers need [`TranscodeLink::open`] as well.
    pub async fn start_for_started_workers(&self, app: AppUseCase) -> AppResult<()> {
        self.prepare(app, ServeLimits::default()).await.map(|_| ())
    }

    /// Load or create Scryer's link identity and keep what serving a
    /// worker needs. The first call decides it; a later one returns the
    /// same identity.
    async fn prepare(&self, app: AppUseCase, limits: ServeLimits) -> AppResult<&Serving> {
        if let Some(serving) = self.serving.get() {
            return Ok(serving);
        }
        let seed = app.transcode_link_identity_seed().await?;
        self.jobs.set_sink(Arc::new(app.clone()));
        Ok(self.serving.get_or_init(|| Serving {
            identity: Identity::from_seed(seed),
            handler: Arc::new(LinkHandler::new(
                app.clone(),
                self.registry.clone(),
                self.logs.clone(),
                self.jobs.clone(),
            )),
            app,
            limits,
        }))
    }

    /// The fingerprint of Scryer's link key, while the link is open.
    pub fn fingerprint(&self) -> Option<String> {
        self.serving
            .get()
            .filter(|_| self.is_open())
            .map(|serving| serving.identity.fingerprint())
    }
}

#[async_trait]
impl TranscodeWorkerConnections for TranscodeLink {
    async fn end_connections(&self, worker_id: &str) {
        for fingerprint in self.registry.end(worker_id) {
            self.logs.forget(&fingerprint);
        }
        self.jobs.end_worker(worker_id);
        workers::metrics::set_connected_workers(self.registry.connected_workers());
    }

    fn link_state(&self) -> watch::Receiver<LinkState> {
        self.state.subscribe()
    }

    fn enrolment_string(&self, token: &str, address: &LinkAddress) -> Option<String> {
        Some(
            Enrolment {
                address: address.web().clone().into(),
                fingerprint: self.fingerprint()?,
                token: token.to_string(),
            }
            .encode(),
        )
    }

    fn enrolment_fingerprint(&self) -> Option<String> {
        self.fingerprint()
    }

    fn live(&self) -> std::collections::HashMap<String, LiveTranscodeWorker> {
        self.registry.live()
    }

    fn optical_workers(&self) -> Vec<scryer_application::optical::inventory::OpticalWorker> {
        self.registry.optical_workers()
    }

    fn announce_optical_key_files(
        &self,
        files: &[scryer_transcode_link::keys::KeyFile],
        disabled: &std::collections::BTreeSet<String>,
    ) {
        self.registry
            .announce_key_files(self.jobs.leases(), files, disabled, None);
    }

    fn announce_makemkv_key(
        &self,
        offer: &scryer_application::optical::makemkv_key::MakeMkvKeyOffer,
    ) {
        self.registry.announce_makemkv_key(offer, None);
    }

    fn optical_key_files_held(&self) -> Vec<(String, Vec<String>)> {
        self.registry.held_key_files()
    }

    async fn optical_navigation(
        &self,
        worker_id: &str,
        job_id: &str,
        drive_id: &str,
        generation: u64,
    ) -> Result<Vec<u8>, scryer_application::optical::refusal::FailedNavigation> {
        self.jobs
            .optical_navigation(worker_id, job_id, drive_id, generation)
            .await
    }

    async fn optical_title_scan(
        &self,
        worker_id: &str,
        job_id: &str,
        drive_id: &str,
        generation: u64,
        fingerprint: [u8; 32],
    ) -> Result<
        scryer_transcode_link::titles::TitleScan,
        scryer_application::optical::refusal::DriveRequestError,
    > {
        self.jobs
            .optical_title_scan(worker_id, job_id, drive_id, generation, fingerprint)
            .await
    }

    async fn optical_menu_clips(
        &self,
        worker_id: &str,
        job_id: &str,
        drive_id: &str,
        generation: u64,
        fingerprint: [u8; 32],
        language: Option<&str>,
        previews: bool,
    ) -> scryer_application::optical::early_menu::MenuAnswer {
        self.jobs
            .optical_menu_clips(
                worker_id,
                job_id,
                drive_id,
                generation,
                fingerprint,
                language,
                previews,
            )
            .await
    }

    async fn eject_optical_disc(
        &self,
        worker_id: &str,
        drive_id: &str,
        generation: u64,
        request: &str,
    ) -> Result<(), OpticalEjectCode> {
        let pending = self
            .registry
            .begin_eject(worker_id, drive_id, generation, request)?;
        // Dropping this future stops the wait; the worker's outcome then
        // finds no waiter.
        struct Forget<'a>(&'a Registry, &'a str);
        impl Drop for Forget<'_> {
            fn drop(&mut self) {
                self.0.forget_eject(self.1);
            }
        }
        let _forget = Forget(&self.registry, request);
        tokio::select! {
            outcome = pending.outcome => {
                outcome.unwrap_or(Err(OpticalEjectCode::WorkerDisconnected))
            }
            _ = pending.control.closed() => Err(OpticalEjectCode::WorkerDisconnected),
        }
    }

    fn release_parked(&self, worker_id: &str, job_id: &str) -> bool {
        // The next beat reconciles the worker's list again, so a worker that
        // missed this push is told once more while it still lists the job.
        self.registry.parked_stale(worker_id);
        self.registry.push(
            worker_id,
            &Push::ReleaseParked {
                job: job_id.to_string(),
            },
        )
    }

    fn start_transcode_job(
        &self,
        worker_id: &str,
        start: &scryer_application::transcoding::jobs::TranscodeStart,
    ) -> bool {
        self.jobs.start(worker_id, start)
    }

    fn start_optical_read(
        &self,
        worker_id: &str,
        start: &scryer_application::transcoding::jobs::OpticalReadStart,
    ) -> bool {
        self.jobs.start_optical_read(worker_id, start)
    }

    async fn held_optical_read(
        &self,
        start: &scryer_application::transcoding::jobs::OpticalReadStart,
    ) -> scryer_application::transcoding::jobs::OpticalReadHeld {
        self.jobs.held_of(start).await
    }

    async fn settled_optical_read(
        &self,
        start: &scryer_application::transcoding::jobs::OpticalReadStart,
    ) -> Option<scryer_application::transcoding::jobs::SettledOpticalRead> {
        self.jobs.settled_read(start).await
    }

    async fn release_optical_reads(&self, import_id: &str) {
        self.jobs.release_import(import_id).await;
    }

    fn stop_transcode_job(&self, worker_id: &str, job_id: &str) {
        self.jobs.stop(worker_id, job_id);
    }

    fn disc_and_menu_workers(&self) -> Vec<String> {
        let mut workers: Vec<String> = self
            .registry
            .disc_and_menu_check_ins()
            .into_keys()
            .collect();
        workers.sort_unstable();
        workers
    }

    fn start_optical_preview(
        &self,
        worker_id: &str,
        start: &scryer_application::optical::OpticalPreviewStart,
    ) -> bool {
        self.jobs.start_optical_preview(worker_id, start)
    }

    fn start_transcode_compare(
        &self,
        worker_id: &str,
        start: &scryer_application::transcoding::compare::CompareStart,
    ) -> bool {
        self.jobs.start_compare(worker_id, start)
    }

    fn core_fingerprint(&self) -> Option<String> {
        self.serving
            .get()
            .map(|serving| serving.identity.fingerprint())
    }

    async fn serve_started(
        &self,
        seat: StartedWorker,
        peer: String,
        io: Box<dyn WorkerStream>,
    ) -> AppResult<()> {
        let serving = self.serving.get().ok_or_else(started_workers::link_down)?;
        let policy = StartedPolicy::new(serving.app.clone(), self.registry.clone(), seat);
        serve_one(
            io,
            &peer,
            &serving.identity,
            &policy,
            serving.limits,
            serving.handler.clone(),
        )
        .await
        .map_err(started_link_error)
    }

    async fn run_trial(
        &self,
        worker_id: &str,
        trial_id: &str,
        spec: &command::TrialSpec,
        deadline: std::time::Duration,
        stop: &TrialStop,
    ) -> Result<command::TrialEnd, TrialUnavailable> {
        await_trial(&self.registry, worker_id, trial_id, spec, deadline, stop).await
    }

    fn cancel_trial(&self, trial_id: &str) -> Option<bool> {
        self.registry.cancel_trial(trial_id)
    }
}

/// Push a trial and wait up to `deadline` for its end. The waiter is
/// forgotten however this ends, a caller that goes away included.
async fn await_trial(
    registry: &registry::Registry,
    worker_id: &str,
    trial_id: &str,
    spec: &command::TrialSpec,
    deadline: std::time::Duration,
    stop: &TrialStop,
) -> Result<command::TrialEnd, TrialUnavailable> {
    struct Forget<'a>(&'a registry::Registry, &'a str);
    impl Drop for Forget<'_> {
        fn drop(&mut self) {
            self.0.forget_trial(self.1);
        }
    }
    let answer = registry.begin_trial(worker_id, trial_id, spec, stop)?;
    let _forget = Forget(registry, trial_id);
    match tokio::time::timeout(deadline, answer).await {
        Ok(Ok(end)) => Ok(end),
        Ok(Err(_)) => Err(TrialUnavailable::LinkDropped),
        Err(_) => Err(TrialUnavailable::DeadlinePassed),
    }
}

/// A started worker's failed link, as a reason code.
fn started_link_error(error: scryer_transcode_link::LinkError) -> scryer_application::AppError {
    use scryer_transcode_link::ErrorKind;
    use started_workers::refusal;
    let reason = if error.protocol().is_some() {
        refusal::StartedWorkerReason::ProtocolMismatch
    } else {
        match error.kind() {
            ErrorKind::WorkerUnknown => refusal::StartedWorkerReason::KeyMismatch,
            ErrorKind::WorkerRevoked => refusal::StartedWorkerReason::Revoked,
            ErrorKind::ProtocolTooOld | ErrorKind::ProtocolTooNew => {
                refusal::StartedWorkerReason::ProtocolMismatch
            }
            ErrorKind::Timeout => refusal::StartedWorkerReason::LinkTimeout,
            _ => refusal::StartedWorkerReason::HandshakeFailed,
        }
    };
    scryer_application::AppError::validation_refused(
        reason,
        format!("The started worker did not link: {error}"),
    )
}

#[cfg(test)]
mod tests {
    use scryer_application::transcoding::{worker_logs, workers};

    /// A started worker whose link timed out is told apart from one whose
    /// handshake failed another way.
    #[test]
    fn a_started_workers_timed_out_link_has_its_own_reason() {
        use scryer_application::transcoding::started_workers::refusal;
        use scryer_transcode_link::{ErrorKind, LinkError};
        for (kind, reason) in [
            (
                ErrorKind::Timeout,
                refusal::StartedWorkerReason::LinkTimeout.code(),
            ),
            (
                ErrorKind::Protocol,
                refusal::StartedWorkerReason::HandshakeFailed.code(),
            ),
        ] {
            let error = super::started_link_error(LinkError::new(kind, "synthetic"));
            assert_eq!(error.validation_reason(), Some(reason));
        }
    }

    /// Scryer judges workers by protocol versions and bounds it keeps
    /// itself; they must be the link's.
    #[test]
    fn scryer_and_the_link_agree_on_protocol_versions_and_log_bounds() {
        assert_eq!(
            workers::LINK_PROTOCOL_VERSION,
            i64::from(scryer_transcode_link::PROTOCOL_VERSION)
        );
        assert_eq!(
            workers::MIN_LINK_PROTOCOL_VERSION,
            i64::from(scryer_transcode_link::MIN_PROTOCOL_VERSION)
        );
        assert_eq!(
            worker_logs::MAX_BATCH_BYTES,
            scryer_transcode_link::log::MAX_BATCH_BYTES
        );
        assert_eq!(
            worker_logs::MAX_BATCH_RECORDS,
            scryer_transcode_link::log::MAX_BATCH_RECORDS
        );
        assert_eq!(
            workers::parked::MAX_PARKED_ERROR_BYTES,
            scryer_transcode_link::park::MAX_PARK_ERROR
        );
        const {
            assert!(
                scryer_transcode_link::checkin::MAX_PARKED_JOBS
                    <= workers::parked::MAX_PARKED_ROWS_READ
            );
        }
    }
}

#[cfg(test)]
mod trial_tests {
    use std::time::Duration;

    use chrono::Utc;
    use scryer_application::transcoding::workers::WorkerLiveStatus;
    use scryer_transcode_link::accept::Closer;
    use scryer_transcode_link::checkin::StatusSeq;
    use tokio::sync::mpsc;

    use super::*;
    use crate::registry::Known;

    fn registry_with_trials() -> (Arc<Registry>, mpsc::Receiver<Push>) {
        let registry = Arc::new(Registry::default());
        let now = Utc::now();
        registry.remember(
            "fp-a",
            Known {
                worker_id: "worker-a".to_string(),
                name: "worker-a-name".to_string(),
            },
        );
        registry.open(1, "fp-a", Closer::default(), now).unwrap();
        registry.check_in(
            1,
            StatusSeq::default(),
            blake3::hash(b"facts"),
            WorkerLiveStatus::default(),
            true,
            now,
        );
        let (control, pushed) = mpsc::channel(4);
        registry.set_control(1, control);
        (registry, pushed)
    }

    #[tokio::test]
    async fn a_trial_whose_end_never_comes_passes_its_deadline_and_is_forgotten() {
        let (registry, _pushed) = registry_with_trials();
        let spec = command::TrialSpec::default();
        let answer = await_trial(
            &registry,
            "worker-a",
            "trial-1",
            &spec,
            Duration::ZERO,
            &TrialStop::default(),
        )
        .await;
        assert_eq!(answer, Err(TrialUnavailable::DeadlinePassed));
        assert!(!registry.trial_ended(
            1,
            "trial-1",
            command::TrialEnd::Passed {
                frames: None,
                out_time_us: None
            }
        ));
    }

    #[tokio::test]
    async fn a_trial_whose_connection_closes_reports_the_link_dropped() {
        let (registry, mut pushed) = registry_with_trials();
        let spec = command::TrialSpec::default();
        let closing = registry.clone();
        let close = tokio::spawn(async move {
            // The push is the sign the waiter is in place.
            pushed.recv().await.unwrap();
            closing.close(1);
        });
        let answer = await_trial(
            &registry,
            "worker-a",
            "trial-1",
            &spec,
            Duration::from_secs(150),
            &TrialStop::default(),
        )
        .await;
        close.await.unwrap();
        assert_eq!(answer, Err(TrialUnavailable::LinkDropped));
    }

    #[tokio::test]
    async fn a_caller_that_goes_away_leaves_no_waiter() {
        let (registry, mut pushed) = registry_with_trials();
        let spec = command::TrialSpec::default();
        {
            let stop = TrialStop::default();
            let waiting = await_trial(
                &registry,
                "worker-a",
                "trial-1",
                &spec,
                Duration::from_secs(150),
                &stop,
            );
            tokio::pin!(waiting);
            tokio::select! {
                _ = &mut waiting => panic!("the trial ended without an end"),
                pushed = pushed.recv() => assert!(matches!(pushed, Some(Push::Trial { .. }))),
            }
        }
        assert!(!registry.trial_ended(
            1,
            "trial-1",
            command::TrialEnd::Passed {
                frames: None,
                out_time_us: None
            }
        ));
    }

    #[tokio::test]
    async fn a_trial_end_on_its_connection_answers_the_caller() {
        let (registry, mut pushed) = registry_with_trials();
        let spec = command::TrialSpec::default();
        let ending = registry.clone();
        let end = tokio::spawn(async move {
            let Some(Push::Trial { trial, .. }) = pushed.recv().await else {
                panic!("no trial pushed");
            };
            assert!(ending.trial_ended(
                1,
                &trial,
                command::TrialEnd::Failed {
                    exit_code: Some(1),
                    log_tail: "bad option".to_string()
                }
            ));
        });
        let answer = await_trial(
            &registry,
            "worker-a",
            "trial-1",
            &spec,
            Duration::from_secs(150),
            &TrialStop::default(),
        )
        .await;
        end.await.unwrap();
        assert_eq!(
            answer,
            Ok(command::TrialEnd::Failed {
                exit_code: Some(1),
                log_tail: "bad option".to_string()
            })
        );
    }
}
