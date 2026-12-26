//! A share held in memory that a test mounts like a real one: the same
//! backend and the same connection handling, over the share client's own
//! in-memory server. Its failures are chosen by the test, at exact calls and
//! never after a time, and every call made of it is counted.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use smb_share::{DialRefused, MemoryShare, NamePolicy, Share, ShareError, SharePath};

use super::driver::{Connect, Link, run};
use super::{ShareBackend, ShareCall, ShareTimings};
use crate::Disk;
use crate::network::{DEFAULT_SHARE_PORT, NetworkShare};

/// The room the share says it has. Nothing is set aside for it.
const TOTAL_BYTES: u64 = 1024 * 1024 * 1024;

/// How a [`TestShare`] refuses a new connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectRefusal {
    ConnectionRefused,
    HostUnreachable,
    HostNotFound,
    SignInRefused,
    ShareNotFound,
    /// The server takes the connection and stops answering.
    TimedOut,
}

impl ConnectRefusal {
    fn error(self) -> ShareError {
        match self {
            Self::ConnectionRefused => ShareError::Dial(DialRefused::Refused),
            Self::HostUnreachable => ShareError::Dial(DialRefused::Unreachable),
            Self::HostNotFound => ShareError::Dial(DialRefused::NameNotFound),
            Self::SignInRefused => ShareError::SignInRefused,
            Self::ShareNotFound => ShareError::ShareNotFound,
            Self::TimedOut => ShareError::ServerUnresponsive,
        }
    }
}

/// How a [`TestShare`] refuses one kind of call. The call changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallRefusal {
    AccessDenied,
    /// Another program holds the file open.
    InUse,
    NoRoom,
    /// The server cannot do this at all.
    Unsupported,
    /// The server stops answering, which also ends the connection.
    TimedOut,
}

impl CallRefusal {
    fn error(self) -> ShareError {
        match self {
            Self::AccessDenied => ShareError::AccessDenied,
            Self::InUse => ShareError::InUse,
            Self::NoRoom => ShareError::NoRoom,
            Self::Unsupported => ShareError::LinksUnsupported,
            Self::TimedOut => ShareError::ServerUnresponsive,
        }
    }
}

/// When a [`TestShare`] loses the connection a call is made on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LostAnswer {
    /// Before the server carried the call out.
    BeforeItRan,
    /// After it did: the change was made and only the answer is lost.
    AfterItRan,
}

/// What a test has a share do, and what was asked of the share.
#[derive(Default)]
pub(super) struct Script {
    state: Mutex<ScriptState>,
}

#[derive(Default)]
struct ScriptState {
    connections: u64,
    /// Every call so far. Never reset: `losses` counts by it.
    made: u64,
    calls: BTreeMap<ShareCall, u64>,
    refusals: BTreeMap<ShareCall, CallRefusal>,
    /// The calls that lose their connection, by their place in `made`.
    losses: BTreeMap<u64, LostAnswer>,
    connect_refusal: Option<ConnectRefusal>,
    /// The connection in use is gone; the next call finds that out.
    cut: bool,
    unnumbered: bool,
}

impl Script {
    fn state(&self) -> MutexGuard<'_, ScriptState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the connection in use was cut since this was last asked.
    pub(super) fn cut(&self) -> bool {
        std::mem::take(&mut self.state().cut)
    }

    /// Whether the server gives no file numbers.
    pub(super) fn unnumbered(&self) -> bool {
        self.state().unnumbered
    }

    /// Counts the call and answers it: from the share, or as the test chose.
    pub(super) async fn answer<T>(
        &self,
        what: ShareCall,
        call: impl Future<Output = Result<T, ShareError>>,
    ) -> Result<T, ShareError> {
        let (lost, refusal) = {
            let mut state = self.state();
            state.made += 1;
            *state.calls.entry(what).or_default() += 1;
            let made = state.made;
            let lost = state.losses.remove(&made);
            state.cut |= lost.is_some();
            (lost, state.refusals.get(&what).copied())
        };
        match (lost, refusal) {
            (Some(LostAnswer::BeforeItRan), _) => Err(ShareError::ConnectionLost),
            (Some(LostAnswer::AfterItRan), refusal) => {
                if refusal.is_none() {
                    // Its answer is what the test has lost.
                    let _ = call.await;
                }
                Err(ShareError::ConnectionLost)
            }
            (None, Some(refusal)) => Err(refusal.error()),
            (None, None) => call.await,
        }
    }
}

