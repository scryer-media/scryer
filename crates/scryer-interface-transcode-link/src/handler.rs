//! The requests a connected worker makes.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use bytes::Bytes;
use chrono::{DateTime, Utc};
use h2::server::SendResponse;
use scryer_application::AppUseCase;
use scryer_application::transcoding::worker_logs::WorkerLogSource;
use scryer_application::transcoding::workers::WorkerProtocolRange;
use scryer_application::transcoding::workers::metrics::set_connected_workers;
use scryer_transcode_link::accept::{
    Authorized, BoxFuture, Closer, Handler, UploadLease, take_worker_report,
};
use scryer_transcode_link::api::{
    CRC_HEADER, KEEP_FROM_HEADER, MAX_JSON_BODY, MAX_UPLOAD_BLOCK, REASON_HEADER, RECEIVED_HEADER,
    Route, Target, crc_header_value, parse_crc_header,
};
use scryer_transcode_link::body::{read_body, send_all};
use scryer_transcode_link::checkin::{
    CheckIn, Heartbeat, JobState, MAX_CHECKIN, MAX_HEARTBEAT, Status, StatusSeq,
};
use scryer_transcode_link::chunks::{CHUNK_HASH_HEADER, Hash, parse_hash_header};
use scryer_transcode_link::handshake::Accepted;
use scryer_transcode_link::log::{LogIntake, MAX_BATCH_BYTES};
use scryer_transcode_link::messages::{
    MAX_REPORT, MAX_UPLOAD_FINISH, Notice, NoticeReader, PassReport, Push, UploadFinish,
    encode_push,
};
use scryer_transcode_link::metrics::MetricsSnapshot;
use scryer_transcode_link::park::{MAX_PARK_REPORT, ParkReport};
use scryer_transcode_link::{ErrorKind, LinkError};
use tracing::{debug, info, warn};

use crate::convert;
use crate::jobs::{LinkJobs, is_direct, worker_refusal};
use crate::registry::{ConnectionId, Heard, Known, Registry, StatusAt};

pub struct LinkHandler {
    app: AppUseCase,
    registry: Arc<Registry>,
    logs: Arc<LogIntake>,
    jobs: Arc<LinkJobs>,
}

impl LinkHandler {
    pub fn new(
        app: AppUseCase,
        registry: Arc<Registry>,
        logs: Arc<LogIntake>,
        jobs: Arc<LinkJobs>,
    ) -> Self {
        Self {
            app,
            registry,
            logs,
            jobs,
        }
    }
}

fn connection_id(accepted: &Accepted) -> ConnectionId {
    std::ptr::from_ref(accepted) as usize
}

/// An answer with no body.
fn answer(respond: &mut SendResponse<Bytes>, status: u16, reason: Option<&str>) {
    let mut builder = http::Response::builder().status(status);
    if let Some(reason) = reason {
        builder = builder.header(REASON_HEADER, reason);
    }
    if let Ok(response) = builder.body(()) {
        let _ = respond.send_response(response, true);
    }
}

/// A refusal carrying the error's code. A 4xx tells the worker not to send
/// the same request again; a store that could not answer is a 503.
fn refuse(respond: &mut SendResponse<Bytes>, error: &LinkError) {
    answer(respond, refusal_status(error.kind()), Some(error.code()));
}

fn refusal_status(kind: ErrorKind) -> u16 {
    match kind {
        ErrorKind::LeaseUnknown => 404,
        ErrorKind::WorkerRevoked => 403,
        ErrorKind::BodyTooLarge | ErrorKind::UploadQuota | ErrorKind::LogQuota => 413,
        ErrorKind::UploadOffset
        | ErrorKind::UploadMismatch
        | ErrorKind::UploadCommitted
        | ErrorKind::ChunkMismatch
        | ErrorKind::UploadIncomplete => 409,
        // Not a 5xx, which says "send it again": the disk does not get
        // better by being asked again.
        ErrorKind::StoreFull | ErrorKind::StoreFailed => 422,
        ErrorKind::LogRate => 429,
        // A file Scryer could not read or write: the worker sends it again.
        ErrorKind::Busy | ErrorKind::Io => 503,
        _ => 400,
    }
}

/// A 200 carrying `body` and its CRC64-NVMe.
async fn with_body(respond: &mut SendResponse<Bytes>, crc: u64, body: Bytes) {
    let response = http::Response::builder()
        .status(200)
        .header(CRC_HEADER, crc_header_value(crc))
        .body(());
    let Ok(response) = response else {
        return;
    };
    let Ok(mut stream) = respond.send_response(response, body.is_empty()) else {
        return;
    };
    if !body.is_empty() {
        let _ = send_all(&mut stream, body, true).await;
    }
}

/// The checksums a request's headers give its body: the CRC64-NVMe of a
/// block, the BLAKE3 of a chunk.
struct Sent {
    crc: Option<u64>,
    chunk_hash: Option<Hash>,
}

impl Sent {
    fn of(headers: &http::HeaderMap) -> Self {
        let value = |name: &str| headers.get(name).map(http::HeaderValue::as_bytes);
        Self {
            crc: value(CRC_HEADER).and_then(parse_crc_header),
            chunk_hash: value(CHUNK_HASH_HEADER).and_then(parse_hash_header),
        }
    }
}

