//! The link's live connections and what they last reported, kept in memory.
//! A heartbeat updates this only; the worker's stored last-seen time is
//! written at most once per [`HEARTBEAT_PERSIST_INTERVAL`] and when its last
//! connection closes. A worker Scryer started is written only when its
//! check-in changes and when it closes: Scryer supervises it, so a worker
//! that stays connected and idle writes nothing.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use scryer_application::transcoding::started_workers::is_started_worker_id;
use scryer_application::transcoding::workers::{
    HEARTBEAT_PERSIST_INTERVAL, LiveTranscodeWorker, WorkerLiveStatus,
};
use scryer_transcode_link::accept::Closer;
use scryer_transcode_link::messages::Push;
use tokio::sync::mpsc;

/// Pushes waiting to go down one control stream. Far more than a release
/// burst needs; a full queue drops the push, and the next heartbeat's
/// reconciliation sends it again.
pub const CONTROL_QUEUE: usize = 1024;

/// A connection's id: the address of its handshake result, which lives as
/// long as the connection.
pub type ConnectionId = usize;

/// A worker the link knows by its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub worker_id: String,
    pub name: String,
}

struct Connection {
    worker_id: String,
    name: String,
    closer: Closer,
    last_seen: DateTime<Utc>,
    status: Option<WorkerLiveStatus>,
    /// The connection's open control stream.
    control: Option<mpsc::Sender<Push>>,
}

/// What was last written for a worker, so the same facts are not written
/// again on every beat or reconnect.
#[derive(Default)]
struct Written {
    seen_at: Option<DateTime<Utc>>,
    check_in: Option<(blake3::Hash, DateTime<Utc>)>,
    /// The parked-job list last reconciled.
    parked: Option<blake3::Hash>,
}

#[derive(Default)]
struct Inner {
    /// Key fingerprint to worker, filled as handshakes look keys up.
    known: HashMap<String, Known>,
    /// Workers revoked or removed while this process runs. A connection
    /// whose handshake was under way when that happened is closed as it
    /// opens.
    ended: HashSet<String>,
    connections: HashMap<ConnectionId, Connection>,
    written: HashMap<String, Written>,
}

#[derive(Default)]
pub struct Registry {
    inner: Mutex<Inner>,
}