struct Connections {
    share: Arc<MemoryShare>,
    script: Arc<Script>,
}

impl Connect for Connections {
    fn connect(&self) -> Pin<Box<dyn Future<Output = Result<Share, ShareError>> + Send + '_>> {
        Box::pin(async move {
            let refusal = {
                let mut state = self.script.state();
                state.connections += 1;
                state.connect_refusal
            };
            match refusal {
                Some(refusal) => Err(refusal.error()),
                None => Ok(self.share.share()),
            }
        })
    }
}

/// An empty share in memory, mounted under a server name of its own until
/// this is dropped.
///
/// What the test reads and puts there itself, through this type, is not a
/// call of the disk service: it is never counted and never fails as the
/// knobs say. A refused connection is tried again by the next call, with no
/// wait.
pub struct TestShare {
    disk: Disk,
    root: PathBuf,
    share: Arc<MemoryShare>,
    script: Arc<Script>,
}

impl TestShare {
    /// Mounted on the process's disk service, [`Disk::process`].
    pub fn mount() -> Self {
        Self::mount_on(&Disk::process())
    }

    /// Mounted on `disk`.
    pub fn mount_on(disk: &Disk) -> Self {
        static MOUNTED: AtomicU64 = AtomicU64::new(0);
        let host = format!(
            "share-{}-{}.test",
            std::process::id(),
            MOUNTED.fetch_add(1, Ordering::Relaxed)
        );
        let root = NetworkShare::new(&host, DEFAULT_SHARE_PORT, "media", "", "", "")
            .expect("a plain host and share")
            .root();
        let share = Arc::new(MemoryShare::new(TOTAL_BYTES));
        let script = Arc::new(Script::default());
        let timings = ShareTimings {
            backoff_first: Duration::ZERO,
            backoff_most: Duration::ZERO,
            ..ShareTimings::default()
        };
        let connections = Arc::new(Connections {
            share: Arc::clone(&share),
            script: Arc::clone(&script),
        });
        let link = Link::scripted(connections, timings, Arc::clone(&script));
        disk.mount(
            root.clone(),
            Arc::new(ShareBackend::over(root.clone(), link)),
        );
        Self {
            disk: disk.clone(),
            root,
            share,
            script,
        }
    }

    /// The folder the share appears under: `/smb/<server>/<share>`.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The path of `below`, a `/`-separated path from the share's root.
    pub fn path(&self, below: &str) -> PathBuf {
        self.root.join(below)
    }

    fn at(below: &str) -> SharePath {
        SharePath::parse(below, NamePolicy::Refuse).expect("a path a share can hold")
    }

    fn put<F>(&self, put: impl FnOnce(Share) -> F)
    where
        F: Future<Output = Result<(), ShareError>> + Send + 'static,
    {
        run(ShareTimings::default().call, put(self.share.share()))
            .expect("the in-memory share answers")
            .expect("the in-memory share takes it");
    }

    /// Puts a new file there, and the folders that lead to it.
    pub fn put_file(&self, below: &str, bytes: &[u8]) {
        if let Some((folder, _)) = below.rsplit_once('/') {
            self.put_folder(folder);
        }
        let (at, bytes) = (Self::at(below), bytes.to_vec());
        self.put(move |share| async move { share.write_small(&at, &bytes).await });
    }

    /// Puts a folder there, and the folders that lead to it.
    pub fn put_folder(&self, below: &str) {
        let at = Self::at(below);
        self.put(move |share| async move { share.create_dir_all(&at).await });
    }