/// The upload a request asks about, kept for its refusal's log line: a
/// refused request has no lease to name it by.
struct UploadAsked {
    job: String,
    target: Target,
    finish: bool,
}

impl UploadAsked {
    fn of(route: &Route) -> Option<Self> {
        let (job, target, finish) = match route {
            Route::UploadBlock { job, target, .. }
            | Route::HeldChunks { job, target, .. }
            | Route::UploadChunk { job, target, .. } => (job, *target, false),
            Route::UploadFinish { job, target } => (job, *target, true),
            _ => return None,
        };
        Some(Self {
            job: job.clone(),
            target,
            finish,
        })
    }
}

fn ended() -> LinkError {
    LinkError::new(
        ErrorKind::WorkerRevoked,
        "the worker was revoked or removed",
    )
}

fn busy() -> LinkError {
    LinkError::new(ErrorKind::Busy, "the worker store could not take this")
}

impl Handler for LinkHandler {
    fn opened(&self, accepted: &Accepted, peer: &str, closer: Closer) {
        let opened = self.registry.open(
            connection_id(accepted),
            &accepted.worker_id,
            closer,
            Utc::now(),
        );
        match opened {
            Some(known) => info!(
                worker_id = %known.worker_id,
                peer = %peer,
                protocol = accepted.protocol,
                enrolled_now = accepted.enrolled_now,
                "a transcode worker connected"
            ),
            None => debug!(peer = %peer, "closed a connection from a revoked transcode worker"),
        }
        set_connected_workers(self.registry.connected_workers());
        self.app.transcode_workers_changed();
    }

    fn request(
        self: Arc<Self>,
        who: Arc<Accepted>,
        request: http::Request<h2::RecvStream>,
        mut respond: SendResponse<Bytes>,
    ) -> BoxFuture {
        Box::pin(async move {
            let path = request
                .uri()
                .path_and_query()
                .map(|path| path.as_str().to_string())
                .unwrap_or_default();
            let route = match Route::parse(request.method().as_str(), &path) {
                Ok(route) => route,
                Err(error) => return refuse(&mut respond, &error),
            };
            let id = connection_id(&who);
            let Some(worker) = self.registry.worker(id) else {
                return refuse(&mut respond, &ended());
            };
            let sent = Sent::of(request.headers());
            let mut body = request.into_body();
            let result = match route {
                Route::CheckIn => {
                    let paused = self.app.transcode_worker_paused(&worker.worker_id);
                    let taken = self.check_in(id, &who, &worker, &mut body).await;
                    self.status_taken(&worker, paused, &taken).await;
                    taken
                }
                Route::Heartbeat => {
                    let paused = self.app.transcode_worker_paused(&worker.worker_id);
                    let taken = self.heartbeat(id, &mut body).await;
                    self.status_taken(&worker, paused, &taken).await;
                    taken
                }
                Route::Log => self.log(&who, &worker, &mut body).await,
                Route::Park { job } => self.park(&worker, &job, &mut body).await,
                Route::Metrics => take_worker_report(&*self, &who, &Authorized::Metrics, &mut body)
                    .await
                    .unwrap_or(Ok(())),
                Route::Control => return self.control(id, &worker, body, respond).await,
                // Nothing below reaches a job except through the worker's lease.
                Route::Read { .. }
                | Route::UploadBlock { .. }
                | Route::UploadFinish { .. }
                | Route::HeldChunks { .. }
                | Route::UploadChunk { .. }
                | Route::Crcs { .. }
                | Route::Report { .. }
                | Route::KeyFile { .. } => {
                    let asked = UploadAsked::of(&route);
                    let reported = match &route {
                        Route::Report { job, run } => Some((job.clone(), *run)),
                        _ => None,
                    };
                    match self.jobs.leases().authorize(&worker.worker_id, route) {
                        Ok(authorized) => {
                            let job = match &authorized {
                                Authorized::UploadBlock { upload, .. }
                                | Authorized::UploadFinish { upload }
                                    if is_direct(upload.target()) =>
                                {
                                    Some(upload.job())
                                }
                                Authorized::Report { pass } => Some(pass.job()),
                                _ => None,
                            };
                            if job.is_some_and(|job| self.jobs.wrong_navigation_connection(id, job))
                            {
                                let error = ended();
                                self.log_refused(&worker.worker_id, asked.as_ref(), &error);
                                return refuse(&mut respond, &error);
                            }
                            return self
                                .job_route(id, &worker, authorized, sent, body, respond)
                                .await;
                        }
                        Err(error) => {
                            if let Some((job, run)) = &reported {
                                self.stopped_report(&worker, job, *run, &mut body).await;
                            }
                            self.log_refused(&worker.worker_id, asked.as_ref(), &error);
                            Err(error)
                        }
                    }
                }
            };
            match result {
                Ok(()) => answer(&mut respond, 204, None),
                Err(error) => refuse(&mut respond, &error),
            }
        })
    }

    /// Park reports are taken by [`LinkHandler::park`], which answers once
    /// the report is stored; this hook is not reached.
    fn parked(&self, _who: &Accepted, _report: ParkReport) -> Result<(), LinkError> {
        Err(LinkError::new(
            ErrorKind::Protocol,
            "park reports are taken on their own route",
        ))
    }

