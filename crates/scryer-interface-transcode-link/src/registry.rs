//! The link's live connections and what they last reported, kept in memory.
//! A heartbeat updates this only. A worker's record is written when it
//! connects (its first check-in), when a check-in's facts change, and when
//! its last connection closes: a worker that stays connected and idle writes
//! nothing. While it is connected, everything that shows or decides on its
//! last-seen time reads the value kept here.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use scryer_application::optical::OpticalEjectCode;
use scryer_application::optical::makemkv_key::MakeMkvKeyOffer;
use scryer_application::transcoding::trials::{TrialStop, TrialUnavailable};
use scryer_application::transcoding::workers::{LiveTranscodeWorker, WorkerLiveStatus};
use scryer_transcode_command::{TrialEnd, TrialSpec};
use scryer_transcode_link::accept::Closer;
use scryer_transcode_link::checkin::{Ffmpeg, Registration, StatusSeq};
use scryer_transcode_link::chunks::ReadId;
use scryer_transcode_link::keys::MakeMkvKey;
use scryer_transcode_link::messages::{Push, ReaderKind, TRIAL_CANCELLED};
use tokio::sync::{mpsc, oneshot};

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

/// The place of a status among all its worker sent: first by the connection
/// it came on, then by its number. A worker process numbers its statuses
/// across its connections and a new process starts again from 1, always on a
/// connection of its own, so the later of two is the one a worker gathered
/// last whether or not it restarted between them. The default comes before
/// every status.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct StatusAt {
    /// The connection's place among those opened; 0 for one that has ended.
    opened: u64,
    seq: StatusSeq,
}

impl StatusAt {
    /// Whether its worker numbers its statuses. One older than 0.2.5 does
    /// not.
    pub fn numbered(self) -> bool {
        self.seq > StatusSeq::default()
    }

    /// Whether this status was gathered after `earlier`. One without a
    /// number cannot be told apart and counts as later than any.
    pub fn follows(self, earlier: Self) -> bool {
        !self.numbered() || self > earlier
    }
}

/// The last status and the last check-in taken from a worker. In memory
/// only, and gone with the worker's last connection: what connects next is a
/// later connection, so its first status is taken.
#[derive(Default)]
struct Taken {
    status: StatusAt,
    check_in: StatusAt,
}

/// Move `last` on to `at` if that follows it. Returns whether it did.
fn take_later(last: &mut StatusAt, at: StatusAt) -> bool {
    let later = at.follows(*last);
    if later {
        *last = at.max(*last);
    }
    later
}

/// What became of a heartbeat's status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Its connection has ended.
    Ended,
    /// A later status, or this one, was already taken: it says nothing.
    Stale,
    /// It is the worker's last status, and `changed` from the one before.
    Taken { at: StatusAt, changed: bool },
}

/// A drive whose last job ended here and which its worker still holds.
struct Releasing {
    job: String,
    /// The last status that may still show the job, or be from before it.
    after: StatusAt,
}

/// What a connection was last told of the operator's MakeMKV key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum HandedMakeMkvKey {
    #[default]
    Nothing,
    Key(MakeMkvKey),
    Withdrawn,
}

impl HandedMakeMkvKey {
    fn is(&self, key: &MakeMkvKey) -> bool {
        matches!(self, Self::Key(handed) if handed == key)
    }
}

impl Connection {
    /// What the worker last said of its MakeMKV registration; `None` for a
    /// worker that reads no discs, has no such reader or takes no key.
    fn makemkv_registration(&self) -> Option<Registration> {
        let worker = self.optical.as_ref().filter(|optical| !optical.off)?;
        worker
            .optical
            .as_ref()?
            .readers
            .iter()
            .find(|reader| reader.kind == ReaderKind::MakeMkv)?
            .registration
    }

    /// What to send for the worker to hold `wanted`: a key, a withdrawal
    /// (`Some(None)`), or nothing.
    fn makemkv_key_change(&self, wanted: Option<&MakeMkvKey>) -> Option<Option<MakeMkvKey>> {
        let handed = matches!(self.makemkv_key, HandedMakeMkvKey::Key(_));
        match (self.makemkv_registration()?, wanted) {
            // Its own key wins; it would drop another unread.
            (Registration::Worker, _) => None,
            (Registration::None | Registration::Core, Some(key)) => {
                (!self.makemkv_key.is(key)).then(|| Some(key.clone()))
            }
            // Held from an earlier connection, so it is told once on this one.
            (Registration::Core, None) => {
                (self.makemkv_key != HandedMakeMkvKey::Withdrawn).then_some(None)
            }
            (Registration::None, None) | (Registration::Unknown, None) => handed.then_some(None),
            // What it holds is not known: it is handed nothing.
            (Registration::Unknown, Some(_)) => None,
        }
    }
}

struct Connection {
    opened: u64,
    worker_id: String,
    name: String,
    closer: Closer,
    last_seen: DateTime<Utc>,
    status: Option<WorkerLiveStatus>,
    /// The connection's open control stream.
    control: Option<mpsc::Sender<Push>>,
    /// Whether its last check-in said it runs trials; `None` before its
    /// first check-in.
    trials: Option<bool>,
    optical: Option<scryer_application::optical::inventory::OpticalWorker>,
    /// When its worker's process started, by its check-ins.
    started_at: Option<DateTime<Utc>>,
    /// The ffmpeg its last check-in named; `None` before its first one.
    ffmpeg: Option<Arc<Ffmpeg>>,
    /// The key files last announced down its control stream.
    key_files: Option<Vec<scryer_transcode_link::keys::KeyFile>>,
    /// The announced key files it said it holds.
    held_keys: Vec<String>,
    /// What was last sent down its control stream of the MakeMKV key.
    makemkv_key: HandedMakeMkvKey,
    /// Its last check-in, kept only when its ffmpeg does disc and menu
    /// work: preview passes are allowed from it.
    disc_and_menu_check_in: Option<Arc<scryer_transcode_link::checkin::CheckIn>>,
    /// The drives whose last job ended here, by resource, with that job: the
    /// worker frees a drive only once it has the answer to the job's end, so
    /// it holds the drive until a status without the job, later than the last
    /// its report names, says otherwise. At most one entry per drive.
    releasing: HashMap<String, Releasing>,
    /// Whether it was told which disc reads were released while its worker
    /// was away.
    released_offered: bool,
}

impl Connection {
    /// Its control stream, when its worker keeps disc reads to resume them.
    fn resumes_reads(&self) -> Option<&mpsc::Sender<Push>> {
        self.optical
            .as_ref()?
            .optical
            .as_ref()
            .filter(|optical| optical.resume_reads)?;
        self.control.as_ref().filter(|control| !control.is_closed())
    }
}

/// A trial pushed down a connection, waiting for its end.
struct TrialWaiter {
    worker_id: String,
    /// The connection the trial went down: its end comes back on it, and
    /// its closing ends the wait.
    connection: ConnectionId,
    answer: oneshot::Sender<TrialEnd>,
}

/// An eject pushed down a connection, waiting for the worker's outcome:
/// `Ok` when the tray opened, else why it did not.
struct EjectWaiter {
    connection: ConnectionId,
    answer: oneshot::Sender<Result<(), OpticalEjectCode>>,
}

/// An eject the registry pushed, and how to wait for its outcome.
pub(crate) struct EjectRequest {
    pub outcome: oneshot::Receiver<Result<(), OpticalEjectCode>>,
    /// The connection's control stream: its closing ends the wait.
    pub control: mpsc::Sender<Push>,
}

/// What was last written for a worker, so the same facts are not written
/// again on every beat or reconnect.
#[derive(Default)]
struct Written {
    seen_at: Option<DateTime<Utc>>,
    check_in: Option<blake3::Hash>,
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
    opened: u64,
    connections: HashMap<ConnectionId, Connection>,
    written: HashMap<String, Written>,
    /// How far each connected worker's statuses were taken.
    taken: HashMap<String, Taken>,
    /// Trials waiting for their end, by trial id.
    trials: HashMap<String, TrialWaiter>,
    /// Ejects waiting for their outcome, by request id.
    ejects: HashMap<String, EjectWaiter>,
}

