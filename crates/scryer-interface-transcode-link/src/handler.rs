//! The requests a connected worker makes.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use bytes::Bytes;
use chrono::{DateTime, Utc};
use h2::server::SendResponse;
use scryer_application::AppUseCase;
use scryer_application::transcoding::worker_logs::WorkerLogSource;
use scryer_application::transcoding::workers::WorkerProtocolRange;
use scryer_application::transcoding::workers::metrics::set_connected_workers;
use scryer_transcode_link::accept::{Authorized, BoxFuture, Closer, Handler, take_worker_report};
use scryer_transcode_link::api::{REASON_HEADER, Route};
use scryer_transcode_link::body::{read_body, send_all};
use scryer_transcode_link::checkin::{CheckIn, Heartbeat, MAX_CHECKIN, MAX_HEARTBEAT, Status};
use scryer_transcode_link::handshake::Accepted;
use scryer_transcode_link::log::{LogIntake, MAX_BATCH_BYTES};
use scryer_transcode_link::messages::{NoticeReader, Push, encode_push};
use scryer_transcode_link::metrics::MetricsSnapshot;
use scryer_transcode_link::park::{MAX_PARK_REPORT, ParkReport};
use scryer_transcode_link::{ErrorKind, LinkError};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

use crate::convert;
use crate::registry::{CONTROL_QUEUE, ConnectionId, Known, Registry};

pub struct LinkHandler {
    app: AppUseCase,
    registry: Arc<Registry>,
    logs: Arc<LogIntake>,
}

impl LinkHandler {
    pub fn new(app: AppUseCase, registry: Arc<Registry>, logs: Arc<LogIntake>) -> Self {
        Self {
            app,
            registry,
            logs,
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
    let status = match error.kind() {
        ErrorKind::LeaseUnknown => 404,
        ErrorKind::WorkerRevoked => 403,
        ErrorKind::BodyTooLarge | ErrorKind::UploadQuota | ErrorKind::LogQuota => 413,
        ErrorKind::UploadOffset | ErrorKind::UploadMismatch | ErrorKind::UploadCommitted => 409,
        ErrorKind::LogRate => 429,
        ErrorKind::Busy => 503,
        _ => 400,
    };
    answer(respond, status, Some(error.code()));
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
    fn opened(&self, accepted: &Accepted, peer: SocketAddr, closer: Closer) {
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
            let mut body = request.into_body();
            let result = match route {
                Route::CheckIn => self.check_in(id, &who, &worker, &mut body).await,
                Route::Heartbeat => self.heartbeat(id, &mut body).await,
                Route::Log => self.log(&who, &worker, &mut body).await,
                Route::Park { job } => self.park(&worker, &job, &mut body).await,
                Route::Metrics => take_worker_report(&*self, &who, &Authorized::Metrics, &mut body)
                    .await
                    .unwrap_or(Ok(())),
                Route::Control => return self.control(id, &worker, body, respond).await,
                // No job is ever granted here, so nothing a job route names
                // is leased to this worker.
                Route::Read { .. }
                | Route::UploadBlock { .. }
                | Route::UploadFinish { .. }
                | Route::Crcs { .. }
                | Route::Report { .. } => Err(LinkError::new(
                    ErrorKind::LeaseUnknown,
                    "no job is leased to this worker",
                )),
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
        set_connected_workers(self.registry.connected_workers());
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
    async fn check_in(
        &self,
        id: ConnectionId,
        who: &Accepted,
        worker: &Known,
        body: &mut h2::RecvStream,
    ) -> Result<(), LinkError> {
        let bytes = read_body(body, MAX_CHECKIN).await?;
        let check_in = CheckIn::decode_for(&bytes, who)?;
        let record = convert::check_in(&check_in);
        let version = check_in.worker_version.to_string();
        let protocol = WorkerProtocolRange {
            current: i64::from(check_in.protocol.current),
            min: i64::from(check_in.protocol.min),
        };
        let capabilities = convert::capabilities(&check_in);
        let digest =
            blake3::hash(format!("{version}|{protocol:?}|{record:?}|{capabilities:?}").as_bytes());
        let status = convert::live_status(&check_in.status);
        let Some(worker_id) = self.registry.check_in(id, digest, status, Utc::now()) else {
            return if self.registry.worker(id).is_some() {
                self.reconcile_parked(id, &check_in.status).await;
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
        self.reconcile_parked(id, &check_in.status).await;
        Ok(())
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
        if let Some(worker_id) = self.registry.heartbeat(id, status, now) {
            write_seen(&self.app, &self.registry, &worker_id, now).await;
        } else if self.registry.worker(id).is_none() {
            return Err(ended());
        }
        self.reconcile_parked(id, &heartbeat.status).await;
        Ok(())
    }

    /// Compare the parked jobs the worker lists with the ones Scryer holds,
    /// when the list changed since it was last compared. Released jobs it
    /// still lists are pushed again. A failure is logged and retried at the
    /// next beat; it does not fail the beat.
    async fn reconcile_parked(&self, id: ConnectionId, status: &Status) {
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

    /// The control stream. It opens with the jobs the worker may keep, none,
    /// then the parked jobs released while it was away, and stays open:
    /// releases made while it is open are pushed down it, and the worker's
    /// notices are read and logged until it ends its side.
    async fn control(
        &self,
        id: ConnectionId,
        worker: &Known,
        mut body: h2::RecvStream,
        mut respond: SendResponse<Bytes>,
    ) {
        let Ok(response) = http::Response::builder().status(200).body(()) else {
            return;
        };
        let Ok(mut stream) = respond.send_response(response, false) else {
            return;
        };
        let Ok(retain) = encode_push(&Push::Retain { jobs: Vec::new() }, &[]) else {
            return;
        };
        if send_all(&mut stream, retain, false).await.is_err() {
            return;
        }
        // Take pushes before reading what was released, so a release made
        // in between is pushed rather than missed.
        let (sender, mut pushes) = mpsc::channel(CONTROL_QUEUE);
        self.registry.set_control(id, sender);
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