    fn metrics(&self, who: &Accepted, snapshot: MetricsSnapshot) -> Result<(), LinkError> {
        let Some(worker) = self.registry.worker(connection_id(who)) else {
            return Err(ended());
        };
        self.app.ingest_transcode_worker_metrics(
            &worker.worker_id,
            convert::metrics_snapshot(snapshot),
        );
        Ok(())
    }

    fn closed(&self, accepted: &Accepted) {
        let closed = self.registry.close(connection_id(accepted));
        self.jobs.disconnect_navigation(connection_id(accepted));
        set_connected_workers(self.registry.connected_workers());
        self.app.transcode_workers_changed();
        let Some((worker_id, last_seen)) = closed else {
            return;
        };
        debug!(worker_id = %worker_id, "a transcode worker disconnected");
        let app = self.app.clone();
        let registry = self.registry.clone();
        tokio::spawn(async move {
            write_seen(&app, &registry, &worker_id, last_seen).await;
        });
    }
}

async fn write_seen(app: &AppUseCase, registry: &Registry, worker_id: &str, at: DateTime<Utc>) {
    if let Err(error) = app.record_transcode_worker_heartbeat(worker_id, at).await {
        warn!(worker_id = %worker_id, error = %error, "could not record a transcode worker's heartbeat");
        registry.write_failed(worker_id);
    }
}

impl LinkHandler {
    /// Log an upload request refused before it reached a lease.
    fn log_refused(&self, worker_id: &str, asked: Option<&UploadAsked>, error: &LinkError) {
        match asked {
            Some(asked) if asked.finish => {
                self.jobs
                    .refusals()
                    .finish(worker_id, &asked.job, asked.target, None, error);
            }
            Some(asked) => {
                self.jobs
                    .refusals()
                    .block(worker_id, &asked.job, asked.target, error);
            }
            None => {}
        }
    }

    async fn check_in(
        &self,
        id: ConnectionId,
        who: &Accepted,
        worker: &Known,
        body: &mut h2::RecvStream,
    ) -> Result<(), LinkError> {
        let bytes = read_body(body, MAX_CHECKIN).await?;
        let check_in = CheckIn::decode_for(&bytes, who)?;
        let seq = check_in.status.seq;
        let Some(at) = self.registry.check_in_arrived(id, seq, Utc::now()) else {
            debug!(worker_id = %worker.worker_id, seq = seq.0, "a check-in came after a later one and was dropped");
            return self.registry.worker(id).map(|_| ()).ok_or_else(ended);
        };
        // First, so the drives are never seen without what reads them.
        self.registry.note_disc_and_menu_work(id, &check_in);
        self.registry
            .note_started(id, check_in.status.uptime_s, Utc::now());
        self.registry.note_optical(
            id,
            check_in.optical_off,
            check_in.optical.clone(),
            &check_in.ffmpeg,
        );
        self.registry.note_held_jobs(id, &check_in.status);
        self.app
            .transcode_optical_drives_reported(&worker.worker_id);
        self.offer_key_files(id).await;
        self.jobs.offer_released(id).await;
        self.offer_makemkv_key(id).await;
        // The key files the worker already holds, so a reconnect knows them
        // before its next notice.
        if let Some(ids) = check_in.key_files_held.clone() {
            self.registry.key_files_held(id, ids);
        }
        let record = convert::check_in(&check_in);
        if !record.is_probing() {
            self.app.transcode_worker_probed(&worker.worker_id);
        }
        let version = check_in.worker_version.to_string();
        let protocol = WorkerProtocolRange {
            current: i64::from(check_in.protocol.current),
            min: i64::from(check_in.protocol.min),
        };
        let capabilities = convert::capabilities(&check_in);
        let digest =
            blake3::hash(format!("{version}|{protocol:?}|{record:?}|{capabilities:?}").as_bytes());
        let status = convert::live_status(&check_in.status);
        let Some(worker_id) =
            self.registry
                .check_in(id, seq, digest, status, check_in.trials, Utc::now())
        else {
            return if self.registry.worker(id).is_some() {
                self.app.transcode_workers_changed();
                self.reconcile_parked(id, at, &check_in.status).await;
                self.settle(&worker.worker_id, at, &check_in.status).await;
                Ok(())
            } else {
                Err(ended())
            };
        };
        if let Err(error) = self
            .app
            .record_transcode_worker_check_in(
                &worker_id,
                Some(&version),
                Some(protocol),
                None,
                record,
            )
            .await
        {
            warn!(worker_id = %worker_id, error = %error, "could not record a transcode worker's check-in");
            self.registry.write_failed(&worker_id);
            return Err(busy());
        }
        if let Err(error) = self
            .app
            .record_transcode_worker_capabilities(&worker_id, capabilities)
            .await
        {
            warn!(worker_id = %worker_id, error = %error, "could not record a transcode worker's capabilities");
            self.registry.write_failed(&worker_id);
            return Err(busy());
        }
        debug!(worker_id = %worker.worker_id, "a transcode worker checked in");
        self.reconcile_parked(id, at, &check_in.status).await;
        self.settle(&worker.worker_id, at, &check_in.status).await;
        Ok(())
    }