#[derive(Clone, Copy)]
pub(crate) struct OpticalControl<'a> {
    pub id: ConnectionId,
    pub worker: &'a scryer_application::optical::inventory::OpticalWorker,
    /// What the worker works with, which decides whether it takes disc and
    /// menu work.
    pub ffmpeg: &'a Arc<Ffmpeg>,
    pub control: &'a mpsc::Sender<Push>,
    opened: u64,
    releasing: &'a HashMap<String, Releasing>,
}

impl OpticalControl<'_> {
    /// Whether the worker has yet to say it let go of the last job of
    /// `drive`: its reported state is from before then.
    pub(crate) fn releasing(&self, drive: &str) -> bool {
        self.releasing.contains_key(&drive_resource(drive))
    }

    /// The worker's report, with a drive it has yet to let go of shown as
    /// the one being read that it is.
    fn report(&self) -> scryer_application::optical::inventory::OpticalWorker {
        use scryer_transcode_link::checkin::DriveState;
        let mut worker = self.worker.clone();
        for drive in worker
            .optical
            .iter_mut()
            .flat_map(|optical| &mut optical.drives)
        {
            if drive.state == DriveState::Ready && self.releasing(&drive.id) {
                drive.state = DriveState::Reading;
            }
        }
        worker
    }
}

/// The resource a job on `drive` holds on its worker.
pub(crate) fn drive_resource(drive: &str) -> String {
    format!("drive:{drive}")
}

impl Inner {
    /// Whether a status later than `at` was taken from the worker.
    fn overtaken(&self, worker_id: &str, at: StatusAt) -> bool {
        self.taken
            .get(worker_id)
            .is_some_and(|taken| at.numbered() && taken.status > at)
    }