    /// Everything a file holds, or `None` when no file is there.
    pub fn file_bytes(&self, below: &str) -> Option<Vec<u8>> {
        self.share.file_bytes(&Self::at(below))
    }

    /// The names in a folder, `""` for the share's root, or `None` when no
    /// folder is there.
    pub fn names(&self, below: &str) -> Option<Vec<String>> {
        let names = self.share.names(&Self::at(below))?;
        Some(names.iter().map(|name| name.as_str().to_owned()).collect())
    }

    /// How many names a file has, or `None` when no file is there.
    pub fn link_count(&self, below: &str) -> Option<u64> {
        self.share.link_count(&Self::at(below))
    }

    /// Whether the server makes hard links. It does at first.
    pub fn set_hard_links(&self, offered: bool) {
        self.share.set_links_supported(offered);
    }

    /// Whether the server copies files itself. It does at first. Turned off
    /// while it is copying one, the next step answers that it does not.
    pub fn set_server_copies(&self, offered: bool) {
        self.share.set_copy_supported(offered);
    }

    /// The most bytes the server copies in one step.
    pub fn set_copy_step_bytes(&self, bytes: u32) {
        self.share.set_copy_batch(bytes);
    }

    /// Adds bytes to the end of a file, as another program would.
    pub fn append(&self, below: &str, bytes: &[u8]) {
        assert!(self.share.append(&Self::at(below), bytes), "a file there");
    }

    /// The read requests the server answered, each for at most 64 KiB, and
    /// never set back to zero. One [`ShareCall::ReadBytes`] can be several or,
    /// where the bytes were read ahead, none.
    pub fn read_requests(&self) -> u64 {
        self.share.read_requests()
    }

    /// Whether the server gives file numbers. It does at first.
    pub fn set_file_numbers(&self, given: bool) {
        self.script.state().unnumbered = !given;
    }

    /// Every call of this kind is refused so, until `None` is set. For a
    /// link refused as access denied: `refuse(ShareCall::HardLink,
    /// Some(CallRefusal::AccessDenied))`.
    pub fn refuse(&self, call: ShareCall, refusal: Option<CallRefusal>) {
        let mut state = self.script.state();
        match refusal {
            Some(refusal) => state.refusals.insert(call, refusal),
            None => state.refusals.remove(&call),
        };
    }

    /// The server goes away: the connection in use is gone, and every new
    /// one is refused so. `None` brings it back.
    pub fn refuse_connections(&self, refusal: Option<ConnectRefusal>) {
        let mut state = self.script.state();
        state.cut |= refusal.is_some();
        state.connect_refusal = refusal;
    }

    /// The `nth` call from now, of any kind, loses its connection; 1 is the
    /// next one. Set for several calls by asking several times.
    ///
    /// The disk service asks a call that only reads once more on a new
    /// connection, and that is a call of its own: for a read to fail, lose
    /// both. A call that changes something is asked once. A file or listing
    /// open on the lost connection goes on answering.
    pub fn lose_connection_at(&self, nth: u32, when: LostAnswer) {
        let mut state = self.script.state();
        let at = state.made + u64::from(nth.max(1));
        state.losses.insert(at, when);
    }

    /// The calls of one kind made since the mount or the last
    /// [`Self::reset_calls`], those that were refused or lost included.
    pub fn calls(&self, call: ShareCall) -> u64 {
        self.script.state().calls.get(&call).copied().unwrap_or(0)
    }

    /// The calls of every kind. See [`Self::calls`].
    pub fn total_calls(&self) -> u64 {
        self.script.state().calls.values().sum()
    }

    /// The connections tried since the mount or the last
    /// [`Self::reset_calls`]. The first call makes one.
    pub fn connections(&self) -> u64 {
        self.script.state().connections
    }

    /// Counts from zero again.
    pub fn reset_calls(&self) {
        let mut state = self.script.state();
        state.calls.clear();
        state.connections = 0;
    }
}

impl Drop for TestShare {
    fn drop(&mut self) {
        self.disk.unmount_network_share(&self.root);
    }
}