    /// Give out what waited for `worker` once the status it sent, if that was
    /// taken, no longer says it is paused; `was_paused` is what was known of
    /// it before.
    async fn status_taken(&self, worker: &Known, was_paused: bool, taken: &Result<(), LinkError>) {
        if taken.is_ok() {
            self.app
                .transcode_worker_status_taken(&worker.worker_id, was_paused)
                .await;
        }
    }

    /// Read the report of a job its worker was told to stop, whose lease is
    /// over: what its pass found of the source is kept, and the report is
    /// refused as any other without a lease. No other body is read.
    async fn stopped_report(&self, worker: &Known, job: &str, run: u32, body: &mut h2::RecvStream) {
        if !self.jobs.was_stopped(&worker.worker_id, job, run) {
            return;
        }
        let report = read_body(body, MAX_REPORT)
            .await
            .and_then(|bytes| PassReport::decode(&bytes));
        if let Ok(report) = report {
            self.jobs
                .stopped_report(&self.app, &worker.worker_id, job, run, &report)
                .await;
        }
    }

    async fn heartbeat(
        &self,
        id: ConnectionId,
        body: &mut h2::RecvStream,
    ) -> Result<(), LinkError> {
        let bytes = read_body(body, MAX_HEARTBEAT).await?;
        let heartbeat = Heartbeat::decode(&bytes)?;
        let now = Utc::now();
        let status = convert::live_status(&heartbeat.status);
        let seq = heartbeat.status.seq;
        let heard = self.registry.heartbeat(id, seq, status, now);
        if matches!(heard, Heard::Taken { changed: true, .. }) {
            self.app.transcode_workers_changed();
        }
        if self.registry.worker(id).is_none() {
            return Err(ended());
        }
        let at = match heard {
            Heard::Taken { at, .. } => at,
            Heard::Stale => {
                debug!(
                    seq = seq.0,
                    "a worker's status came after a later one and was dropped"
                );
                return Ok(());
            }
            Heard::Ended => return Err(ended()),
        };
        let freed = self.registry.note_held_jobs(id, &heartbeat.status);
        self.reconcile_parked(id, at, &heartbeat.status).await;
        if let Some(worker) = self.registry.worker(id) {
            if freed {
                self.app
                    .transcode_optical_drives_reported(&worker.worker_id);
            }
            self.settle(&worker.worker_id, at, &heartbeat.status).await;
        }
        Ok(())
    }

    /// Settle retained runs after reconnect and release resource holds on status.
    ///
    /// A held entry in a state this core does not know names no job, so it
    /// is skipped. While one is there, an expected job the status does not
    /// show running is not settled from it: it may be that entry.
    ///
    /// `at` is the status's place among the worker's. One a later status
    /// overtook settles nothing: the later one does.
    async fn settle(&self, worker_id: &str, at: StatusAt, status: &Status) {
        if self.registry.overtaken(worker_id, at) {
            return;
        }
        let unknown = matches!(status.job, JobState::Unknown)
            || status
                .held_jobs()
                .iter()
                .any(|job| matches!(job, JobState::Unknown));
        let watch = self.jobs.take_hold_watch(worker_id);
        let expected = self.jobs.take_settle(worker_id, at, |id, run| {
            status.held_jobs().iter().any(|held| {
                matches!(held, JobState::Running { job, run: shown } if job == id && *shown == Some(run))
            })
        });
        if !watch && expected.is_none() {
            return;
        }
        let mut running: Vec<_> = status
            .held_jobs()
            .iter()
            .filter_map(|job| match job {
                JobState::Running { job, run } => Some((job.as_str(), *run)),
                _ => None,
            })
            .collect();
        let encoder_idle = matches!(status.job, JobState::Idle);
        if watch
            && self
                .app
                .transcode_worker_still_held(worker_id, &running, encoder_idle)
                .await
        {
            self.jobs.watch_holds(worker_id);
        }
        let Some(mut expected) = expected else {
            return;
        };
        if unknown {
            let shown: HashSet<&str> = running.iter().map(|(job, _)| *job).collect();
            let unsure: Vec<(String, u32)> = expected
                .iter()
                .filter(|(job, _)| !shown.contains(job.as_str()))
                .map(|(job, run)| (job.clone(), *run))
                .collect();
            for (job, _) in &unsure {
                expected.remove(job);
            }
            if !unsure.is_empty() {
                self.jobs.settle_later(worker_id, unsure);
            }
        }
        self.jobs
            .filter_settlement(worker_id, &expected, &mut running);
        match self
            .app
            .transcode_worker_status(worker_id, &expected, &running, encoder_idle)
            .await
        {
            Ok(answers) => {
                for answer in answers {
                    self.jobs.act(worker_id, answer);
                }
            }
            Err(error) => {
                warn!(worker_id, error = %error, "could not settle a transcode worker's jobs");
                self.jobs.settle_later(worker_id, expected);
            }
        }
    }