    fn optical_controls(&self) -> impl Iterator<Item = OpticalControl<'_>> {
        self.connections.iter().filter_map(|(&id, conn)| {
            let control = conn.control.as_ref()?;
            if control.is_closed() || self.ended.contains(&conn.worker_id) {
                return None;
            }
            Some(OpticalControl {
                id,
                worker: conn.optical.as_ref()?,
                ffmpeg: conn.ffmpeg.as_ref()?,
                control,
                opened: conn.opened,
                releasing: &conn.releasing,
            })
        })
    }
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
        inner.opened += 1;
        let opened = inner.opened;
        inner.connections.insert(
            id,
            Connection {
                opened,
                worker_id: known.worker_id.clone(),
                name: known.name.clone(),
                closer,
                last_seen: now,
                status: None,
                control: None,
                trials: None,
                optical: None,
                started_at: None,
                ffmpeg: None,
                key_files: None,
                held_keys: Vec::new(),
                makemkv_key: HandedMakeMkvKey::Nothing,
                disc_and_menu_check_in: None,
                releasing: HashMap::new(),
                released_offered: false,
            },
        );
        Some(known)
    }

    /// The connection ended. Returns the worker and when it was last seen,
    /// to be written once, when no other connection of the worker stays
    /// open.
    pub fn close(&self, id: ConnectionId) -> Option<(String, DateTime<Utc>)> {
        let mut inner = self.lock();
        // A trial waiting on this connection has lost its way back.
        inner.trials.retain(|_, waiter| waiter.connection != id);
        inner.ejects.retain(|_, waiter| waiter.connection != id);
        let connection = inner.connections.remove(&id)?;
        if inner.ended.contains(&connection.worker_id)
            || inner
                .connections
                .values()
                .any(|other| other.worker_id == connection.worker_id)
        {
            return None;
        }
        inner.taken.remove(&connection.worker_id);
        let written = inner
            .written
            .entry(connection.worker_id.clone())
            .or_default();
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

    /// The place of the status numbered `seq` that came on connection `id`.
    pub fn status_at(&self, id: ConnectionId, seq: StatusSeq) -> StatusAt {
        let opened = self
            .lock()
            .connections
            .get(&id)
            .map_or(0, |connection| connection.opened);
        StatusAt { opened, seq }
    }

    /// Whether a status later than `at` was taken from the worker, so what
    /// the one at `at` says no longer counts.
    pub fn overtaken(&self, worker_id: &str, at: StatusAt) -> bool {
        self.lock().overtaken(worker_id, at)
    }

    /// A heartbeat arrived: kept in memory only. Its status counts when it
    /// follows the last one taken from the worker, on whichever connection.
    pub fn heartbeat(
        &self,
        id: ConnectionId,
        seq: StatusSeq,
        status: WorkerLiveStatus,
        now: DateTime<Utc>,
    ) -> Heard {
        let mut inner = self.lock();
        let Inner {
            connections, taken, ..
        } = &mut *inner;
        let Some(connection) = connections.get_mut(&id) else {
            return Heard::Ended;
        };
        connection.last_seen = now;
        let at = StatusAt {
            opened: connection.opened,
            seq,
        };
        let taken = taken.entry(connection.worker_id.clone()).or_default();
        if !take_later(&mut taken.status, at) {
            return Heard::Stale;
        }
        let changed = connection.status.as_ref() != Some(&status);
        connection.status = Some(status);
        Heard::Taken { at, changed }
    }

    /// A check-in whose status is numbered `seq` arrived. Returns the place
    /// of its status; `None` when its connection has ended or a later
    /// check-in was taken, so that nothing of it counts. The facts of one
    /// that only a heartbeat overtook still count, and its status does not
    /// ([`Self::overtaken`]).
    pub fn check_in_arrived(
        &self,
        id: ConnectionId,
        seq: StatusSeq,
        now: DateTime<Utc>,
    ) -> Option<StatusAt> {
        let mut inner = self.lock();
        let Inner {
            connections, taken, ..
        } = &mut *inner;
        let connection = connections.get_mut(&id)?;
        connection.last_seen = now;
        let at = StatusAt {
            opened: connection.opened,
            seq,
        };
        let taken = taken.entry(connection.worker_id.clone()).or_default();
        if !take_later(&mut taken.check_in, at) {
            return None;
        }
        take_later(&mut taken.status, at);
        Some(at)
    }

    /// A check-in arrived with facts hashing to `digest`, saying whether
    /// the worker runs trials. Returns the worker when the facts are to be
    /// written: they differ from the last ones written, however long ago
    /// that was. Its status, numbered `seq`, is kept unless it was overtaken.
    pub fn check_in(
        &self,
        id: ConnectionId,
        seq: StatusSeq,
        digest: blake3::Hash,
        status: WorkerLiveStatus,
        trials: bool,
        now: DateTime<Utc>,
    ) -> Option<String> {
        let mut inner = self.lock();
        let connection = inner.connections.get(&id)?;
        let at = StatusAt {
            opened: connection.opened,
            seq,
        };
        let overtaken = inner.overtaken(&connection.worker_id, at);
        let connection = inner.connections.get_mut(&id)?;
        connection.last_seen = now;
        if !overtaken {
            connection.status = Some(status);
        }
        connection.trials = Some(trials);
        let worker_id = connection.worker_id.clone();
        let written = inner.written.entry(worker_id.clone()).or_default();
        if written.check_in == Some(digest) {
            return None;
        }
        written.check_in = Some(digest);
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
            // Nothing has gone down this stream yet.
            connection.makemkv_key = HandedMakeMkvKey::Nothing;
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

    /// Queue the release of these disc reads on every open control stream
    /// whose worker keeps reads. One that cannot take it is offered all
    /// released reads again at its next check-in.
    pub fn release_reads(&self, reads: Vec<ReadId>) {
        let push = Push::ReleaseReads { reads };
        let mut inner = self.lock();
        let Inner {
            connections, ended, ..
        } = &mut *inner;
        for connection in connections.values_mut() {
            if ended.contains(&connection.worker_id) {
                continue;
            }
            if let Some(control) = connection.resumes_reads()
                && control.try_send(push.clone()).is_err()
            {
                connection.released_offered = false;
            }
        }
    }

    /// Whether connection `id` keeps disc reads and was not yet told which
    /// were released while its worker was away.
    pub fn wants_released(&self, id: ConnectionId) -> bool {
        self.lock().connections.get(&id).is_some_and(|connection| {
            !connection.released_offered && connection.resumes_reads().is_some()
        })
    }

    /// Tell connection `id`, unless it was told, which disc reads were
    /// released while its worker was away; none is told by saying nothing.
    pub fn offer_released(&self, id: ConnectionId, reads: Vec<ReadId>) {
        if let Some(connection) = self.lock().connections.get_mut(&id)
            && !connection.released_offered
            && let Some(control) = connection.resumes_reads()
        {
            connection.released_offered =
                reads.is_empty() || control.try_send(Push::ReleaseReads { reads }).is_ok();
        }
    }

    /// Keep connection `id`'s check-in when the worker's ffmpeg does disc
    /// and menu work, previews among it, and forget it when it does not.
    pub fn note_disc_and_menu_work(
        &self,
        id: ConnectionId,
        check_in: &scryer_transcode_link::checkin::CheckIn,
    ) {
        if let Some(conn) = self.lock().connections.get_mut(&id) {
            conn.disc_and_menu_check_in = check_in
                .ffmpeg
                .does_disc_and_menu_work()
                .then(|| Arc::new(check_in.clone()));
        }
    }

    /// The connection's worker said at `now` that its process runs for
    /// `uptime_s` seconds. The earliest start it gave stays: a check-in only
    /// arrives late.
    pub fn note_started(&self, id: ConnectionId, uptime_s: u64, now: DateTime<Utc>) {
        let started = i64::try_from(uptime_s)
            .ok()
            .and_then(chrono::Duration::try_seconds)
            .and_then(|uptime| now.checked_sub_signed(uptime));
        if let (Some(started), Some(conn)) = (started, self.lock().connections.get_mut(&id)) {
            conn.started_at = Some(conn.started_at.map_or(started, |kept| kept.min(started)));
        }
    }

    /// Labels and insertion generations only live with their source connection.
    pub fn note_optical(
        &self,
        id: ConnectionId,
        off: bool,
        optical: Option<scryer_transcode_link::checkin::Optical>,
        ffmpeg: &Ffmpeg,
    ) {
        if let Some(conn) = self.lock().connections.get_mut(&id) {
            conn.ffmpeg = Some(Arc::new(ffmpeg.clone()));
            conn.optical = Some(scryer_application::optical::inventory::OpticalWorker {
                worker_id: conn.worker_id.clone(),
                name: conn.name.clone(),
                off,
                started_at: conn.started_at,
                optical,
            });
        }
    }

    /// Announce the operator's key files down every open control stream
    /// whose worker reports its drives: `files` where Scryer reads discs on
    /// it, none where it does not or the worker reads none. A connection
    /// already told the same set is not told again. `only` limits it to one
    /// connection.
    pub fn announce_key_files(
        &self,
        leases: &scryer_transcode_link::accept::Leases,
        files: &[scryer_transcode_link::keys::KeyFile],
        disabled: &std::collections::BTreeSet<String>,
        only: Option<ConnectionId>,
    ) {
        let mut inner = self.lock();
        let Inner {
            connections, ended, ..
        } = &mut *inner;
        for (id, conn) in connections.iter_mut() {
            if only.is_some_and(|only| only != *id) || ended.contains(&conn.worker_id) {
                continue;
            }
            let Some(control) = conn.control.as_ref().filter(|control| !control.is_closed()) else {
                continue;
            };
            let reads = conn
                .optical
                .as_ref()
                .is_some_and(|optical| !optical.off && optical.optical.is_some());
            let wanted: &[scryer_transcode_link::keys::KeyFile] =
                if reads && !disabled.contains(&conn.worker_id) {
                    files
                } else {
                    &[]
                };
            if conn.key_files.as_deref().unwrap_or(&[]) == wanted {
                continue;
            }
            let Some(push) = leases.announce_key_files(&conn.worker_id, wanted.to_vec()) else {
                continue;
            };
            if control.try_send(push).is_ok() {
                conn.key_files = Some(wanted.to_vec());
                conn.held_keys
                    .retain(|held| wanted.iter().any(|file| file.id == *held));
            }
        }
    }

    /// Whether connection `id`'s worker says it takes a MakeMKV key.
    pub fn takes_makemkv_key(&self, id: ConnectionId) -> bool {
        self.lock()
            .connections
            .get(&id)
            .is_some_and(|conn| match conn.makemkv_registration() {
                None | Some(Registration::Worker) => false,
                Some(Registration::None | Registration::Core | Registration::Unknown) => true,
            })
    }

    /// Hand the MakeMKV key down every open control stream whose worker
    /// takes one and is to hold it, and withdraw it from a worker that
    /// holds it and is not to. A connection already told is not told again;
    /// a worker with a key of its own is told nothing. `only` limits it to
    /// one connection.
    pub fn announce_makemkv_key(&self, offer: &MakeMkvKeyOffer, only: Option<ConnectionId>) {
        let mut inner = self.lock();
        let Inner {
            connections, ended, ..
        } = &mut *inner;
        for (id, conn) in connections.iter_mut() {
            if only.is_some_and(|only| only != *id) || ended.contains(&conn.worker_id) {
                continue;
            }
            let Some(key) = conn.makemkv_key_change(offer.key_for(&conn.worker_id)) else {
                continue;
            };
            let Some(control) = conn.control.as_ref().filter(|control| !control.is_closed()) else {
                continue;
            };
            if control
                .try_send(Push::MakeMkvKey { key: key.clone() })
                .is_ok()
            {
                conn.makemkv_key = key.map_or(HandedMakeMkvKey::Withdrawn, HandedMakeMkvKey::Key);
            }
        }
    }

    /// Withdraw the key files the link lets connection `id`'s worker fetch,
    /// when no other open connection of that worker reads discs. Nothing is
    /// sent: the worker reports no drives and holds none.
    pub fn forget_key_files(
        &self,
        leases: &scryer_transcode_link::accept::Leases,
        id: ConnectionId,
    ) {
        let mut inner = self.lock();
        let Some(worker) = inner
            .connections
            .get(&id)
            .map(|conn| conn.worker_id.clone())
        else {
            return;
        };
        let reads_elsewhere = inner.connections.iter().any(|(other, conn)| {
            *other != id
                && conn.worker_id == worker
                && conn
                    .control
                    .as_ref()
                    .is_some_and(|control| !control.is_closed())
                && conn
                    .key_files
                    .as_ref()
                    .is_some_and(|files| !files.is_empty())
        });
        if reads_elsewhere {
            return;
        }
        let _ = leases.announce_key_files(&worker, Vec::new());
        if let Some(conn) = inner.connections.get_mut(&id) {
            conn.key_files = Some(Vec::new());
            conn.held_keys.clear();
        }
    }

    /// Whether connection `id` reports drives or was handed key files.
    pub fn may_hold_key_files(&self, id: ConnectionId) -> bool {
        self.lock().connections.get(&id).is_some_and(|conn| {
            conn.optical
                .as_ref()
                .is_some_and(|optical| optical.optical.is_some())
                || conn
                    .key_files
                    .as_ref()
                    .is_some_and(|files| !files.is_empty())
        })
    }

    /// The worker on connection `id` holds these of the key files announced
    /// to it.
    pub fn key_files_held(&self, id: ConnectionId, ids: Vec<String>) {
        if let Some(conn) = self.lock().connections.get_mut(&id) {
            let announced = conn.key_files.as_deref().unwrap_or(&[]);
            conn.held_keys = ids
                .into_iter()
                .filter(|held| announced.iter().any(|file| file.id == *held))
                .collect();
        }
    }

    /// The key file ids each connected worker holds, one entry a worker.
    pub fn held_key_files(&self) -> Vec<(String, Vec<String>)> {
        let inner = self.lock();
        let mut held: HashMap<&str, Vec<String>> = HashMap::new();
        for conn in inner.connections.values() {
            if conn.control.is_none() || inner.ended.contains(&conn.worker_id) {
                continue;
            }
            let ids = held.entry(&conn.worker_id).or_default();
            for id in &conn.held_keys {
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
        }
        held.into_iter()
            .map(|(worker, ids)| (worker.to_owned(), ids))
            .collect()
    }

    /// The latest check-in of each worker whose latest open connection
    /// says its ffmpeg does disc and menu work, by worker id.
    pub fn disc_and_menu_check_ins(
        &self,
    ) -> HashMap<String, Arc<scryer_transcode_link::checkin::CheckIn>> {
        let inner = self.lock();
        let mut latest: HashMap<
            &str,
            (u64, Option<&Arc<scryer_transcode_link::checkin::CheckIn>>),
        > = HashMap::new();
        for conn in inner.connections.values() {
            let open = conn
                .control
                .as_ref()
                .is_some_and(|control| !control.is_closed());
            if !open || inner.ended.contains(&conn.worker_id) {
                continue;
            }
            let slot = latest
                .entry(conn.worker_id.as_str())
                .or_insert((conn.opened, conn.disc_and_menu_check_in.as_ref()));
            if conn.opened >= slot.0 {
                *slot = (conn.opened, conn.disc_and_menu_check_in.as_ref());
            }
        }
        latest
            .into_iter()
            .filter_map(|(worker, (_, check_in))| Some((worker.to_owned(), check_in?.clone())))
            .collect()
    }

    pub fn optical_workers(&self) -> Vec<scryer_application::optical::inventory::OpticalWorker> {
        let inner = self.lock();
        let mut latest = HashMap::new();
        for conn in inner.optical_controls() {
            let slot = latest.entry(&conn.worker.worker_id).or_insert(conn);
            if conn.opened > slot.opened {
                *slot = conn;
            }
        }
        latest.into_values().map(|conn| conn.report()).collect()
    }

    /// The job `job` on the worker's `drive` ended here, or is about to:
    /// the drive counts as held until the worker reports that it let go, in
    /// a status that follows `after`, the last one the job's report names. A
    /// job that ended without a report has none to name.
    pub(crate) fn drive_job_ended(&self, worker: &str, drive: &str, job: &str, after: StatusAt) {
        for conn in self.lock().connections.values_mut() {
            if conn.worker_id != worker {
                continue;
            }
            let ended = conn
                .releasing
                .entry(drive_resource(drive))
                .or_insert_with(|| Releasing {
                    job: job.to_owned(),
                    after,
                });
            if ended.job == job {
                // Its lease ends after its report: what that named stands.
                ended.after = ended.after.max(after);
            } else {
                *ended = Releasing {
                    job: job.to_owned(),
                    after,
                };
            }
        }
    }

    /// The worker's `drive` was given a job.
    pub(crate) fn drive_job_given(&self, worker: &str, drive: &str) {
        for conn in self.lock().connections.values_mut() {
            if conn.worker_id == worker {
                conn.releasing.remove(&drive_resource(drive));
            }
        }
    }

    /// Take from a connection's status which drives its worker let go of.
    /// Returns whether it let go of one. A held entry this core cannot read
    /// may be any job, so with one nothing is let go; nor is it by a status
    /// that was overtaken or does not follow the last its job's report names.
    pub fn note_held_jobs(
        &self,
        id: ConnectionId,
        status: &scryer_transcode_link::checkin::Status,
    ) -> bool {
        use scryer_transcode_link::checkin::JobState;
        let mut inner = self.lock();
        let Some(conn) = inner.connections.get(&id) else {
            return false;
        };
        let at = StatusAt {
            opened: conn.opened,
            seq: status.seq,
        };
        if inner.overtaken(&conn.worker_id, at) {
            return false;
        }
        let Some(conn) = inner.connections.get_mut(&id) else {
            return false;
        };
        let held = status.held_jobs();
        if conn.releasing.is_empty() || held.iter().any(|job| matches!(job, JobState::Unknown)) {
            return false;
        }
        let before = conn.releasing.len();
        conn.releasing.retain(|_, ended| {
            !at.follows(ended.after)
                || held.iter().any(
                    |state| matches!(state, JobState::Running { job, .. } if *job == ended.job),
                )
        });
        conn.releasing.len() != before
    }

    /// Whether the worker's last check-in lists its drive `drive`.
    pub(crate) fn lists_drive(&self, worker: &str, drive: &str) -> bool {
        self.with_optical_control(worker, |conn| {
            conn.worker
                .optical
                .as_ref()
                .is_some_and(|optical| optical.drives.iter().any(|listed| listed.id == drive))
        })
        .unwrap_or(false)
    }

    /// Submit only on the connection whose inventory we expose. Pin it
    /// through dispatch so close and check-in cannot race the grant.
    pub(crate) fn with_optical_control<T>(
        &self,
        worker: &str,
        submit: impl FnOnce(OpticalControl<'_>) -> T,
    ) -> Option<T> {
        let inner = self.lock();
        let conn = inner
            .optical_controls()
            .filter(|conn| conn.worker.worker_id == worker)
            .max_by_key(|conn| conn.opened)?;
        Some(submit(conn))
    }

    /// Ask the worker's latest optical connection to eject the disc of
    /// generation `generation` from its drive `drive`. Refused with the
    /// optical code when the worker or drive is not there, the disc
    /// changed, or the push cannot go out.
    pub(crate) fn begin_eject(
        &self,
        worker: &str,
        drive: &str,
        generation: u64,
        request: &str,
    ) -> Result<EjectRequest, OpticalEjectCode> {
        let mut inner = self.lock();
        let (connection, control) = {
            let conn = inner
                .optical_controls()
                .filter(|conn| conn.worker.worker_id == worker)
                .max_by_key(|conn| conn.opened)
                .ok_or(OpticalEjectCode::WorkerDisconnected)?;
            let found = conn
                .worker
                .optical
                .as_ref()
                .filter(|_| !conn.worker.off)
                .and_then(|optical| optical.drives.iter().find(|known| known.id == drive))
                .ok_or(OpticalEjectCode::DriveNotFound)?;
            if found.generation != generation {
                return Err(OpticalEjectCode::DiscChanged);
            }
            (conn.id, conn.control.clone())
        };
        if inner.ejects.contains_key(request) {
            return Err(OpticalEjectCode::DriveBusy);
        }
        control
            .try_send(Push::Eject {
                drive: drive.to_string(),
                generation,
                request: request.to_string(),
            })
            .map_err(|_| OpticalEjectCode::WorkerDisconnected)?;
        let (answer, outcome) = oneshot::channel();
        inner
            .ejects
            .insert(request.to_string(), EjectWaiter { connection, answer });
        Ok(EjectRequest { outcome, control })
    }

    /// An eject's outcome arrived on connection `id`. Returns whether a
    /// waiter took it: one for that request, waiting on that connection.
    pub fn ejected(
        &self,
        id: ConnectionId,
        request: &str,
        outcome: Result<(), OpticalEjectCode>,
    ) -> bool {
        let mut inner = self.lock();
        if inner
            .ejects
            .get(request)
            .is_none_or(|waiter| waiter.connection != id)
        {
            return false;
        }
        inner
            .ejects
            .remove(request)
            .is_some_and(|waiter| waiter.answer.send(outcome).is_ok())
    }

    /// Stop waiting for an eject's outcome.
    pub(crate) fn forget_eject(&self, request: &str) {
        self.lock().ejects.remove(request);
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
        inner.taken.remove(worker_id);
        inner
            .trials
            .retain(|_, waiter| waiter.worker_id != worker_id);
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
                        trials: false,
                    });
            entry.trials |= connection.trials == Some(true);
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

    /// Push a trial down the newest connection of the worker whose check-in
    /// said it runs trials and whose control stream is open, and keep a
    /// waiter for its end. The waiter goes when the end arrives, when that
    /// connection closes, when the worker ends, or by [`Self::forget_trial`].
    /// With `stop` already asked for, nothing is pushed and the trial has
    /// ended as cancelled. It is read under the lock [`Self::cancel_trial`]
    /// takes, so a stop asked for before that call is seen here or finds the
    /// waiter there.
    pub fn begin_trial(
        &self,
        worker_id: &str,
        trial_id: &str,
        spec: &TrialSpec,
        stop: &TrialStop,
    ) -> Result<oneshot::Receiver<TrialEnd>, TrialUnavailable> {
        let mut inner = self.lock();
        if stop.asked() {
            let (answer, ended) = oneshot::channel();
            let _ = answer.send(TrialEnd::Refused {
                code: TRIAL_CANCELLED.to_string(),
                detail: "the trial was cancelled before it reached the worker".to_string(),
                argument: None,
                accepted: None,
            });
            return Ok(ended);
        }
        if inner.ended.contains(worker_id) {
            return Err(TrialUnavailable::NotConnected);
        }
        let (mut checked_in, mut runs_trials) = (false, false);
        let mut chosen: Option<(ConnectionId, DateTime<Utc>)> = None;
        for (id, connection) in &inner.connections {
            if connection.worker_id != worker_id {
                continue;
            }
            match connection.trials {
                None => continue,
                Some(false) => {
                    checked_in = true;
                    continue;
                }
                Some(true) => (checked_in, runs_trials) = (true, true),
            }
            let open = connection
                .control
                .as_ref()
                .is_some_and(|control| !control.is_closed());
            if open && chosen.is_none_or(|(_, seen)| connection.last_seen > seen) {
                chosen = Some((*id, connection.last_seen));
            }
        }
        let Some((connection, _)) = chosen else {
            return Err(if checked_in && !runs_trials {
                TrialUnavailable::TooOld
            } else {
                TrialUnavailable::NotConnected
            });
        };
        let push = Push::Trial {
            trial: trial_id.to_string(),
            spec: spec.clone(),
        };
        let sent = inner
            .connections
            .get(&connection)
            .and_then(|connection| connection.control.as_ref())
            .is_some_and(|control| control.try_send(push).is_ok());
        if !sent {
            return Err(TrialUnavailable::NotConnected);
        }
        let (answer, waiting) = oneshot::channel();
        inner.trials.insert(
            trial_id.to_string(),
            TrialWaiter {
                worker_id: worker_id.to_string(),
                connection,
                answer,
            },
        );
        Ok(waiting)
    }

    /// A trial's end arrived on connection `id`. Returns whether a waiter
    /// took it: one for that trial, waiting on that connection.
    pub fn trial_ended(&self, id: ConnectionId, trial_id: &str, end: TrialEnd) -> bool {
        let mut inner = self.lock();
        if inner
            .trials
            .get(trial_id)
            .is_none_or(|waiter| waiter.connection != id)
        {
            return false;
        }
        inner
            .trials
            .remove(trial_id)
            .is_some_and(|waiter| waiter.answer.send(end).is_ok())
    }

    /// Ask the worker the waiting trial `trial_id` went to, on the
    /// connection it went down, to stop it. Returns whether the push went
    /// out, or `None` when no such trial waits. The waiter stays: the
    /// trial's end arrives as any other.
    pub fn cancel_trial(&self, trial_id: &str) -> Option<bool> {
        let inner = self.lock();
        let waiter = inner.trials.get(trial_id)?;
        let push = Push::CancelTrial {
            trial: trial_id.to_string(),
        };
        Some(
            inner
                .connections
                .get(&waiter.connection)
                .and_then(|connection| connection.control.as_ref())
                .is_some_and(|control| control.try_send(push).is_ok()),
        )
    }

    /// Stop waiting for a trial's end.
    pub fn forget_trial(&self, trial_id: &str) {
        self.lock().trials.remove(trial_id);
    }

    /// How many trials wait for their end.
    #[cfg(test)]
    fn waiting_trials(&self) -> usize {
        self.lock().trials.len()
    }
}

/// An ffmpeg that does disc and menu work.
#[cfg(test)]
pub(crate) fn disc_ffmpeg() -> Ffmpeg {
    use scryer_transcode_link::checkin::{FfmpegSource, ForkLevel};
    Ffmpeg {
        found: true,
        fork: Some(ForkLevel::DISC_AND_MENU_WORK),
        ..Ffmpeg::missing(FfmpegSource::Bundled)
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

    /// A connected, idle worker, enrolled or started, writes nothing across
    /// any number of heartbeats and repeated check-ins, while its last-seen
    /// time kept in memory moves on; closing writes that time once.
    #[test]
    fn an_idle_connected_worker_writes_nothing_until_it_closes() {
        for worker in ["worker-a", "ssh:synthetic-host"] {
            let registry = Registry::default();
            let start = Utc::now();
            registry.remember("fp", known(worker));
            registry.open(1, "fp", Closer::default(), start).unwrap();
            let facts = blake3::hash(b"facts");
            let status = WorkerLiveStatus::default();
            assert_eq!(
                registry.check_in(1, StatusSeq::default(), facts, status.clone(), true, start),
                Some(worker.to_string()),
                "its first check-in is written"
            );
            let mut now = start;
            for beat in 1..=2_000 {
                now = start + Duration::seconds(15 * beat);
                registry.heartbeat(1, StatusSeq::default(), status.clone(), now);
                if beat % 40 == 0 {
                    assert_eq!(
                        registry.check_in(
                            1,
                            StatusSeq::default(),
                            facts,
                            status.clone(),
                            true,
                            now
                        ),
                        None,
                        "{worker}"
                    );
                }
            }
            assert_eq!(registry.live()[worker].last_seen_at, now, "{worker}");
            assert_eq!(
                registry.check_in(
                    1,
                    StatusSeq::default(),
                    blake3::hash(b"other"),
                    status,
                    true,
                    now
                ),
                Some(worker.to_string()),
                "changed facts are written"
            );
            let last = now + Duration::seconds(15);
            registry.heartbeat(1, StatusSeq::default(), WorkerLiveStatus::default(), last);
            assert_eq!(registry.close(1), Some((worker.to_string(), last)));

            // A connection that closes right after a written check-in, with
            // nothing newer, still writes once on close.
            registry.open(2, "fp", Closer::default(), last).unwrap();
            let later = last + Duration::seconds(15);
            assert_eq!(
                registry.check_in(
                    2,
                    StatusSeq::default(),
                    blake3::hash(b"third"),
                    WorkerLiveStatus::default(),
                    true,
                    later
                ),
                Some(worker.to_string())
            );
            assert_eq!(registry.close(2), Some((worker.to_string(), later)));
        }
    }

    fn paused(paused: bool) -> WorkerLiveStatus {
        WorkerLiveStatus {
            health_problems: paused
                .then_some(scryer_application::transcoding::workers::check_in::WorkerHealth::Paused)
                .into_iter()
                .collect(),
            ..WorkerLiveStatus::default()
        }
    }

    fn worker_a(connections: impl IntoIterator<Item = ConnectionId>) -> Registry {
        let registry = Registry::default();
        registry.remember("fp-a", known("worker-a"));
        for id in connections {
            registry
                .open(id, "fp-a", Closer::default(), Utc::now())
                .unwrap();
        }
        registry
    }

    fn is_taken(heard: Heard) -> bool {
        matches!(heard, Heard::Taken { .. })
    }

    /// A status counts once, and only when it is later than the last one that
    /// did. One that does not count still says the worker is there.
    #[test]
    fn a_status_that_is_not_newer_than_the_last_is_dropped() {
        let registry = worker_a([1]);
        let start = Utc::now();
        let beat = |seq, status, after| {
            registry.heartbeat(1, StatusSeq(seq), status, start + Duration::seconds(after))
        };
        assert!(is_taken(beat(2, paused(true), 0)));
        for (seq, after) in [(1, 1), (2, 2)] {
            assert_eq!(beat(seq, paused(false), after), Heard::Stale, "{seq}");
        }
        let live = &registry.live()["worker-a"];
        assert_eq!(live.last_seen_at, start + Duration::seconds(2));
        assert_eq!(live.status, Some(paused(true)));
        assert!(matches!(
            beat(9, paused(false), 3),
            Heard::Taken { changed: true, .. }
        ));
        assert_eq!(registry.live()["worker-a"].status, Some(paused(false)));
    }

    #[test]
    fn a_status_without_a_number_is_always_taken() {
        let registry = worker_a([1]);
        for wanted in [true, false, true] {
            let heard = registry.heartbeat(1, StatusSeq(0), paused(wanted), Utc::now());
            let Heard::Taken { at, changed: true } = heard else {
                panic!("{heard:?}");
            };
            assert!(!registry.overtaken("worker-a", at));
            assert_eq!(registry.live()["worker-a"].status, Some(paused(wanted)));
        }
        assert!(
            registry
                .check_in_arrived(1, StatusSeq(0), Utc::now())
                .is_some()
        );
        assert!(
            registry
                .check_in_arrived(1, StatusSeq(0), Utc::now())
                .is_some()
        );
    }

    /// The numbers go on over a reconnect and start again with the worker:
    /// the first status of a later connection is taken either way, and none
    /// of an earlier one is after it.
    #[test]
    fn a_later_connections_statuses_follow_an_earlier_ones() {
        for first in [41, 1] {
            let registry = worker_a([1, 2]);
            let beat = |id, seq| {
                registry.heartbeat(id, StatusSeq(seq), WorkerLiveStatus::default(), Utc::now())
            };
            assert!(is_taken(beat(1, 40)));
            assert!(is_taken(beat(2, first)), "{first}");
            assert_eq!(beat(1, 42), Heard::Stale, "{first}");
            assert_eq!(beat(2, first), Heard::Stale, "{first}");
            assert!(is_taken(beat(2, first + 1)), "{first}");
        }
    }

    /// A heartbeat carries no facts, so those of a check-in it overtook still
    /// count while its status does not. Nothing of a check-in counts after a
    /// later one.
    #[test]
    fn a_check_in_a_heartbeat_overtook_gives_its_facts_and_not_its_status() {
        let registry = worker_a([1]);
        let now = Utc::now();
        registry.heartbeat(1, StatusSeq(3), paused(true), now);
        let at = registry.check_in_arrived(1, StatusSeq(2), now).unwrap();
        assert!(registry.overtaken("worker-a", at));
        let facts = blake3::hash(b"facts");
        assert_eq!(
            registry.check_in(1, StatusSeq(2), facts, paused(false), true, now),
            Some("worker-a".to_string())
        );
        assert_eq!(registry.live()["worker-a"].status, Some(paused(true)));
        for seq in [1, 2] {
            assert_eq!(registry.check_in_arrived(1, StatusSeq(seq), now), None);
        }
        let at = registry.check_in_arrived(1, StatusSeq(4), now).unwrap();
        assert!(!registry.overtaken("worker-a", at));
        registry.check_in(1, StatusSeq(4), facts, paused(false), true, now);
        assert_eq!(registry.live()["worker-a"].status, Some(paused(false)));
    }

    /// One entry is kept per connected worker, and none after it.
    #[test]
    fn how_far_a_worker_was_heard_goes_with_its_last_connection() {
        let registry = worker_a([1, 2]);
        let beat = |id| {
            registry.heartbeat(id, StatusSeq(1), WorkerLiveStatus::default(), Utc::now());
            registry.lock().taken.len()
        };
        assert_eq!((beat(1), beat(2)), (1, 1));
        registry.close(2);
        assert_eq!(registry.lock().taken.len(), 1);
        registry.close(1);
        assert_eq!(registry.lock().taken.len(), 0);
        registry
            .open(3, "fp-a", Closer::default(), Utc::now())
            .unwrap();
        assert_eq!(beat(3), 1);
        registry.end("worker-a");
        assert_eq!(registry.lock().taken.len(), 0);
    }

    #[test]
    fn optical_inventory_tracks_only_live_control_streams() {
        let registry = Registry::default();
        registry.remember("fp-a", known("worker-a"));
        registry
            .open(1, "fp-a", Closer::default(), Utc::now())
            .unwrap();
        registry.note_optical(1, true, None, &crate::registry::disc_ffmpeg());
        assert!(registry.optical_workers().is_empty());
        let (send, _receive) = mpsc::channel(1);
        registry.set_control(1, send);
        assert!(registry.optical_workers()[0].off);
        registry.note_optical(
            1,
            false,
            Some(scryer_transcode_link::checkin::Optical {
                menu_clips: false,
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract: 1,
                readers: vec![],
                drives: vec![],
            }),
            &crate::registry::disc_ffmpeg(),
        );
        assert!(registry.optical_workers()[0].optical.is_some());
        registry.close(1);
        assert!(registry.optical_workers().is_empty());
    }

    /// When a worker's process started is reckoned from how long it says it
    /// runs; the earliest reckoning stays, as a check-in only arrives late.
    #[test]
    fn a_workers_start_is_the_earliest_its_check_ins_give() {
        let registry = Registry::default();
        registry.remember("fp-a", known("worker-a"));
        registry
            .open(1, "fp-a", Closer::default(), Utc::now())
            .unwrap();
        let (send, _receive) = mpsc::channel(1);
        registry.set_control(1, send);
        let started = DateTime::from_timestamp(1_750_000_000, 0).unwrap();
        for (uptime, late) in [(10, 2), (20, 0), (30, 5)] {
            let now = started + chrono::Duration::seconds(uptime + late);
            registry.note_started(1, uptime as u64, now);
        }
        registry.note_started(1, u64::MAX, started);
        registry.note_optical(1, false, None, &crate::registry::disc_ffmpeg());
        assert_eq!(registry.optical_workers()[0].started_at, Some(started));
    }

    #[test]
    fn the_same_check_in_is_not_written_twice() {
        let registry = Registry::default();
        let start = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), start).unwrap();
        let facts = blake3::hash(b"facts");
        assert!(
            registry
                .check_in(
                    1,
                    StatusSeq::default(),
                    facts,
                    WorkerLiveStatus::default(),
                    false,
                    start
                )
                .is_some()
        );
        assert!(
            registry
                .check_in(
                    1,
                    StatusSeq::default(),
                    facts,
                    WorkerLiveStatus::default(),
                    false,
                    start
                )
                .is_none()
        );
        assert!(
            registry
                .check_in(
                    1,
                    StatusSeq::default(),
                    blake3::hash(b"other"),
                    WorkerLiveStatus::default(),
                    false,
                    start
                )
                .is_some()
        );
        registry.write_failed("worker-a");
        assert!(
            registry
                .check_in(
                    1,
                    StatusSeq::default(),
                    blake3::hash(b"other"),
                    WorkerLiveStatus::default(),
                    false,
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
        registry.heartbeat(1, StatusSeq::default(), WorkerLiveStatus::default(), start);
        let later = start + Duration::seconds(40);
        registry.heartbeat(1, StatusSeq::default(), WorkerLiveStatus::default(), later);
        assert_eq!(registry.close(2), None);
        assert_eq!(registry.close(1), Some(("worker-a".to_string(), later)));
    }

    /// A registry holding worker-a on connection 1, checked in with
    /// `trials`, with an open control stream.
    fn trialable(trials: bool) -> (Registry, mpsc::Receiver<Push>) {
        let registry = Registry::default();
        let now = Utc::now();
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), now).unwrap();
        registry.check_in(
            1,
            StatusSeq::default(),
            blake3::hash(b"facts"),
            WorkerLiveStatus::default(),
            trials,
            now,
        );
        let (control, pushed) = mpsc::channel(4);
        registry.set_control(1, control);
        (registry, pushed)
    }

    fn passed() -> TrialEnd {
        TrialEnd::Passed {
            frames: Some(48),
            out_time_us: Some(2_000_000),
        }
    }

    #[test]
    fn a_trial_goes_down_the_control_stream_and_its_end_answers_it() {
        let (registry, mut pushed) = trialable(true);
        assert!(registry.live()["worker-a"].trials);
        let mut answer = registry
            .begin_trial(
                "worker-a",
                "trial-1",
                &TrialSpec::default(),
                &TrialStop::default(),
            )
            .unwrap();
        match pushed.try_recv().unwrap() {
            Push::Trial { trial, spec } => {
                assert_eq!(trial, "trial-1");
                assert_eq!(spec, TrialSpec::default());
            }
            other => panic!("pushed {other:?}"),
        }
        // An end for another trial, or on another connection, is not this
        // trial's.
        assert!(!registry.trial_ended(1, "trial-2", passed()));
        assert!(!registry.trial_ended(2, "trial-1", passed()));
        assert!(answer.try_recv().is_err());
        assert!(registry.trial_ended(1, "trial-1", passed()));
        assert_eq!(answer.try_recv().unwrap(), passed());
        assert_eq!(registry.waiting_trials(), 0);
    }

    #[test]
    fn a_worker_that_does_not_run_trials_is_too_old() {
        let (registry, mut pushed) = trialable(false);
        assert!(!registry.live()["worker-a"].trials);
        assert_eq!(
            registry
                .begin_trial(
                    "worker-a",
                    "trial-1",
                    &TrialSpec::default(),
                    &TrialStop::default()
                )
                .unwrap_err(),
            TrialUnavailable::TooOld
        );
        assert!(pushed.try_recv().is_err());
        assert_eq!(registry.waiting_trials(), 0);
    }

    #[test]
    fn a_worker_not_checked_in_or_without_control_is_not_connected() {
        let registry = Registry::default();
        let now = Utc::now();
        let unavailable = |registry: &Registry| {
            registry
                .begin_trial(
                    "worker-a",
                    "trial-1",
                    &TrialSpec::default(),
                    &TrialStop::default(),
                )
                .unwrap_err()
        };
        assert_eq!(unavailable(&registry), TrialUnavailable::NotConnected);
        registry.remember("fp-a", known("worker-a"));
        registry.open(1, "fp-a", Closer::default(), now).unwrap();
        // Connected, not checked in yet.
        assert_eq!(unavailable(&registry), TrialUnavailable::NotConnected);
        registry.check_in(
            1,
            StatusSeq::default(),
            blake3::hash(b"facts"),
            WorkerLiveStatus::default(),
            true,
            now,
        );
        // Checked in, no control stream.
        assert_eq!(unavailable(&registry), TrialUnavailable::NotConnected);
        // A control stream whose other end has gone.
        let (control, pushed) = mpsc::channel(4);
        registry.set_control(1, control);
        drop(pushed);
        assert_eq!(unavailable(&registry), TrialUnavailable::NotConnected);
        assert_eq!(registry.waiting_trials(), 0);
    }

    #[test]
    fn closing_the_connection_or_ending_the_worker_drops_the_wait() {
        let (registry, _pushed) = trialable(true);
        let mut answer = registry
            .begin_trial(
                "worker-a",
                "trial-1",
                &TrialSpec::default(),
                &TrialStop::default(),
            )
            .unwrap();
        registry.close(1);
        assert_eq!(registry.waiting_trials(), 0);
        assert!(matches!(
            answer.try_recv(),
            Err(oneshot::error::TryRecvError::Closed)
        ));

        let (registry, _pushed) = trialable(true);
        let mut answer = registry
            .begin_trial(
                "worker-a",
                "trial-1",
                &TrialSpec::default(),
                &TrialStop::default(),
            )
            .unwrap();
        registry.end("worker-a");
        assert_eq!(registry.waiting_trials(), 0);
        assert!(matches!(
            answer.try_recv(),
            Err(oneshot::error::TryRecvError::Closed)
        ));
        assert_eq!(
            registry
                .begin_trial(
                    "worker-a",
                    "trial-2",
                    &TrialSpec::default(),
                    &TrialStop::default()
                )
                .unwrap_err(),
            TrialUnavailable::NotConnected
        );
    }

    #[test]
    fn a_trial_stopped_before_it_is_pushed_never_reaches_the_worker() {
        let (registry, mut pushed) = trialable(true);
        let stop = TrialStop::default();
        stop.ask();
        assert_eq!(registry.cancel_trial("trial-1"), None);
        let mut answer = registry
            .begin_trial("worker-a", "trial-1", &TrialSpec::default(), &stop)
            .unwrap();
        assert!(matches!(
            answer.try_recv().unwrap(),
            TrialEnd::Refused { code, .. } if code == TRIAL_CANCELLED
        ));
        assert!(pushed.try_recv().is_err(), "nothing is pushed");
        assert_eq!(registry.waiting_trials(), 0);
    }

    #[test]
    fn a_trial_stopped_after_it_is_pushed_is_cancelled_on_its_worker() {
        let (registry, mut pushed) = trialable(true);
        let stop = TrialStop::default();
        let _answer = registry
            .begin_trial("worker-a", "trial-1", &TrialSpec::default(), &stop)
            .unwrap();
        stop.ask();
        assert_eq!(registry.cancel_trial("trial-1"), Some(true));
        assert!(matches!(pushed.try_recv().unwrap(), Push::Trial { .. }));
        assert!(matches!(
            pushed.try_recv().unwrap(),
            Push::CancelTrial { trial } if trial == "trial-1"
        ));
        assert_eq!(registry.waiting_trials(), 1, "its end still arrives");
    }

    #[test]
    fn a_forgotten_trial_takes_no_end() {
        let (registry, _pushed) = trialable(true);
        let _answer = registry
            .begin_trial(
                "worker-a",
                "trial-1",
                &TrialSpec::default(),
                &TrialStop::default(),
            )
            .unwrap();
        registry.forget_trial("trial-1");
        assert_eq!(registry.waiting_trials(), 0);
        assert!(!registry.trial_ended(1, "trial-1", passed()));
    }

    /// Key files go only to a connected worker that reports drives and
    /// that Scryer reads discs on; the same set is announced once, a
    /// changed one again, and a worker turned off is told it holds none.
    #[test]
    fn key_files_are_offered_only_to_workers_that_read_discs() {
        use scryer_transcode_link::api::Route;
        use scryer_transcode_link::keys::KeyFile;
        use std::collections::BTreeSet;

        let registry = Registry::default();
        let leases = scryer_transcode_link::accept::Leases::default();
        let now = Utc::now();
        let mut streams = Vec::new();
        for (id, worker, drives) in [(1, "reader", true), (2, "plain", false)] {
            let fingerprint = format!("fp-{worker}");
            registry.remember(&fingerprint, known(worker));
            registry
                .open(id, &fingerprint, Closer::default(), now)
                .unwrap();
            let (sender, pushes) = mpsc::channel(8);
            registry.set_control(id, sender);
            let optical = drives.then(|| scryer_transcode_link::checkin::Optical {
                menu_clips: false,
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract: scryer_transcode_link::checkin::OPTICAL_CONTRACT,
                readers: vec![],
                drives: vec![],
            });
            registry.note_optical(id, false, optical, &crate::registry::disc_ffmpeg());
            streams.push(pushes);
        }
        let file = KeyFile::new("k1", b"synthetic key bytes");
        let fetch = |worker| {
            leases.authorize(
                worker,
                Route::KeyFile {
                    id: "k1".into(),
                    offset: 0,
                    length: 4,
                },
            )
        };
        let none = BTreeSet::new();
        assert!(registry.may_hold_key_files(1));
        assert!(!registry.may_hold_key_files(2));

        registry.announce_key_files(&leases, std::slice::from_ref(&file), &none, None);
        assert_eq!(
            streams[0].try_recv().unwrap(),
            Push::KeyFiles {
                files: vec![file.clone()]
            }
        );
        assert!(streams[1].try_recv().is_err());
        assert!(fetch("reader").is_ok());
        assert!(fetch("plain").is_err());

        // The same set again is not pushed again.
        registry.announce_key_files(&leases, std::slice::from_ref(&file), &none, Some(1));
        assert!(streams[0].try_recv().is_err());

        // Only announced ids count as held.
        registry.key_files_held(1, vec!["k1".into(), "other".into()]);
        assert_eq!(
            registry
                .held_key_files()
                .into_iter()
                .find(|(w, _)| w == "reader"),
            Some(("reader".to_string(), vec!["k1".to_string()]))
        );

        // Turned off on Scryer's side: the worker is told it holds none.
        let disabled = BTreeSet::from(["reader".to_string()]);
        registry.announce_key_files(&leases, std::slice::from_ref(&file), &disabled, None);
        assert_eq!(
            streams[0].try_recv().unwrap(),
            Push::KeyFiles { files: vec![] }
        );
        assert!(fetch("reader").is_err());
        assert!(
            registry
                .held_key_files()
                .iter()
                .all(|(_, ids)| ids.is_empty())
        );
        assert!(registry.may_hold_key_files(1));
    }

    /// A worker handed key files that comes back reporting no drives can
    /// no longer fetch them: its new connection withdraws the grant.
    #[test]
    fn a_worker_back_without_drives_loses_its_key_file_grant() {
        use scryer_transcode_link::api::Route;
        use scryer_transcode_link::keys::KeyFile;
        use std::collections::BTreeSet;

        let registry = Registry::default();
        let leases = scryer_transcode_link::accept::Leases::default();
        let now = Utc::now();
        registry.remember("fp-reader", known("reader"));
        let connect = |id, drives: bool| {
            registry
                .open(id, "fp-reader", Closer::default(), now)
                .unwrap();
            let (sender, pushes) = mpsc::channel(8);
            registry.set_control(id, sender);
            let optical = drives.then(|| scryer_transcode_link::checkin::Optical {
                menu_clips: false,
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract: scryer_transcode_link::checkin::OPTICAL_CONTRACT,
                readers: vec![],
                drives: vec![],
            });
            registry.note_optical(id, false, optical, &crate::registry::disc_ffmpeg());
            pushes
        };
        let fetch = || {
            leases.authorize(
                "reader",
                Route::KeyFile {
                    id: "k1".into(),
                    offset: 0,
                    length: 4,
                },
            )
        };
        let first = connect(1, true);
        let file = KeyFile::new("k1", b"synthetic key bytes");
        registry.announce_key_files(&leases, std::slice::from_ref(&file), &BTreeSet::new(), None);
        assert!(fetch().is_ok());
        drop(first);
        registry.close(1);

        let mut second = connect(2, false);
        assert!(!registry.may_hold_key_files(2));
        registry.forget_key_files(&leases, 2);
        assert!(fetch().is_err(), "the earlier grant is gone");
        assert!(second.try_recv().is_err(), "nothing is pushed");
        assert!(
            registry
                .held_key_files()
                .iter()
                .all(|(_, ids)| ids.is_empty())
        );
    }

    const MAKEMKV_KEY: &str = "T-synthetic-fixture-key";

    /// Connection `id` of `worker`, checked in with a MakeMKV reader that
    /// says `registration`, and its control stream.
    fn makemkv_worker(
        registry: &Registry,
        id: ConnectionId,
        worker: &str,
        registration: Option<Registration>,
    ) -> mpsc::Receiver<Push> {
        let fingerprint = format!("fp-{worker}");
        registry.remember(&fingerprint, known(worker));
        registry
            .open(id, &fingerprint, Closer::default(), Utc::now())
            .unwrap();
        let (sender, pushes) = mpsc::channel(8);
        registry.set_control(id, sender);
        makemkv_says(registry, id, registration);
        pushes
    }

    fn makemkv_says(registry: &Registry, id: ConnectionId, registration: Option<Registration>) {
        use scryer_transcode_link::checkin::{OPTICAL_CONTRACT, Optical, Reader, ReaderMissing};
        registry.note_optical(
            id,
            false,
            Some(Optical {
                menu_clips: false,
                menu_pages: false,
                contract: OPTICAL_CONTRACT,
                readers: vec![Reader {
                    kind: ReaderKind::MakeMkv,
                    version: None,
                    ready: false,
                    missing: ReaderMissing::Registration,
                    registration,
                    title_read: false,
                    key_unused: false,
                }],
                drives: vec![],
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
            }),
            &crate::registry::disc_ffmpeg(),
        );
    }

    fn offer(key: Option<&str>) -> MakeMkvKeyOffer {
        MakeMkvKeyOffer {
            key: key.map(|key| MakeMkvKey::parse(key).expect("a synthetic key")),
            ..MakeMkvKeyOffer::default()
        }
    }

    fn key_push(key: Option<&str>) -> Push {
        Push::MakeMkvKey {
            key: offer(key).key,
        }
    }

    /// The key goes to a worker without one, once; a changed key goes
    /// again, and a removed one is withdrawn, once.
    #[test]
    fn the_makemkv_key_is_handed_once_changed_and_withdrawn() {
        let registry = Registry::default();
        let mut pushes = makemkv_worker(&registry, 1, "reader", Some(Registration::None));
        assert!(registry.takes_makemkv_key(1));

        registry.announce_makemkv_key(&offer(None), Some(1));
        assert!(pushes.try_recv().is_err(), "no key is kept");

        registry.announce_makemkv_key(&offer(Some(MAKEMKV_KEY)), Some(1));
        assert_eq!(pushes.try_recv().unwrap(), key_push(Some(MAKEMKV_KEY)));
        // Its check-in answers the push; the next ones change nothing.
        for said in [Registration::None, Registration::Core, Registration::Core] {
            makemkv_says(&registry, 1, Some(said));
            registry.announce_makemkv_key(&offer(Some(MAKEMKV_KEY)), Some(1));
            assert!(pushes.try_recv().is_err(), "{said:?}");
        }

        let next = "T-synthetic-fixture-key-2";
        registry.announce_makemkv_key(&offer(Some(next)), None);
        assert_eq!(pushes.try_recv().unwrap(), key_push(Some(next)));

        registry.announce_makemkv_key(&offer(None), None);
        assert_eq!(pushes.try_recv().unwrap(), key_push(None));
        for said in [Registration::Core, Registration::None] {
            makemkv_says(&registry, 1, Some(said));
            registry.announce_makemkv_key(&offer(None), Some(1));
            assert!(pushes.try_recv().is_err(), "{said:?}");
        }
    }

    /// A worker with its own key, one that takes none, one that reads no
    /// discs and one Scryer reads no disc on are handed nothing.
    #[test]
    fn the_makemkv_key_goes_only_to_workers_that_take_it() {
        let registry = Registry::default();
        let mut own = makemkv_worker(&registry, 1, "own-key", Some(Registration::Worker));
        let mut old = makemkv_worker(&registry, 2, "takes-none", None);
        let mut plain = makemkv_worker(&registry, 3, "no-discs", Some(Registration::None));
        registry.note_optical(3, false, None, &crate::registry::disc_ffmpeg());
        let mut off = makemkv_worker(&registry, 4, "turned-off", Some(Registration::None));
        let mut takes = makemkv_worker(&registry, 5, "takes", Some(Registration::None));
        for id in [1, 2, 3] {
            assert!(!registry.takes_makemkv_key(id), "{id}");
        }
        let mut offered = offer(Some(MAKEMKV_KEY));
        offered.disabled_workers.insert("turned-off".into());
        registry.announce_makemkv_key(&offered, None);
        for pushes in [&mut own, &mut old, &mut plain, &mut off] {
            assert!(pushes.try_recv().is_err());
        }
        assert_eq!(takes.try_recv().unwrap(), key_push(Some(MAKEMKV_KEY)));

        // Turned off after it was handed the key: withdrawn from it alone.
        offered.disabled_workers.insert("takes".into());
        registry.announce_makemkv_key(&offered, None);
        assert_eq!(takes.try_recv().unwrap(), key_push(None));
        assert!(off.try_recv().is_err());
    }

    /// A worker that links up again is handed the key again, or told to
    /// drop the one an earlier connection left it.
    #[test]
    fn a_worker_back_is_told_of_the_makemkv_key_again() {
        let registry = Registry::default();
        let first = makemkv_worker(&registry, 1, "reader", Some(Registration::None));
        registry.announce_makemkv_key(&offer(Some(MAKEMKV_KEY)), None);
        drop(first);
        registry.close(1);

        let mut second = makemkv_worker(&registry, 2, "reader", Some(Registration::Core));
        registry.announce_makemkv_key(&offer(Some(MAKEMKV_KEY)), Some(2));
        assert_eq!(second.try_recv().unwrap(), key_push(Some(MAKEMKV_KEY)));
        drop(second);
        registry.close(2);

        // The key was removed while it was away.
        let mut third = makemkv_worker(&registry, 3, "reader", Some(Registration::Core));
        registry.announce_makemkv_key(&offer(None), Some(3));
        assert_eq!(third.try_recv().unwrap(), key_push(None));
        registry.announce_makemkv_key(&offer(None), Some(3));
        assert!(third.try_recv().is_err());
    }

    #[test]
    fn a_connection_does_not_print_the_makemkv_key() {
        let key = MakeMkvKey::parse(MAKEMKV_KEY).unwrap();
        let handed = HandedMakeMkvKey::Key(key.clone());
        assert!(handed.is(&key));
        let push = Push::MakeMkvKey { key: Some(key) };
        assert!(!format!("{handed:?} {push:?}").contains(MAKEMKV_KEY));
    }
}