impl Registry {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }

    /// The handshake found `fingerprint` belongs to this worker.
    pub fn remember(&self, fingerprint: &str, known: Known) {
        self.lock().known.insert(fingerprint.to_string(), known);
    }

    /// Whether the worker was revoked or removed while this process runs.
    pub fn is_ended(&self, worker_id: &str) -> bool {
        self.lock().ended.contains(worker_id)
    }

    /// A handshake finished. Returns the worker, or `None` (and closes the
    /// connection) when the key is not one the handshake looked up or its
    /// worker has since been revoked or removed.
    pub fn open(
        &self,
        id: ConnectionId,
        fingerprint: &str,
        closer: Closer,
        now: DateTime<Utc>,
    ) -> Option<Known> {
        let mut inner = self.lock();
        let known = inner
            .known
            .get(fingerprint)
            .filter(|known| !inner.ended.contains(&known.worker_id))
            .cloned();
        let Some(known) = known else {
            drop(inner);
            closer.close();
            return None;
        };
        inner.connections.insert(
            id,
            Connection {
                worker_id: known.worker_id.clone(),
                name: known.name.clone(),
                closer,
                last_seen: now,
                status: None,
                control: None,
            },
        );
        Some(known)
    }

    /// The connection ended. Returns the worker and when it was last seen
    /// when that is newer than what was written and no other connection of
    /// the worker stays open.
    pub fn close(&self, id: ConnectionId) -> Option<(String, DateTime<Utc>)> {
        let mut inner = self.lock();
        let connection = inner.connections.remove(&id)?;
        if inner.ended.contains(&connection.worker_id)
            || inner
                .connections
                .values()
                .any(|other| other.worker_id == connection.worker_id)
        {
            return None;
        }
        let written = inner
            .written
            .entry(connection.worker_id.clone())
            .or_default();
        if written
            .seen_at
            .is_some_and(|seen_at| seen_at >= connection.last_seen)
        {
            return None;
        }
        written.seen_at = Some(connection.last_seen);
        Some((connection.worker_id, connection.last_seen))
    }

    /// The worker behind a live connection; `None` once it has ended.
    pub fn worker(&self, id: ConnectionId) -> Option<Known> {
        let inner = self.lock();
        let connection = inner.connections.get(&id)?;
        if inner.ended.contains(&connection.worker_id) {
            return None;
        }
        Some(Known {
            worker_id: connection.worker_id.clone(),
            name: connection.name.clone(),
        })
    }

    /// A heartbeat arrived. Returns the worker when its last-seen time is
    /// due to be written.
    pub fn heartbeat(
        &self,
        id: ConnectionId,
        status: WorkerLiveStatus,
        now: DateTime<Utc>,
    ) -> Option<String> {
        let mut inner = self.lock();
        let connection = inner.connections.get_mut(&id)?;
        connection.last_seen = now;
        connection.status = Some(status);
        let worker_id = connection.worker_id.clone();
        if is_started_worker_id(&worker_id) {
            return None;
        }
        let written = inner.written.entry(worker_id.clone()).or_default();
        if written
            .seen_at
            .is_some_and(|seen_at| now - seen_at < HEARTBEAT_PERSIST_INTERVAL)
        {
            return None;
        }
        written.seen_at = Some(now);
        Some(worker_id)
    }

    /// A check-in arrived with facts hashing to `digest`. Returns the
    /// worker when they are to be written: they differ from the last ones
    /// written, or those are older than [`HEARTBEAT_PERSIST_INTERVAL`].
    pub fn check_in(
        &self,
        id: ConnectionId,
        digest: blake3::Hash,
        status: WorkerLiveStatus,
        now: DateTime<Utc>,
    ) -> Option<String> {
        let mut inner = self.lock();
        let connection = inner.connections.get_mut(&id)?;
        connection.last_seen = now;
        connection.status = Some(status);
        let worker_id = connection.worker_id.clone();
        let started = is_started_worker_id(&worker_id);
        let written = inner.written.entry(worker_id.clone()).or_default();
        if written.check_in.is_some_and(|(last, at)| {
            last == digest && (started || now - at < HEARTBEAT_PERSIST_INTERVAL)
        }) {
            return None;
        }
        written.check_in = Some((digest, now));
        written.seen_at = Some(now);
        Some(worker_id)
    }

    /// The worker's parked-job list hashes to `digest`. Returns the worker
    /// when it is to be reconciled: the list differs from the last one
    /// reconciled.
    pub fn parked_list(&self, id: ConnectionId, digest: blake3::Hash) -> Option<String> {
        let mut inner = self.lock();
        let worker_id = inner.connections.get(&id)?.worker_id.clone();
        let written = inner.written.entry(worker_id.clone()).or_default();
        if written.parked == Some(digest) {
            return None;
        }
        written.parked = Some(digest);
        Some(worker_id)
    }

    /// Reconcile the worker's parked list again at its next beat or
    /// check-in, as after a release or a failed reconciliation.
    pub fn parked_stale(&self, worker_id: &str) {
        if let Some(written) = self.lock().written.get_mut(worker_id) {
            written.parked = None;
        }
    }

    /// The connection's control stream opened; pushes for it go to `sender`.
    pub fn set_control(&self, id: ConnectionId, sender: mpsc::Sender<Push>) {
        if let Some(connection) = self.lock().connections.get_mut(&id) {
            connection.control = Some(sender);
        }
    }

    /// Queue `push` on the worker's open control streams. Returns whether
    /// one took it.
    pub fn push(&self, worker_id: &str, push: &Push) -> bool {
        let inner = self.lock();
        if inner.ended.contains(worker_id) {
            return false;
        }
        let mut taken = false;
        for connection in inner.connections.values() {
            if connection.worker_id != worker_id {
                continue;
            }
            if let Some(control) = &connection.control {
                taken |= control.try_send(push.clone()).is_ok();
            }
        }
        taken
    }

    /// How many workers hold a live connection.
    pub fn connected_workers(&self) -> usize {
        let inner = self.lock();
        inner
            .connections
            .values()
            .filter(|connection| !inner.ended.contains(&connection.worker_id))
            .map(|connection| connection.worker_id.as_str())
            .collect::<HashSet<_>>()
            .len()
    }

    /// A write for the worker failed; the next beat or check-in tries again.
    pub fn write_failed(&self, worker_id: &str) {
        self.lock().written.remove(worker_id);
    }

    /// The worker was revoked or removed: close its connections, and any
    /// that open later from a handshake already under way. Returns the key
    /// fingerprints it was known by.
    pub fn end(&self, worker_id: &str) -> Vec<String> {
        let mut inner = self.lock();
        inner.ended.insert(worker_id.to_string());
        inner.written.remove(worker_id);
        let mut fingerprints = Vec::new();
        inner.known.retain(|fingerprint, known| {
            let keep = known.worker_id != worker_id;
            if !keep {
                fingerprints.push(fingerprint.clone());
            }
            keep
        });
        for connection in inner.connections.values() {
            if connection.worker_id == worker_id {
                connection.closer.close();
            }
        }
        fingerprints
    }

    /// Workers with a live connection: the newest sighting across their
    /// connections, with that connection's last status.
    pub fn live(&self) -> HashMap<String, LiveTranscodeWorker> {
        let inner = self.lock();
        let mut live: HashMap<String, LiveTranscodeWorker> = HashMap::new();
        for connection in inner.connections.values() {
            if inner.ended.contains(&connection.worker_id) {
                continue;
            }
            let entry =
                live.entry(connection.worker_id.clone())
                    .or_insert_with(|| LiveTranscodeWorker {
                        last_seen_at: connection.last_seen,
                        status: connection.status.clone(),
                    });
            if connection.last_seen > entry.last_seen_at {
                entry.last_seen_at = connection.last_seen;
                if connection.status.is_some() {
                    entry.status = connection.status.clone();
                }
            } else if entry.status.is_none() {
                entry.status = connection.status.clone();
            }
        }
        live
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;

    fn known(id: &str) -> Known {
        Known {
            worker_id: id.to_string(),
            name: format!("{id}-name"),
        }
    }

    #[test]
    fn only_a_key_looked_up_by_the_handshake_opens_a_connection() {
        let registry = Registry::default();
        let now = Utc::now();
        assert_eq!(registry.open(1, "fp-a", Closer::default(), now), None);
        registry.remember("fp-a", known("worker-a"));
        assert_eq!(
            registry.open(1, "fp-a", Closer::default(), now),
            Some(known("worker-a"))
        );
        assert_eq!(registry.worker(1), Some(known("worker-a")));
        assert!(registry.live().contains_key("worker-a"));
    }

    #[test]
    fn an_ended_worker_loses_its_connections_and_cannot_open_more() {
        let registry = Registry::default();
        let now = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), now).unwrap();
        assert_eq!(registry.end("worker-a"), vec!["fp-a".to_string()]);
        assert_eq!(registry.worker(1), None);
        assert!(registry.live().is_empty());
        // A handshake that looked the key up before the revoke finishes
        // after it.
        registry.remember("fp-a", known("worker-a"));
        assert_eq!(registry.open(2, "fp-a", Closer::default(), now), None);
        assert_eq!(registry.close(1), None);
    }

    #[test]
    fn heartbeats_are_written_at_most_once_per_interval() {
        let registry = Registry::default();
        let start = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), start).unwrap();
        let status = WorkerLiveStatus::default();
        assert_eq!(
            registry.heartbeat(1, status.clone(), start),
            Some("worker-a".to_string())
        );
        let soon = start + Duration::seconds(30);
        assert_eq!(registry.heartbeat(1, status.clone(), soon), None);
        assert_eq!(registry.live()["worker-a"].last_seen_at, soon);
        assert_eq!(
            registry.heartbeat(1, status, start + HEARTBEAT_PERSIST_INTERVAL),
            Some("worker-a".to_string())
        );
    }

    #[test]
    fn a_started_worker_writes_no_heartbeat_and_only_a_changed_check_in() {
        let registry = Registry::default();
        let start = Utc::now();
        registry.remember("fp-s", known("ssh:synthetic-host"));
        registry.open(1, "fp-s", Closer::default(), start).unwrap();
        let status = WorkerLiveStatus::default();
        let later = start + HEARTBEAT_PERSIST_INTERVAL * 3;
        assert_eq!(registry.heartbeat(1, status.clone(), start), None);
        assert_eq!(registry.heartbeat(1, status.clone(), later), None);
        assert_eq!(registry.live()["ssh:synthetic-host"].last_seen_at, later);
        let facts = blake3::hash(b"facts");
        assert!(registry.check_in(1, facts, status.clone(), start).is_some());
        assert!(
            registry.check_in(1, facts, status.clone(), later).is_none(),
            "the same check-in is not written again, however late"
        );
        assert!(
            registry
                .check_in(1, blake3::hash(b"other"), status, later)
                .is_some()
        );
        // Its last-seen time is still written when it closes.
        assert!(registry.close(1).is_some());
    }

    #[test]
    fn the_same_check_in_is_not_written_twice_within_the_interval() {
        let registry = Registry::default();
        let start = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), start).unwrap();
        let facts = blake3::hash(b"facts");
        assert!(
            registry
                .check_in(1, facts, WorkerLiveStatus::default(), start)
                .is_some()
        );
        assert!(
            registry
                .check_in(1, facts, WorkerLiveStatus::default(), start)
                .is_none()
        );
        assert!(
            registry
                .check_in(
                    1,
                    blake3::hash(b"other"),
                    WorkerLiveStatus::default(),
                    start
                )
                .is_some()
        );
        registry.write_failed("worker-a");
        assert!(
            registry
                .check_in(
                    1,
                    blake3::hash(b"other"),
                    WorkerLiveStatus::default(),
                    start
                )
                .is_some()
        );
    }

    #[test]
    fn a_parked_list_is_reconciled_only_when_it_changes() {
        let registry = Registry::default();
        let now = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), now).unwrap();
        let list = blake3::hash(b"job-a");
        assert_eq!(registry.parked_list(1, list), Some("worker-a".to_string()));
        assert_eq!(registry.parked_list(1, list), None);
        registry.parked_stale("worker-a");
        assert_eq!(registry.parked_list(1, list), Some("worker-a".to_string()));
        assert_eq!(
            registry.parked_list(1, blake3::hash(b"")),
            Some("worker-a".to_string())
        );
    }

    #[test]
    fn a_push_reaches_the_workers_open_control_streams_only() {
        let registry = Registry::default();
        let now = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.remember("fp-b", known("worker-b"));
        registry.open(1, "fp-a", Closer::default(), now).unwrap();
        registry.open(2, "fp-b", Closer::default(), now).unwrap();
        let release = Push::ReleaseParked {
            job: "job-a".to_string(),
        };
        // No control stream yet: the worker hears of it when it connects.
        assert!(!registry.push("worker-a", &release));
        let (sender, mut receiver) = mpsc::channel(CONTROL_QUEUE);
        registry.set_control(1, sender);
        assert!(registry.push("worker-a", &release));
        assert_eq!(receiver.try_recv().ok(), Some(release.clone()));
        assert!(!registry.push("worker-b", &release));
        assert_eq!(registry.connected_workers(), 2);
        registry.end("worker-a");
        assert!(!registry.push("worker-a", &release));
        assert_eq!(registry.connected_workers(), 1);
    }

    #[test]
    fn the_last_connection_closing_reports_an_unwritten_sighting() {
        let registry = Registry::default();
        let start = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), start).unwrap();
        registry.open(2, "fp-a", Closer::default(), start).unwrap();
        registry.heartbeat(1, WorkerLiveStatus::default(), start);
        let later = start + Duration::seconds(40);
        registry.heartbeat(1, WorkerLiveStatus::default(), later);
        assert_eq!(registry.close(2), None);
        assert_eq!(registry.close(1), Some(("worker-a".to_string(), later)));
    }
}