    /// A notice from the worker's control stream.
    async fn notice(&self, id: ConnectionId, worker_id: &str, notice: Notice) {
        match notice {
            Notice::JobRefused { job, reason, held } => {
                if self.jobs.refuse_navigation(id, &job, reason) {
                    return;
                }
                let watch = matches!(
                    reason,
                    scryer_transcode_link::messages::JobRefusal::WorkerHoldsAnother
                );
                if let Err(error) = self
                    .app
                    .transcode_job_refused_by_worker(worker_id, &job, worker_refusal(reason, held))
                    .await
                {
                    warn!(worker_id, job_id = %job, error = %error, "could not record a transcode job its worker refused");
                }
                if watch {
                    self.jobs.watch_holds(worker_id);
                }
                self.jobs.end(worker_id, &job);
            }
            Notice::PassProgress {
                job,
                run,
                encoded_us,
                read_bytes,
                total_bytes,
                reader_phase,
                reader,
            } => {
                let said = read_bytes
                    .zip(total_bytes)
                    .map(|(read_bytes, total_bytes)| {
                        convert::disc_progress(read_bytes, total_bytes, reader_phase, reader)
                    });
                if scryer_application::optical::is_navigation_job(&job) {
                    // Progress that is not the menu's says its read is over.
                    self.app
                        .optical_menu_fetch_progress(worker_id, &job, convert::menu_progress(said))
                        .await;
                    return;
                }
                match said {
                    Some(convert::DiscProgress::Reader(progress)) => {
                        self.app
                            .optical_reader_progress(worker_id, &job, run, progress)
                            .await;
                    }
                    // A read's own files are all read by then.
                    Some(convert::DiscProgress::Menu(_)) => {}
                    None => {
                        self.app
                            .transcode_job_encoded_progress(worker_id, &job, run, encoded_us)
                            .await;
                    }
                }
            }
            Notice::TrialEnded { trial, end } => {
                if !self.registry.trial_ended(id, &trial, end) {
                    debug!(worker_id, trial_id = %trial, "a transcode worker ended a trial nothing waits for");
                }
            }
            Notice::Ejected {
                request,
                ok,
                reason,
            } => {
                let outcome = if ok {
                    Ok(())
                } else {
                    Err(convert::eject_code(reason.as_ref()))
                };
                if !self.registry.ejected(id, &request, outcome) {
                    debug!(worker_id, request = %request, "a transcode worker ejected a disc nothing waits for");
                }
            }
            Notice::KeyFilesHeld { ids } => self.registry.key_files_held(id, ids),
            Notice::Unknown => {}
        }
    }

    /// Announce the operator's key files on connection `id`, when its
    /// worker reports drives or was handed some before.
    async fn offer_key_files(&self, id: ConnectionId) {
        if !self.registry.may_hold_key_files(id) {
            // A grant an earlier connection left goes with it.
            self.registry.forget_key_files(self.jobs.leases(), id);
            return;
        }
        match self.app.optical_key_file_offer().await {
            Ok((files, disabled)) => {
                self.registry
                    .announce_key_files(self.jobs.leases(), &files, &disabled, Some(id));
            }
            Err(error) => {
                warn!(error = %error, "could not read the key files handed to workers");
            }
        }
    }

    fn chunk_refused(&self, worker_id: &str, upload: &UploadLease, error: &LinkError) {
        self.jobs
            .refusals()
            .block(worker_id, upload.job(), upload.target(), error);
    }

    /// Hand the operator's MakeMKV registration key to connection `id`'s
    /// worker, or withdraw it, when its last check-in says it takes one.
    async fn offer_makemkv_key(&self, id: ConnectionId) {
        if !self.registry.takes_makemkv_key(id) {
            return;
        }
        match self.app.optical_makemkv_key_offer().await {
            Ok(offer) => self.registry.announce_makemkv_key(&offer, Some(id)),
            Err(error) => {
                warn!(error = %error, "could not read the MakeMKV key handed to workers");
            }
        }
    }

