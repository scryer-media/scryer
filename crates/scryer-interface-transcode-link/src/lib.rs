//! The accepting side of the worker link: the port transcode workers dial.
//!
//! The handshake, the record layer, the h2 limits and the wire types are the
//! link crate's. This adapter decides who a worker is through the worker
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
mod config;
mod convert;
mod crc;
mod gate;
mod handler;
mod jobs;
mod policy;
mod read_record;
mod refusals;
mod registry;
mod released;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use scryer_application::AppUseCase;
use scryer_application::optical::OpticalEjectCode;
use scryer_application::transcoding::started_workers::{self, StartedWorker, WorkerStream};
use scryer_application::transcoding::trials::{TrialStop, TrialUnavailable};
use scryer_application::transcoding::workers::{
    self, LiveTranscodeWorker, TranscodeWorkerConnections,
};
use scryer_transcode_link::Identity;
use scryer_transcode_link::accept::{ServeLimits, serve, serve_one};
use scryer_transcode_link::enrol::Enrolment;
use scryer_transcode_link::log::LogIntake;
use scryer_transcode_link::messages::Push;
use tokio::net::TcpListener;
use tracing::{info, warn};

pub use assemble::MatroskaJoinAssembler;
pub use config::{LINK_ADDRESS_ENV, LINK_BIND_ENV, LinkConfig, LinkConfigError};
/// The pass spec a worker runs, as the link sends it.
pub use scryer_transcode_command as command;
/// The link crate, and the h2 and bytes it speaks, for a caller that drives
/// a worker's side against this listener.
pub use scryer_transcode_link as link;
pub use {bytes, h2};

use handler::LinkHandler;
use jobs::LinkJobs;
use policy::{LinkPolicy, StartedPolicy};
use registry::Registry;

/// Where workers reach Scryer, known once the link listens.
struct Endpoint {
    address: String,
    fingerprint: String,
}

/// What serving one more connection needs, kept once the link starts.
struct Serving {
    app: AppUseCase,
    identity: Arc<Identity>,
    handler: Arc<LinkHandler>,
    limits: ServeLimits,
}

/// The worker link: its live connections, and the listener once started.
/// Built before the use cases, which hold it as their
/// [`TranscodeWorkerConnections`]; started once they exist.
pub struct TranscodeLink {
    registry: Arc<Registry>,
    logs: Arc<LogIntake>,
    jobs: Arc<LinkJobs>,
    endpoint: OnceLock<Endpoint>,
    serving: OnceLock<Serving>,
}

impl Default for TranscodeLink {
    fn default() -> Self {
        Self::new()
    }
}

impl TranscodeLink {
    /// The connected workers whose check-in `offers` a use of their
    /// `preview` resource, by worker id.
    fn preview_resource_workers(
        &self,
        offers: impl Fn(&scryer_transcode_link::checkin::CheckIn) -> bool,
    ) -> Vec<String> {
        let mut workers: Vec<String> = self
            .registry
            .preview_check_ins()
            .into_iter()
            .filter(|(_, check_in)| offers(check_in))
            .map(|(worker, _)| worker)
            .collect();
        workers.sort_unstable();
        workers
    }

    pub fn new() -> Self {
        let registry = Arc::new(Registry::default());
        Self {
            jobs: Arc::new(LinkJobs::new(registry.clone(), None)),
            registry,
            logs: Arc::new(LogIntake::default()),
            endpoint: OnceLock::new(),
            serving: OnceLock::new(),
        }
    }

    /// Serve jobs, uploading their pieces under `root`: one folder per job.
    /// Without it no job is given to a worker.
    pub fn with_scratch(mut self, root: PathBuf) -> Self {
        self.jobs = Arc::new(LinkJobs::new(self.registry.clone(), Some(root)));
        self
    }

