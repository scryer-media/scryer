//! The one way in for enrolled workers, whichever way their bytes arrive.
//!
//! The dedicated port and the web server both bring a stream here. Identity,
//! policy, handler and the caps on handshakes, busy answers and connections
//! are shared, so a worker is judged and counted the same on either.

use std::pin::pin;
use std::sync::{Arc, Mutex, PoisonError};

use bytes::Bytes;
use scryer_transcode_link::accept::{BoxFuture, Closer, Handler, ServeLimits, serve_one};
use scryer_transcode_link::handshake::{Accepted, HandshakeDeadlines, refuse_busy};
use scryer_transcode_link::metrics::MetricsSnapshot;
use scryer_transcode_link::park::ParkReport;
use scryer_transcode_link::{Identity, LinkError};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};

use crate::handler::LinkHandler;
use crate::policy::LinkPolicy;

pub(crate) struct Door {
    identity: Arc<Identity>,
    policy: Arc<LinkPolicy>,
    handler: Arc<LinkHandler>,
    limits: ServeLimits,
    handshakes: Arc<Semaphore>,
    busy_answers: Arc<Semaphore>,
    connections: Arc<Semaphore>,
    /// Turns true when Scryer ends, and with it every connection.
    stopped: watch::Receiver<bool>,
}

/// What an arriving stream gets.
enum Admission {
    Served {
        connection: OwnedSemaphorePermit,
        handshake: OwnedSemaphorePermit,
    },
    /// Told, signed, that Scryer is busy.
    Busy(OwnedSemaphorePermit),
}

impl Door {
    pub(crate) fn new(
        identity: Arc<Identity>,
        policy: Arc<LinkPolicy>,
        handler: Arc<LinkHandler>,
        limits: ServeLimits,
        stopped: watch::Receiver<bool>,
    ) -> Self {
        Self {
            identity,
            policy,
            handler,
            limits,
            handshakes: Arc::new(Semaphore::new(limits.handshakes)),
            busy_answers: Arc::new(Semaphore::new(limits.busy_answers)),
            connections: Arc::new(Semaphore::new(limits.connections)),
            stopped,
        }
    }

    fn admission(&self) -> Option<Admission> {
        let connection = self.connections.clone().try_acquire_owned().ok();
        let handshake = self.handshakes.clone().try_acquire_owned().ok();
        match connection.zip(handshake) {
            Some((connection, handshake)) => Some(Admission::Served {
                connection,
                handshake,
            }),
            None => self
                .busy_answers
                .clone()
                .try_acquire_owned()
                .ok()
                .map(Admission::Busy),
        }
    }

    /// Take a stream in, or close it unanswered when even the busy answers
    /// are used up. Its place is held from this call on, and given back when
    /// the returned future ends or is dropped.
    ///
    /// The future ends with the connection: by either side, at the handshake
    /// deadlines for a peer that stays silent, or when Scryer ends. `peer` is
    /// the network address the stream came from.
    pub(crate) fn admit<S>(
        &self,
        io: S,
        peer: String,
    ) -> Option<impl Future<Output = ()> + Send + use<S>>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let admission = self.admission()?;
        let (identity, policy, handler) = (
            self.identity.clone(),
            self.policy.clone(),
            self.handler.clone(),
        );
        let limits = self.limits;
        let mut stopped = self.stopped.clone();
        Some(async move {
            let connection = pin!(async move {
                match admission {
                    Admission::Busy(_place) => {
                        let deadlines = HandshakeDeadlines {
                            frame: limits.handshake_frame,
                            total: limits.handshake,
                        };
                        // The peer is told or gone; there is nothing to add.
                        let _ = refuse_busy(io, &identity, deadlines).await;
                    }
                    Admission::Served {
                        connection: _place,
                        handshake,
                    } => {
                        let handler = Arc::new(Admitted {
                            handler,
                            handshake: Mutex::new(Some(handshake)),
                        });
                        // A refused worker was answered in the handshake.
                        let _ = serve_one(io, &peer, &identity, &*policy, limits, handler).await;
                    }
                }
            });
            // An error means that the link itself is gone.
            tokio::select! {
                _ = stopped.wait_for(|stopped| *stopped) => {}
                () = connection => {}
            }
        })
    }
}

/// The link's handler for one connection, which gives the handshake's place
/// back once the handshake is over.
struct Admitted {
    handler: Arc<LinkHandler>,
    handshake: Mutex<Option<OwnedSemaphorePermit>>,
}

impl Handler for Admitted {
    fn opened(&self, accepted: &Accepted, peer: &str, closer: Closer) {
        drop(
            self.handshake
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
        self.handler.opened(accepted, peer, closer);
    }

    fn request(
        self: Arc<Self>,
        who: Arc<Accepted>,
        request: http::Request<h2::RecvStream>,
        respond: h2::server::SendResponse<Bytes>,
    ) -> BoxFuture {
        self.handler.clone().request(who, request, respond)
    }

    fn closed(&self, accepted: &Accepted) {
        self.handler.closed(accepted);
    }

    fn parked(&self, who: &Accepted, report: ParkReport) -> Result<(), LinkError> {
        self.handler.parked(who, report)
    }

    fn metrics(&self, who: &Accepted, snapshot: MetricsSnapshot) -> Result<(), LinkError> {
        self.handler.metrics(who, snapshot)
    }
}