    /// A request on a job the worker holds a lease on.
    async fn job_route(
        &self,
        id: ConnectionId,
        worker: &Known,
        authorized: Authorized,
        sent: Sent,
        mut body: h2::RecvStream,
        mut respond: SendResponse<Bytes>,
    ) {
        let worker_id = worker.worker_id.as_str();
        let result = match authorized {
            Authorized::Read {
                source,
                offset,
                length,
            } => match self
                .jobs
                .read(&self.app, worker_id, &source, offset, length)
                .await
            {
                Ok((data, crc)) => return with_body(&mut respond, crc, data).await,
                Err(error) => Err(error),
            },
            Authorized::KeyFile { id, offset, length } => {
                match self
                    .app
                    .read_optical_key_file(worker_id, &id, offset, length)
                    .await
                {
                    Ok(data) => {
                        let crc = scryer_transcode_link::crc64(&data);
                        return with_body(&mut respond, crc, Bytes::from(data)).await;
                    }
                    Err(error) => {
                        warn!(worker_id, error = %error, "could not read a key file for a worker");
                        Err(LinkError::new(
                            ErrorKind::LeaseUnknown,
                            "the key file is no longer handed to this worker",
                        ))
                    }
                }
            }
            Authorized::Crcs { source } => match read_body(&mut body, MAX_JSON_BODY).await {
                Ok(query) => match self.jobs.crcs(worker_id, &source, &query) {
                    Ok(answer) => {
                        let crc = scryer_transcode_link::crc64(&answer);
                        return with_body(&mut respond, crc, answer).await;
                    }
                    Err(error) => Err(error),
                },
                Err(error) => Err(error),
            },
            Authorized::UploadBlock { upload, offset } => {
                let data = match read_body(&mut body, MAX_UPLOAD_BLOCK).await {
                    Ok(data) => data,
                    Err(error) => {
                        self.jobs.refusals().block(
                            worker_id,
                            upload.job(),
                            upload.target(),
                            &error,
                        );
                        return refuse(&mut respond, &error);
                    }
                };
                match self
                    .jobs
                    .upload_block(&self.app, worker_id, &upload, offset, data, sent.crc)
                    .await
                {
                    Ok(()) => Ok(()),
                    Err(refusal) => {
                        self.jobs.refusals().block(
                            worker_id,
                            upload.job(),
                            upload.target(),
                            &refusal.error,
                        );
                        // The bytes held in order go back beside the refusal,
                        // so a worker resending after a lost answer goes on
                        // from there.
                        if let Some(received) = refusal.received {
                            let response = http::Response::builder()
                                .status(409)
                                .header(REASON_HEADER, refusal.error.code())
                                .header(RECEIVED_HEADER, received.to_string())
                                .body(());
                            if let Ok(response) = response {
                                let _ = respond.send_response(response, true);
                            }
                            return;
                        }
                        Err(refusal.error)
                    }
                }
            }
            Authorized::UploadFinish { upload } => {
                let finish = match read_body(&mut body, MAX_UPLOAD_FINISH)
                    .await
                    .and_then(|bytes| UploadFinish::decode(&bytes))
                {
                    Ok(finish) => finish,
                    Err(error) => {
                        self.jobs.refusals().finish(
                            worker_id,
                            upload.job(),
                            upload.target(),
                            None,
                            &error,
                        );
                        return refuse(&mut respond, &error);
                    }
                };
                let size = finish.size;
                let finished = self
                    .jobs
                    .finish(&self.app, worker_id, &upload, finish)
                    .await;
                self.jobs.refusals().finished(
                    worker_id,
                    upload.job(),
                    upload.target(),
                    finished.is_ok(),
                );
                match finished {
                    Ok(keep_from) => {
                        let response = http::Response::builder()
                            .status(204)
                            .header(KEEP_FROM_HEADER, keep_from.to_string())
                            .body(());
                        if let Ok(response) = response {
                            let _ = respond.send_response(response, true);
                        }
                        return;
                    }
                    Err(error) => {
                        self.jobs.refusals().finish(
                            worker_id,
                            upload.job(),
                            upload.target(),
                            Some(size),
                            &error,
                        );
                        Err(error)
                    }
                }
            }
            Authorized::Report { pass } => {
                match read_body(&mut body, MAX_REPORT)
                    .await
                    .and_then(|bytes| PassReport::decode(&bytes))
                {
                    Ok(report) => {
                        let let_go = self.registry.status_at(id, report.last_status);
                        self.jobs
                            .report(&self.app, worker_id, &pass, report, let_go)
                            .await
                    }
                    Err(error) => Err(error),
                }
            }
            Authorized::HeldChunks { file, from, count } => {
                match self.jobs.held_chunks(worker_id, &file, from, count).await {
                    Ok(window) => {
                        let crc = scryer_transcode_link::crc64(&window);
                        return with_body(&mut respond, crc, window).await;
                    }
                    Err(error) => {
                        self.chunk_refused(worker_id, file.upload(), &error);
                        Err(error)
                    }
                }
            }
            Authorized::UploadChunk { file, index } => {
                let stored = match read_body(&mut body, MAX_UPLOAD_BLOCK).await {
                    Ok(data) => match sent.chunk_hash {
                        Some(hash) => {
                            self.jobs
                                .upload_chunk(worker_id, &file, index, hash, data)
                                .await
                        }
                        None => Err(LinkError::new(
                            ErrorKind::Protocol,
                            "a chunk without its hash",
                        )),
                    },
                    Err(error) => Err(error),
                };
                if let Err(error) = &stored {
                    self.chunk_refused(worker_id, file.upload(), error);
                }
                stored
            }
            Authorized::FinishChunks { upload } => {
                let mut size = None;
                let finished = match read_body(&mut body, MAX_UPLOAD_FINISH)
                    .await
                    .and_then(|bytes| UploadFinish::decode(&bytes))
                {
                    Ok(finish) => {
                        size = Some(finish.size);
                        self.jobs
                            .finish_chunks(&self.app, worker_id, &upload, finish)
                            .await
                    }
                    Err(error) => Err(error),
                };
                self.jobs.refusals().finished(
                    worker_id,
                    upload.job(),
                    upload.target(),
                    finished.is_ok(),
                );
                if let Err(error) = &finished {
                    self.jobs.refusals().finish(
                        worker_id,
                        upload.job(),
                        upload.target(),
                        size,
                        error,
                    );
                }
                finished
            }
            // Only job routes are sent here.
            Authorized::CheckIn
            | Authorized::Heartbeat
            | Authorized::Log
            | Authorized::Control
            | Authorized::Park { .. }
            | Authorized::Metrics => Err(LinkError::new(ErrorKind::Protocol, "not a job route")),
        };
        match result {
            Ok(()) => answer(&mut respond, 204, None),
            Err(error) => refuse(&mut respond, &error),
        }
    }