    /// Load or create Scryer's link identity, bind `config.bind` and serve
    /// until the listener fails. Returns once the link listens, with the
    /// future that serves it; a bind or identity failure is returned and
    /// the link stays off.
    pub async fn start(
        self: &Arc<Self>,
        app: AppUseCase,
        config: &LinkConfig,
    ) -> Result<impl Future<Output = ()> + Send + 'static, String> {
        let listener = TcpListener::bind(config.bind)
            .await
            .map_err(|error| format!("could not listen on {}: {error}", config.bind))?;
        self.start_on(
            app,
            listener,
            config.address.clone(),
            ServeLimits::default(),
        )
        .await
    }

    /// [`TranscodeLink::start`] on a listener already bound, with the given
    /// limits.
    pub async fn start_on(
        self: &Arc<Self>,
        app: AppUseCase,
        listener: TcpListener,
        address: String,
        limits: ServeLimits,
    ) -> Result<impl Future<Output = ()> + Send + 'static, String> {
        let (identity, handler) = self.prepare(app.clone(), limits).await?;
        let fingerprint = identity.fingerprint();
        let local: Option<SocketAddr> = listener.local_addr().ok();
        if self
            .endpoint
            .set(Endpoint {
                address,
                fingerprint: fingerprint.clone(),
            })
            .is_err()
        {
            return Err("the worker link is already started".to_string());
        }
        info!(
            listening = ?local,
            fingerprint = %fingerprint,
            "the transcode worker link is listening"
        );
        let policy = Arc::new(LinkPolicy::new(app, self.registry.clone()));
        Ok(async move {
            serve(listener, identity, policy, limits, handler).await;
            warn!("the transcode worker link stopped accepting connections");
        })
    }

    /// Make the link ready for the workers Scryer starts itself, without
    /// listening: they reach it over their own streams, not the network.
    /// Enrolled workers need [`TranscodeLink::start`] as well.
    pub async fn start_for_started_workers(
        self: &Arc<Self>,
        app: AppUseCase,
    ) -> Result<(), String> {
        self.prepare(app, ServeLimits::default()).await.map(|_| ())
    }

    /// Load or create Scryer's link identity and keep what serving a
    /// worker needs. The first call decides it; a later one returns the
    /// same identity.
    async fn prepare(
        &self,
        app: AppUseCase,
        limits: ServeLimits,
    ) -> Result<(Arc<Identity>, Arc<LinkHandler>), String> {
        if let Some(serving) = self.serving.get() {
            return Ok((serving.identity.clone(), serving.handler.clone()));
        }
        let seed = app
            .transcode_link_identity_seed()
            .await
            .map_err(|error| format!("could not load the link identity: {error}"))?;
        self.jobs.set_sink(Arc::new(app.clone()));
        let serving = self.serving.get_or_init(|| Serving {
            identity: Arc::new(Identity::from_seed(seed)),
            handler: Arc::new(LinkHandler::new(
                app.clone(),
                self.registry.clone(),
                self.logs.clone(),
                self.jobs.clone(),
            )),
            app,
            limits,
        });
        Ok((serving.identity.clone(), serving.handler.clone()))
    }

    /// The fingerprint of Scryer's link key, once the link listens.
    pub fn fingerprint(&self) -> Option<&str> {
        self.endpoint
            .get()
            .map(|endpoint| endpoint.fingerprint.as_str())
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

    fn enrolment_string(&self, token: &str) -> Option<String> {
        let endpoint = self.endpoint.get()?;
        Some(
            Enrolment {
                address: endpoint.address.clone(),
                fingerprint: endpoint.fingerprint.clone(),
                token: token.to_string(),
            }
            .encode(),
        )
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
    ) -> Result<Vec<u8>, scryer_application::optical::refusal::DriveRequestError> {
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
    ) -> Result<
        scryer_application::optical::early_menu::FetchedMenu,
        scryer_application::optical::OpticalMenuFetch,
    > {
        self.jobs
            .optical_menu_clips(worker_id, job_id, drive_id, generation, fingerprint)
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

    fn preview_workers(&self) -> Vec<String> {
        self.preview_resource_workers(|check_in| check_in.previews)
    }

    fn menu_text_workers(&self) -> Vec<String> {
        self.preview_resource_workers(|check_in| check_in.menu_text)
    }

    fn menu_frame_workers(&self) -> Vec<String> {
        self.preview_resource_workers(|check_in| check_in.menu_text && check_in.menu_frames)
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
    ) -> scryer_application::AppResult<()> {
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
        reason.code(),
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
