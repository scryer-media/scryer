//! Who may finish a handshake, decided through the worker use cases.

use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use scryer_application::AppUseCase;
use scryer_application::transcoding::started_workers::StartedWorker;
use scryer_application::transcoding::workers::{WorkerEnrolOutcome, WorkerEnrolment};
use scryer_transcode_link::ErrorKind;
use scryer_transcode_link::handshake::{ServerPolicy, WorkerRecord};
use scryer_transcode_link::worker_id;
use tokio::runtime::{Handle, RuntimeFlavor};
use tracing::warn;

use crate::gate::HelloGates;
use crate::registry::{Known, Registry};

/// How long a store lookup or enrolment may take inside a handshake before
/// the worker is told to try again.
pub const STORE_WAIT: Duration = Duration::from_secs(10);

pub struct LinkPolicy {
    app: AppUseCase,
    registry: Arc<Registry>,
    gates: HelloGates,
}

impl LinkPolicy {
    pub fn new(app: AppUseCase, registry: Arc<Registry>) -> Self {
        Self {
            app,
            registry,
            gates: HelloGates::default(),
        }
    }
}

/// Run a store call from the handshake's synchronous policy. The handshake
/// runs on a worker thread of the multi-threaded runtime, which this hands
/// over to blocking work while it waits. `None` when that is not possible
/// or the call took longer than [`STORE_WAIT`].
fn wait<T>(call: impl Future<Output = T>) -> Option<T> {
    let handle = Handle::try_current().ok()?;
    if handle.runtime_flavor() != RuntimeFlavor::MultiThread {
        return None;
    }
    tokio::task::block_in_place(|| handle.block_on(tokio::time::timeout(STORE_WAIT, call))).ok()
}

impl ServerPolicy for LinkPolicy {
    fn admit(&self, _peer: &str, enrol: bool) -> bool {
        // Workers are Scryer's own: the gates bound handshakes overall, not
        // per address.
        self.gates.admit(enrol, Instant::now())
    }

    fn lookup(&self, fingerprint: &str) -> WorkerRecord {
        let worker = match wait(self.app.transcode_worker_by_key(fingerprint)) {
            Some(Ok(worker)) => worker,
            Some(Err(error)) => {
                warn!(error = %error, "could not look up a transcode worker's key");
                return WorkerRecord::Unavailable;
            }
            None => return WorkerRecord::Unavailable,
        };
        let Some(worker) = worker else {
            return WorkerRecord::Unknown;
        };
        let public = worker
            .public_key
            .as_deref()
            .and_then(|key| {
                use base64::Engine as _;
                base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(key)
                    .ok()
            })
            // The stored key is the one whose fingerprint was looked up.
            .filter(|public| worker_id(public) == fingerprint);
        let Some(public) = public else {
            warn!(worker_id = %worker.id, "a transcode worker's stored key does not match its fingerprint");
            return WorkerRecord::Unavailable;
        };
        if worker.revoked_at.is_some()
            || worker.enrolment != WorkerEnrolment::Enrolled
            || self.registry.is_ended(&worker.id)
        {
            return WorkerRecord::Revoked { public };
        }
        self.registry.remember(
            fingerprint,
            Known {
                worker_id: worker.id,
                name: worker.name.clone(),
            },
        );
        WorkerRecord::Enrolled {
            public,
            name: worker.name,
        }
    }

    fn enrol(&self, token: &str, public: &[u8], _name: &str) -> Result<(), ErrorKind> {
        // The name the worker offers is not used: the operator named the
        // worker when registering it.
        let fingerprint = worker_id(public);
        let outcome = match wait(self.app.enrol_transcode_worker(token, &fingerprint, public)) {
            Some(Ok(outcome)) => outcome,
            Some(Err(error)) => {
                warn!(error = %error, "could not enrol a transcode worker");
                return Err(ErrorKind::Busy);
            }
            None => return Err(ErrorKind::Busy),
        };
        let worker_id = match outcome {
            WorkerEnrolOutcome::Enrolled(worker_id) => worker_id,
            WorkerEnrolOutcome::TokenUnknown => return Err(ErrorKind::TokenUnknown),
            WorkerEnrolOutcome::TokenUsed => return Err(ErrorKind::TokenUsed),
            WorkerEnrolOutcome::TokenExpired => return Err(ErrorKind::TokenExpired),
        };
        if self.registry.is_ended(&worker_id) {
            return Err(ErrorKind::TokenUnknown);
        }
        let name = match wait(self.app.transcode_worker_by_key(&fingerprint)) {
            Some(Ok(Some(worker))) => worker.name,
            _ => String::new(),
        };
        self.registry
            .remember(&fingerprint, Known { worker_id, name });
        Ok(())
    }
}

/// Who may finish the handshake of a worker Scryer started itself over SSH:
/// only the worker record it was started as. On its first start the
/// record takes the key the worker presents, through the record's own
/// token; afterwards only that key is taken. The worker's offered token is
/// not used: SSH already proved where it runs.
pub struct StartedPolicy {
    inner: LinkPolicy,
    seat: StartedWorker,
}

impl StartedPolicy {
    pub fn new(app: AppUseCase, registry: Arc<Registry>, seat: StartedWorker) -> Self {
        Self {
            inner: LinkPolicy::new(app, registry),
            seat,
        }
    }

    /// The record this fingerprint's key belongs to, if it is the seat's.
    fn is_seat(&self, fingerprint: &str) -> Result<bool, ErrorKind> {
        match wait(self.inner.app.transcode_worker_by_key(fingerprint)) {
            Some(Ok(worker)) => Ok(worker.is_some_and(|worker| worker.id == self.seat.worker_id)),
            Some(Err(error)) => {
                warn!(error = %error, "could not look up a started transcode worker's key");
                Err(ErrorKind::Busy)
            }
            None => Err(ErrorKind::Busy),
        }
    }
}

impl ServerPolicy for StartedPolicy {
    fn admit(&self, _peer: &str, _enrol: bool) -> bool {
        true
    }

    fn lookup(&self, fingerprint: &str) -> WorkerRecord {
        match self.is_seat(fingerprint) {
            Ok(true) => self.inner.lookup(fingerprint),
            Ok(false) => WorkerRecord::Unknown,
            Err(_) => WorkerRecord::Unavailable,
        }
    }

    fn enrol(&self, _token: &str, public: &[u8], name: &str) -> Result<(), ErrorKind> {
        let fingerprint = worker_id(public);
        if let Some(token) = &self.seat.token {
            self.inner.enrol(token, public, name)?;
            return if self.is_seat(&fingerprint)? {
                Ok(())
            } else {
                Err(ErrorKind::WorkerUnknown)
            };
        }
        if !self.is_seat(&fingerprint)? {
            warn!(
                worker_id = %self.seat.worker_id,
                "a started transcode worker presented a key other than its record's"
            );
            return Err(ErrorKind::WorkerUnknown);
        }
        match self.inner.lookup(&fingerprint) {
            WorkerRecord::Enrolled { .. } => Ok(()),
            WorkerRecord::Unavailable => Err(ErrorKind::Busy),
            _ => Err(ErrorKind::WorkerRevoked),
        }
    }
}