    /// Compare the parked jobs the worker lists with the ones Scryer holds,
    /// when the list changed since it was last compared. Released jobs it
    /// still lists are pushed again. A failure is logged and retried at the
    /// next beat; it does not fail the beat.
    async fn reconcile_parked(&self, id: ConnectionId, at: StatusAt, status: &Status) {
        if self
            .registry
            .worker(id)
            .is_some_and(|worker| self.registry.overtaken(&worker.worker_id, at))
        {
            return;
        }
        let mut listed = status.parked_jobs.clone();
        listed.sort();
        listed.dedup();
        let digest = blake3::hash(listed.join("\n").as_bytes());
        let Some(worker_id) = self.registry.parked_list(id, digest) else {
            return;
        };
        match self
            .app
            .reconcile_transcode_worker_parked_jobs(&worker_id, &listed)
            .await
        {
            Ok(release_again) => {
                for job in release_again {
                    if !self.registry.push(&worker_id, &Push::ReleaseParked { job }) {
                        // No open control stream took it: try at the next beat.
                        self.registry.parked_stale(&worker_id);
                    }
                }
            }
            Err(error) => {
                warn!(worker_id = %worker_id, error = %error, "could not compare a transcode worker's parked jobs");
                self.registry.parked_stale(&worker_id);
            }
        }
        // A later list may have been compared meanwhile, before this one:
        // the next beat compares again.
        if self.registry.overtaken(&worker_id, at) {
            self.registry.parked_stale(&worker_id);
        }
    }

    /// A parked job, answered once it is stored so a worker that hears
    /// nothing back sends it again. The same report again is answered the
    /// same way and changes nothing.
    async fn park(
        &self,
        worker: &Known,
        job: &str,
        body: &mut h2::RecvStream,
    ) -> Result<(), LinkError> {
        let report = ParkReport::decode(&read_body(body, MAX_PARK_REPORT).await?)?;
        if report.job != job {
            return Err(LinkError::new(
                ErrorKind::Protocol,
                "the park report names another job than its path",
            ));
        }
        if let Err(error) = self
            .app
            .record_transcode_worker_park(
                &worker.worker_id,
                &worker.name,
                convert::park_report(report),
            )
            .await
        {
            warn!(worker_id = %worker.worker_id, error = %error, "could not store a transcode worker's parked job");
            return Err(busy());
        }
        // The queue fails the job only if it is the one given to this worker.
        if let Err(error) = self.app.transcode_job_parked(&worker.worker_id, job).await {
            warn!(worker_id = %worker.worker_id, error = %error, "could not end a transcode job its worker parked");
            return Err(busy());
        }
        self.jobs.end(&worker.worker_id, job);
        Ok(())
    }

    async fn log(
        &self,
        who: &Accepted,
        worker: &Known,
        body: &mut h2::RecvStream,
    ) -> Result<(), LinkError> {
        let bytes = read_body(body, MAX_BATCH_BYTES).await?;
        let received_ms = u64::try_from(Utc::now().timestamp_millis()).unwrap_or(0);
        let admitted = self
            .logs
            .accept(&who.worker_id, &bytes, Instant::now(), received_ms)?;
        let charged = admitted.bytes;
        let source = WorkerLogSource {
            worker_id: worker.worker_id.clone(),
            worker_name: worker.name.clone(),
        };
        self.app
            .ingest_transcode_worker_logs(&source, convert::log_batch(admitted));
        // The records went into Scryer's own logging and are not kept here,
        // so nothing stays charged to the worker's stored quota.
        self.logs.released(&who.worker_id, charged);
        Ok(())
    }

    /// The control stream. It opens with the jobs the worker may keep (the
    /// job the queue gave it, if any), then that job again, then the parked
    /// jobs released while it was away, and stays open: jobs, passes,
    /// cancels and releases made while it is open are pushed down it, and
    /// the worker's notices are acted on until it ends its side. The
    /// worker's first status after this settles which run it is on.
    async fn control(
        &self,
        id: ConnectionId,
        worker: &Known,
        mut body: h2::RecvStream,
        mut respond: SendResponse<Bytes>,
    ) {
        // Pushes are taken from before the worker's job is read, so a job
        // given in between is sent after the opening rather than missed,
        // and its lease is not ended as one the worker no longer keeps.
        let opened = self
            .jobs
            .open_control(
                id,
                &worker.worker_id,
                self.app.transcode_assignment_for_worker(&worker.worker_id),
                |assignment| assignment.job_id.as_str(),
            )
            .await;
        let (assignments, pending, mut pushes) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                // Without it the worker cannot be told which job to keep;
                // it opens the stream again.
                warn!(worker_id = %worker.worker_id, error = %error, "could not read a transcode worker's job");
                return refuse(&mut respond, &busy());
            }
        };
        self.offer_key_files(id).await;
        self.app
            .transcode_optical_worker_connected(&worker.worker_id);
        self.jobs.offer_released(id).await;
        self.offer_makemkv_key(id).await;
        // A navigation this worker's earlier connection ran and no task
        // still waits on no longer holds its drive.
        {
            let app = self.app.clone();
            let worker_id = worker.worker_id.clone();
            tokio::spawn(async move { app.end_stale_optical_navigation(Some(&worker_id)).await });
        }
        let Ok(response) = http::Response::builder().status(200).body(()) else {
            return;
        };
        let Ok(mut stream) = respond.send_response(response, false) else {
            return;
        };
        let retained: Vec<String> = assignments
            .iter()
            .map(|assignment| assignment.job_id.clone())
            .collect();
        if !send_push(&mut stream, &Push::Retain { jobs: retained }).await {
            return;
        }
        // A job given while the stream opened is already among the pending
        // pushes, with its pass after it: it is not given twice, and its
        // run is not settled again from a status sent before the pass.
        let mut given = HashSet::new();
        let mut passed = HashSet::new();
        for push in &pending {
            match push {
                Push::Job { job, .. } => {
                    given.insert(job);
                }
                Push::Pass { job, .. } => {
                    passed.insert(job);
                }
                _ => {}
            }
        }
        let expected = assignments
            .iter()
            .filter(|a| !passed.contains(&a.job_id))
            .map(|a| (a.job_id.clone(), a.run))
            .collect();
        // Every lease stands before a status can settle its run.
        let mut kept = Vec::new();
        for assignment in assignments.iter().filter(|a| !given.contains(&a.job_id)) {
            // A disc read is given again only while its drive holds the
            // disc it reads; otherwise its next run waits for the drive.
            let job = match &assignment.drive {
                Some(start) => {
                    let job = self.jobs.grant_drive(&worker.worker_id, start);
                    self.jobs.recall_form(&worker.worker_id, start).await;
                    job
                }
                None if assignment.drive_read => continue,
                None => self
                    .jobs
                    .grant(&worker.worker_id, &assignment.job_id, &assignment.source),
            };
            kept.push(job);
        }
        // Only a status sent on this connection says what the worker holds
        // now: an earlier one's may be from before the worker restarted.
        let opened = self.registry.status_at(id, StatusSeq::default());
        self.jobs
            .settle_on_open(&worker.worker_id, opened, expected);
        for job in &kept {
            if !send_push(&mut stream, job).await {
                return;
            }
        }
        for push in &pending {
            if !send_push(&mut stream, push).await {
                return;
            }
        }
        match self
            .app
            .released_transcode_worker_parked_jobs(&worker.worker_id)
            .await
        {
            Ok(released) => {
                for job in released {
                    if !send_push(&mut stream, &Push::ReleaseParked { job }).await {
                        return;
                    }
                }
            }
            Err(error) => {
                warn!(worker_id = %worker.worker_id, error = %error, "could not read a transcode worker's released parked jobs");
                self.registry.parked_stale(&worker.worker_id);
            }
        }
        let mut notices = NoticeReader::default();
        loop {
            tokio::select! {
                chunk = body.data() => {
                    let Some(Ok(chunk)) = chunk else { break };
                    let _ = body.flow_control().release_capacity(chunk.len());
                    notices.feed(&chunk);
                    loop {
                        match notices.next_notice() {
                            Ok(Some(notice)) => {
                                debug!(worker_id = %worker.worker_id, notice = ?notice, "a transcode worker sent a notice");
                                self.notice(id, &worker.worker_id, notice).await;
                            }
                            Ok(None) => break,
                            Err(error) => {
                                warn!(worker_id = %worker.worker_id, reason = error.code(), "a transcode worker sent a malformed notice");
                                stream.send_reset(h2::Reason::PROTOCOL_ERROR);
                                return;
                            }
                        }
                    }
                }
                Some(push) = pushes.recv() => {
                    if !send_push(&mut stream, &push).await {
                        return;
                    }
                }
            }
        }
        let _ = send_all(&mut stream, Bytes::new(), true).await;
    }
}

/// Send one push down a control stream; false when the stream is gone.
async fn send_push(stream: &mut h2::SendStream<Bytes>, push: &Push) -> bool {
    match encode_push(push, &[]) {
        Ok(frame) => send_all(stream, frame, false).await.is_ok(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_busy_upload_is_sent_again_and_a_mismatch_is_not() {
        assert_eq!(refusal_status(ErrorKind::Busy), 503);
        assert_eq!(ErrorKind::Busy.code(), "LINK_BUSY");
        assert_eq!(refusal_status(ErrorKind::Io), 503);
        assert_eq!(refusal_status(ErrorKind::UploadMismatch), 409);
        assert_eq!(refusal_status(ErrorKind::UploadCommitted), 409);
        assert_eq!(refusal_status(ErrorKind::LeaseUnknown), 404);
    }

    #[test]
    fn a_missing_or_damaged_chunk_is_a_conflict_and_a_store_that_cannot_take_it_is_final() {
        assert_eq!(refusal_status(ErrorKind::ChunkMismatch), 409);
        assert_eq!(refusal_status(ErrorKind::UploadIncomplete), 409);
        for kind in [ErrorKind::StoreFull, ErrorKind::StoreFailed] {
            let status = refusal_status(kind);
            assert!((400..500).contains(&status), "{kind:?}: {status}");
            assert!(![408, 429].contains(&status), "{kind:?}: {status}");
        }
    }
}
