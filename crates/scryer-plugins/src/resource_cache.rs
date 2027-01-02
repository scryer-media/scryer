//! The cache of files plugins declare as resources (SDK 3.23.0), such as
//! the recognition models an OCR generator reads.
//!
//! A resource is fetched once, the first time a call needs it, and kept in
//! a directory Scryer owns beside its Wasmtime cache:
//! `plugin-resources/<plugin key>/<blake3>/<id>`, where the plugin key is a
//! digest of the plugin id. A call opens only its own plugin's directory to
//! the plugin, read-only.
//!
//! Fetching goes through the host's outbound HTTP egress rules for
//! untrusted destinations: every hop is `https`, resolves only to public
//! addresses and is pinned to them; at most [`MAX_REDIRECTS`] redirects are
//! followed. The body is streamed to a staging file in the destination
//! directory, refused as soon as it passes the declared size, and hashed
//! with BLAKE3 as it arrives. Only a body of exactly the declared size and
//! hash is renamed onto its name; anything else leaves nothing behind.
//!
//! The files together take at most [`MAX_CACHE_BYTES`]. A fetch that would
//! pass that first evicts files that no installed plugin declares, those
//! stored longest ago first, and is refused when that does not make room. The
//! same eviction runs on the first use after the installed plugins changed.
//! Never evicted: a file an installed plugin declares, enabled or not; any
//! file of an installed plugin whose descriptor cannot be read; and any file
//! of a plugin with a call running. Nothing is evicted until the installed
//! plugins are known. Only files at the names this module builds are counted
//! or removed.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use scryer_application::InstalledPluginResources;
use scryer_application::disk::{
    Access, Disk, EntryKind, Parents, PathReading, Remove, Replace, Staged,
};
use scryer_plugin_sdk::{PluginDescriptor, PluginResource};

/// The most redirects followed for one resource.
pub const MAX_REDIRECTS: usize = 5;

/// How long a fetch may go without an answer or another piece of the body
/// before it is given up. Only one fetch runs at a time, so a server that
/// stops sending must not hold the others up for good.
pub const FETCH_STALL: std::time::Duration = std::time::Duration::from_secs(120);

/// The time every fetch gets whatever its size: redirects, a slow start and
/// the storing.
pub const FETCH_ALLOWANCE: std::time::Duration = std::time::Duration::from_hours(1);

/// The slowest transfer worth waiting for, far below any usable connection.
/// With [`FETCH_ALLOWANCE`] it bounds a server that keeps sending, but never
/// enough to finish.
pub const FETCH_MIN_BYTES_PER_SECOND: u64 = 16 * 1024;

/// The longest a fetch of `size_bytes` may take.
fn fetch_ceiling(size_bytes: u64) -> std::time::Duration {
    FETCH_ALLOWANCE.saturating_add(std::time::Duration::from_secs(
        size_bytes / FETCH_MIN_BYTES_PER_SECOND,
    ))
}

/// Bytes gathered before they are handed to the writer thread.
const WRITE_BATCH: usize = 1 << 20;

/// The most all cached resources take together: 256 GiB, far past the models
/// any set of plugins needs.
pub const MAX_CACHE_BYTES: u64 = 256 * 1024 * 1024 * 1024;

/// The most checked files remembered. Past it the memory starts over, and a
/// file is hashed once more when it is next used.
const MAX_VERIFIED: usize = 4096;

/// Why a resource is not available.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceError {
    /// A hop is not `https`, or its address is not public.
    Destination(String),
    TooManyRedirects,
    /// The server answered with a status other than success or redirect.
    Status(u16),
    /// The body is longer or shorter than declared.
    SizeMismatch,
    HashMismatch,
    /// The cache holds as much as it may, all of it needed.
    CacheFull,
    /// The server kept sending, but too slowly to finish in the time a file of
    /// this size may take.
    TooSlow,
    Transport(String),
    Storage(String),
}

impl std::fmt::Display for ResourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Destination(message) => write!(f, "refused destination: {message}"),
            Self::TooManyRedirects => write!(f, "more than {MAX_REDIRECTS} redirects"),
            Self::Status(status) => write!(f, "server answered {status}"),
            Self::SizeMismatch => write!(f, "size differs from the declared size"),
            Self::HashMismatch => write!(f, "BLAKE3 differs from the declared hash"),
            Self::CacheFull => write!(f, "the plugin resource cache is full"),
            Self::TooSlow => write!(f, "the server sends too slowly"),
            Self::Transport(message) => write!(f, "transfer failed: {message}"),
            Self::Storage(message) => write!(f, "cannot store the resource: {message}"),
        }
    }
}

/// One hop's answer.
pub enum Hop {
    Redirect(String),
    Body(Box<dyn BodyChunks>),
    Status(u16),
}

/// A response body, read a chunk at a time.
#[async_trait]
pub trait BodyChunks: Send {
    async fn next_chunk(&mut self) -> Result<Option<bytes::Bytes>, ResourceError>;
}

/// How a hop is requested. The real transport applies the egress rules;
/// tests stand in for it.
#[async_trait]
pub trait ResourceTransport: Send + Sync {
    async fn get(&self, url: &url::Url) -> Result<Hop, ResourceError>;
}

/// The transport for real fetches: each hop through
/// [`scryer_outbound_http::prepare_untrusted_public_http_target_from_url`],
/// which refuses private, loopback and link-local addresses and pins the
/// connection to the addresses it checked.
pub struct EgressTransport;

struct ReqwestBody(reqwest::Response);

#[async_trait]
impl BodyChunks for ReqwestBody {
    async fn next_chunk(&mut self) -> Result<Option<bytes::Bytes>, ResourceError> {
        self.0
            .chunk()
            .await
            .map_err(|error| ResourceError::Transport(error.to_string()))
    }
}

#[async_trait]
impl ResourceTransport for EgressTransport {
    async fn get(&self, url: &url::Url) -> Result<Hop, ResourceError> {
        let target = scryer_outbound_http::prepare_untrusted_public_http_target_from_url(
            url.clone(),
            "plugin resource",
        )
        .await
        .map_err(|error| ResourceError::Destination(error.to_string()))?;
        let marker = scryer_outbound_http::plugin_request_marker()
            .map_err(|error| ResourceError::Transport(error.to_string()))?;
        let response = target
            .client()
            .get(target.url().clone())
            .header(scryer_outbound_http::PLUGIN_REQUEST_MARKER_HEADER, marker)
            .send()
            .await
            .map_err(|error| ResourceError::Transport(error.to_string()))?;
        let status = response.status();
        if status.is_redirection() {
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or(ResourceError::Status(status.as_u16()))?;
            return Ok(Hop::Redirect(location.to_string()));
        }
        if !status.is_success() {
            return Ok(Hop::Status(status.as_u16()));
        }
        Ok(Hop::Body(Box::new(ReqwestBody(response))))
    }
}

/// The process's resource cache, rooted beside the Wasmtime cache. `None`
/// until the Wasmtime runtime has its cache directory.
pub(crate) fn shared() -> Option<&'static ResourceCache> {
    static SHARED: std::sync::OnceLock<ResourceCache> = std::sync::OnceLock::new();
    if let Some(cache) = SHARED.get() {
        return Some(cache);
    }
    let root = crate::wasmtime_host::engine::plugin_resource_root()?;
    Some(SHARED.get_or_init(|| ResourceCache::new(root)))
}

/// The resource cache rooted at one directory.
#[derive(Clone)]
pub struct ResourceCache {
    root: PathBuf,
    max_bytes: u64,
    /// Files whose hash was checked by this process, so a call does not
    /// rehash a large file it already trusts. At most [`MAX_VERIFIED`].
    verified: Arc<Mutex<HashSet<PathBuf>>>,
    claims: Arc<Mutex<Claims>>,
    /// One fetch or eviction at a time. A file that is here is found without
    /// it, so a long fetch holds up only calls that need one themselves.
    fetching: Arc<tokio::sync::Mutex<()>>,
}

/// What must be kept.
#[derive(Default)]
struct Claims {
    /// What the installed plugins declare; `None` until it is known.
    installed: Option<Declared>,
    /// Set when `installed` changed since the last eviction.
    changed: bool,
    /// Set while an eviction removes the files it chose. A call that took its
    /// lease after the choice waits for the end of it.
    evicting: bool,
    /// How many calls of each plugin run, by the plugin's directory.
    in_use: HashMap<PathBuf, usize>,
}

#[derive(Default)]
struct Declared {
    files: HashSet<PathBuf>,
    /// Directories of installed plugins whose declarations are unreadable.
    whole_plugins: HashSet<PathBuf>,
}

/// A call's claim on one plugin's cached files: while it is held, none of
/// them is evicted.
pub struct ResourceLease {
    claims: Arc<Mutex<Claims>>,
    dir: PathBuf,
}

impl Drop for ResourceLease {
    fn drop(&mut self) {
        let mut claims = lock(&self.claims);
        if let Some(calls) = claims.in_use.get_mut(&self.dir) {
            *calls = calls.saturating_sub(1);
            if *calls == 0 {
                claims.in_use.remove(&self.dir);
            }
        }
    }
}

/// Clears [`Claims::evicting`] however the eviction ends.
struct Evicting<'a>(&'a Mutex<Claims>);

impl Drop for Evicting<'_> {
    fn drop(&mut self) {
        lock(self.0).evicting = false;
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What is at a resource's place in the cache.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cached {
    Missing,
    Valid,
    /// Not the declared file: a damaged entry Scryer wrote.
    Damaged,
}

/// One cached file, as the directory listing found it.
struct CachedFile {
    path: PathBuf,
    len: u64,
    stored: Option<std::time::SystemTime>,
}

impl ResourceCache {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::with_budget(root, MAX_CACHE_BYTES)
    }

    fn with_budget(root: impl Into<PathBuf>, max_bytes: u64) -> Self {
        Self {
            root: root.into(),
            max_bytes,
            verified: Arc::default(),
            claims: Arc::default(),
            fetching: Arc::default(),
        }
    }

    /// Replaces what the installed plugins declare. Every installed plugin
    /// that can declare resources must be in `installed`, disabled ones too.
    pub fn set_installed(&self, installed: &[InstalledPluginResources]) {
        let mut declared = Declared::default();
        for plugin in installed {
            match &plugin.descriptor {
                Some(descriptor) => self.declare(&mut declared, descriptor),
                None => {
                    let dir = self.plugin_dir(&plugin.plugin_id);
                    declared.whole_plugins.insert(dir);
                }
            }
        }
        lock(&self.verified).retain(|path| declared.files.contains(path));
        let mut claims = lock(&self.claims);
        claims.installed = Some(declared);
        claims.changed = true;
    }

    /// Adds what one plugin declares, for a plugin loaded since the last
    /// [`Self::set_installed`]. Nothing while that is still to come.
    pub fn add_installed(&self, descriptor: &PluginDescriptor) {
        if let Some(declared) = &mut lock(&self.claims).installed {
            self.declare(declared, descriptor);
        }
    }

    fn declare(&self, declared: &mut Declared, descriptor: &PluginDescriptor) {
        let Some(subtitle) = descriptor.subtitle() else {
            return;
        };
        let dir = self.plugin_dir(&descriptor.id);
        declared.files.extend(
            subtitle
                .capabilities
                .generator_resources
                .iter()
                .map(|resource| dir.join(Self::relative_path(resource))),
        );
    }

    /// Keeps `plugin_id`'s cached files from eviction for as long as the
    /// lease is held. Take it before [`Self::ensure`] and hold it until the
    /// plugin has read the files.
    pub fn lease(&self, plugin_id: &str) -> ResourceLease {
        let dir = self.plugin_dir(plugin_id);
        *lock(&self.claims).in_use.entry(dir.clone()).or_default() += 1;
        ResourceLease {
            claims: self.claims.clone(),
            dir,
        }
    }

    /// The directory for one plugin's resources, which a call opens to it.
    pub fn plugin_dir(&self, plugin_id: &str) -> PathBuf {
        let key = blake3::hash(plugin_id.as_bytes()).to_hex();
        self.root.join(&key[..16])
    }

    /// Where `resource` sits, relative to [`Self::plugin_dir`].
    pub fn relative_path(resource: &PluginResource) -> PathBuf {
        Path::new(&resource.blake3).join(&resource.id)
    }

    /// The cached file for `resource`, fetched first when it is missing.
    /// The declaration must already be valid ([`PluginResource::validate`]).
    pub async fn ensure(
        &self,
        plugin_id: &str,
        resource: &PluginResource,
        transport: &dyn ResourceTransport,
    ) -> Result<PathBuf, ResourceError> {
        resource
            .validate()
            .map_err(|issue| ResourceError::Destination(format!("{issue:?}")))?;
        let path = self
            .plugin_dir(plugin_id)
            .join(Self::relative_path(resource));
        // The caller's lease keeps the file from an eviction that has not
        // chosen its files yet. One that has may be about to remove it.
        let evicting = lock(&self.claims).evicting;
        if !evicting && self.look_up(&path, resource).await? == Cached::Valid {
            // A fetch or an eviction in progress leaves the trim to the next
            // use.
            if let Ok(_fetching) = self.fetching.try_lock() {
                self.trim_if_changed(&path).await;
            }
            return Ok(path);
        }
        let _fetching = self.fetching.lock().await;
        // Another call may have fetched it while this one waited.
        if self.cached_and_valid(&path, resource).await? {
            self.trim_if_changed(&path).await;
            return Ok(path);
        }
        self.make_room(resource.size_bytes, &path).await?;
        let fetched = tokio::time::timeout(
            fetch_ceiling(resource.size_bytes),
            fetch_into(&path, resource, transport),
        )
        .await
        .map_err(|_| ResourceError::TooSlow)??;
        if !fetched {
            // Another process stored a file under this name first. It is
            // trusted only once it has been read and checked like any other.
            if !self.cached_and_valid(&path, resource).await? {
                return Err(ResourceError::Storage(
                    "another writer left a different file in the cache".to_string(),
                ));
            }
            return Ok(path);
        }
        self.remember(path.clone());
        Ok(path)
    }

    fn remember(&self, path: PathBuf) {
        let mut verified = lock(&self.verified);
        if verified.len() >= MAX_VERIFIED && !verified.contains(&path) {
            verified.clear();
        }
        verified.insert(path);
    }

    /// Evicts what the last change of the installed plugins freed. Called with
    /// [`Self::fetching`] held.
    async fn trim_if_changed(&self, wanted: &Path) {
        if lock(&self.claims).changed {
            // The file is here either way; room matters to a fetch only.
            if let Err(error) = self.make_room(0, wanted).await {
                tracing::warn!(error = %error, "plugin resource cache not trimmed");
            }
        }
    }

    /// Evicts until `incoming` more bytes fit the budget, keeping `wanted`
    /// and everything claimed. Called with [`Self::fetching`] held.
    async fn make_room(&self, incoming: u64, wanted: &Path) -> Result<(), ResourceError> {
        lock(&self.claims).changed = false;
        let root = self.root.clone();
        let files = tokio::task::spawn_blocking(move || cached_files(&root))
            .await
            .map_err(|error| ResourceError::Storage(error.to_string()))?
            .map_err(ResourceError::Storage)?;
        let mut total = files
            .iter()
            .fold(incoming, |total, file| total.saturating_add(file.len));
        if total <= self.max_bytes {
            return Ok(());
        }
        let (mut evictable, _evicting) = {
            let mut claims = lock(&self.claims);
            let Some(installed) = &claims.installed else {
                return Err(ResourceError::CacheFull);
            };
            let evictable = files
                .into_iter()
                .filter(|file| {
                    let plugin = file.path.parent().and_then(Path::parent);
                    file.path != wanted
                        && !installed.files.contains(&file.path)
                        && plugin.is_some_and(|dir| {
                            !installed.whole_plugins.contains(dir)
                                && !claims.in_use.contains_key(dir)
                        })
                })
                .collect::<Vec<_>>();
            // Under the lock the choice was made with.
            claims.evicting = true;
            (evictable, Evicting(&self.claims))
        };
        evictable
            .sort_by(|left, right| (left.stored, &left.path).cmp(&(right.stored, &right.path)));
        for file in evictable {
            if total <= self.max_bytes {
                break;
            }
            lock(&self.verified).remove(&file.path);
            Disk::process()
                .remove(file.path.clone(), Remove::File)
                .await
                .map_err(|error| ResourceError::Storage(error.to_string()))?;
            total = total.saturating_sub(file.len);
            // The two directories this module made for the file, when nothing
            // else is in them; one that is not empty refuses and stays.
            for dir in file.path.ancestors().skip(1).take(2) {
                if Disk::process()
                    .remove(dir.to_path_buf(), Remove::EmptyDir)
                    .await
                    .is_err()
                {
                    break;
                }
            }
        }
        if total > self.max_bytes {
            return Err(ResourceError::CacheFull);
        }
        Ok(())
    }

    /// Whether `path` holds `resource`. A damaged file is removed so it can
    /// be fetched again. Called with [`Self::fetching`] held: without it the
    /// file removed could be the one a fetch has just stored.
    async fn cached_and_valid(
        &self,
        path: &Path,
        resource: &PluginResource,
    ) -> Result<bool, ResourceError> {
        match self.look_up(path, resource).await? {
            Cached::Missing => Ok(false),
            Cached::Valid => Ok(true),
            Cached::Damaged => {
                Disk::process()
                    .remove(path.to_path_buf(), Remove::File)
                    .await
                    .map_err(|error| ResourceError::Storage(error.to_string()))?;
                Ok(false)
            }
        }
    }

    /// What `path` holds. Changes nothing on disk.
    async fn look_up(
        &self,
        path: &Path,
        resource: &PluginResource,
    ) -> Result<Cached, ResourceError> {
        let known = lock(&self.verified).contains(path);
        let path_owned = path.to_path_buf();
        let expected = resource.blake3.clone();
        let size = resource.size_bytes;
        let check = tokio::task::spawn_blocking(move || -> Result<Cached, String> {
            let disk = Disk::process();
            let mut file = match disk
                .open_blocking(&path_owned, scryer_application::disk::Open::read())
            {
                Ok(file) => file,
                Err(error)
                    if error.reason() == scryer_application::disk::reason::DISK_PATH_MISSING =>
                {
                    return Ok(Cached::Missing);
                }
                Err(error) => return Err(error.to_string()),
            };
            let length = file.len().map_err(|error| error.to_string())?;
            if length != size {
                return Ok(Cached::Damaged);
            }
            if known {
                return Ok(Cached::Valid);
            }
            let mut hasher = blake3::Hasher::new();
            std::io::copy(&mut file, &mut hasher).map_err(|error| error.to_string())?;
            Ok(if hasher.finalize().to_hex().as_str() == expected {
                Cached::Valid
            } else {
                Cached::Damaged
            })
        })
        .await
        .map_err(|error| ResourceError::Storage(error.to_string()))?
        .map_err(ResourceError::Storage)?;
        if check == Cached::Valid {
            self.remember(path.to_path_buf());
        }
        Ok(check)
    }
}

/// Every file under `root` at a name this module builds; a staging file
/// is not one. A cache that was never used has none.
///
/// Probes: one listing of the root, one per plugin and one per hash in it,
/// and one read of each file for its size and age, which no listing carries
/// everywhere. It runs before a fetch and once after the installed plugins
/// changed, never for a file that is found in the cache otherwise.
fn cached_files(root: &Path) -> Result<Vec<CachedFile>, String> {
    let disk = Disk::process();
    let named = |dir: &Path, kind: EntryKind, accept: fn(&str) -> bool| {
        let mut found = Vec::new();
        match disk.entries_blocking(dir, |_| true) {
            Ok(entries) => {
                for entry in entries {
                    if entry.name().to_str().is_some_and(accept)
                        && entry.kind().map_err(|error| error.to_string())? == kind
                    {
                        found.push(entry.into_path());
                    }
                }
                Ok(found)
            }
            Err(error) if error.reason() == scryer_application::disk::reason::DISK_PATH_MISSING => {
                Ok(found)
            }
            Err(error) => Err(error.to_string()),
        }
    };
    let mut files = Vec::new();
    for plugin in named(root, EntryKind::Directory, |name| is_hex(name, 16))? {
        for hash in named(&plugin, EntryKind::Directory, |name| is_hex(name, 64))? {
            for path in named(&hash, EntryKind::File, |name| {
                !(name.starts_with(".scry") && name.ends_with(".partial"))
            })? {
                if let PathReading::Known { len, modified, .. } = disk.fresh_blocking(&path) {
                    files.push(CachedFile {
                        path,
                        len: len.unwrap_or(0),
                        stored: modified,
                    });
                }
            }
        }
    }
    Ok(files)
}

fn is_hex(name: &str, digits: usize) -> bool {
    name.len() == digits
        && name
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn stalled() -> ResourceError {
    ResourceError::Transport(format!(
        "the server sent nothing for {} seconds",
        FETCH_STALL.as_secs()
    ))
}

/// Fetches `resource` to `dest` as the module documentation says. `false`
/// when the body was good but another writer had already stored the name.
async fn fetch_into(
    dest: &Path,
    resource: &PluginResource,
    transport: &dyn ResourceTransport,
) -> Result<bool, ResourceError> {
    let mut url = parse_https(&resource.url)?;
    let mut redirects = 0usize;
    let mut body = loop {
        let hop = tokio::time::timeout(FETCH_STALL, transport.get(&url))
            .await
            .map_err(|_| stalled())??;
        match hop {
            Hop::Body(body) => break body,
            Hop::Status(status) => return Err(ResourceError::Status(status)),
            Hop::Redirect(location) => {
                redirects += 1;
                if redirects > MAX_REDIRECTS {
                    return Err(ResourceError::TooManyRedirects);
                }
                let next = url
                    .join(&location)
                    .map_err(|error| ResourceError::Destination(error.to_string()))?;
                url = parse_https(next.as_str())?;
            }
        }
    };

    let disk = Disk::process();
    let mut staged = disk
        .stage(dest.to_path_buf(), Parents::Create, Access::OwnerOnly)
        .await
        .map_err(|error| ResourceError::Storage(error.to_string()))?;
    let mut hasher = blake3::Hasher::new();
    let mut received = 0u64;
    let mut batch = Vec::with_capacity(WRITE_BATCH);
    while let Some(chunk) = tokio::time::timeout(FETCH_STALL, body.next_chunk())
        .await
        .map_err(|_| stalled())??
    {
        received = received.saturating_add(chunk.len() as u64);
        if received > resource.size_bytes {
            return Err(ResourceError::SizeMismatch);
        }
        hasher.update(&chunk);
        batch.extend_from_slice(&chunk);
        if batch.len() >= WRITE_BATCH {
            staged = write_batch(staged, std::mem::take(&mut batch)).await?;
        }
    }
    if received != resource.size_bytes {
        return Err(ResourceError::SizeMismatch);
    }
    if hasher.finalize().to_hex().as_str() != resource.blake3 {
        return Err(ResourceError::HashMismatch);
    }
    if !batch.is_empty() {
        staged = write_batch(staged, batch).await?;
    }
    match staged.commit(Replace::Never).await {
        Ok(_) => Ok(true),
        Err(error)
            if error.reason() == scryer_application::disk::reason::DISK_DESTINATION_EXISTS =>
        {
            Ok(false)
        }
        Err(error) => Err(ResourceError::Storage(error.to_string())),
    }
}

async fn write_batch(mut staged: Staged, batch: Vec<u8>) -> Result<Staged, ResourceError> {
    tokio::task::spawn_blocking(move || {
        staged
            .write_all(&batch)
            .map(|()| staged)
            .map_err(|error| ResourceError::Storage(error.to_string()))
    })
    .await
    .map_err(|error| ResourceError::Storage(error.to_string()))?
}

fn parse_https(raw: &str) -> Result<url::Url, ResourceError> {
    let url =
        url::Url::parse(raw).map_err(|error| ResourceError::Destination(error.to_string()))?;
    if url.scheme() != "https" || url.host_str().is_none() {
        return Err(ResourceError::Destination(format!(
            "{} is not an https URL",
            url.scheme()
        )));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(ResourceError::Destination(
            "the URL carries credentials".to_string(),
        ));
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Chunks(Vec<Vec<u8>>);

    #[async_trait]
    impl BodyChunks for Chunks {
        async fn next_chunk(&mut self) -> Result<Option<bytes::Bytes>, ResourceError> {
            Ok((!self.0.is_empty()).then(|| self.0.remove(0).into()))
        }
    }

    enum Answer {
        Redirect(&'static str),
        Body(Vec<u8>),
        /// Sends these bytes, then never another piece.
        Stalls(Vec<u8>),
        /// Never answers the request.
        Silent,
        /// Sends these bytes one at a time, each well before the server would
        /// count as stalled.
        Drips(Vec<u8>),
    }

    struct ThenSilence(Option<Vec<u8>>);

    #[async_trait]
    impl BodyChunks for ThenSilence {
        async fn next_chunk(&mut self) -> Result<Option<bytes::Bytes>, ResourceError> {
            match self.0.take() {
                Some(bytes) => Ok(Some(bytes.into())),
                None => std::future::pending().await,
            }
        }
    }

    struct Dripping(std::vec::IntoIter<u8>);

    #[async_trait]
    impl BodyChunks for Dripping {
        async fn next_chunk(&mut self) -> Result<Option<bytes::Bytes>, ResourceError> {
            tokio::time::sleep(FETCH_STALL / 2).await;
            Ok(self.0.next().map(|byte| vec![byte].into()))
        }
    }

    #[derive(Default)]
    struct Fake {
        answers: HashMap<String, Answer>,
        calls: AtomicUsize,
        /// Told when a request arrives.
        requested: tokio::sync::Notify,
    }

    #[async_trait]
    impl ResourceTransport for Fake {
        async fn get(&self, url: &url::Url) -> Result<Hop, ResourceError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.requested.notify_one();
            Ok(match self.answers.get(url.as_str()) {
                Some(Answer::Redirect(to)) => Hop::Redirect((*to).to_string()),
                Some(Answer::Body(bytes)) => {
                    let chunks = bytes.chunks(7).map(<[u8]>::to_vec).collect();
                    Hop::Body(Box::new(Chunks(chunks)))
                }
                Some(Answer::Stalls(bytes)) => {
                    Hop::Body(Box::new(ThenSilence(Some(bytes.clone()))))
                }
                Some(Answer::Silent) => std::future::pending().await,
                Some(Answer::Drips(bytes)) => {
                    Hop::Body(Box::new(Dripping(bytes.clone().into_iter())))
                }
                None => Hop::Status(404),
            })
        }
    }

    const CONTENT: &[u8] = b"synthetic model bytes for the resource cache test";

    fn declared(url: &str, content: &[u8]) -> PluginResource {
        PluginResource {
            id: "eng.traineddata".into(),
            url: url.into(),
            blake3: blake3::hash(content).to_hex().to_string(),
            size_bytes: content.len() as u64,
            languages: vec!["eng".into()],
        }
    }

    fn listing(dir: &Path) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                out.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        out.sort();
        out
    }

    #[tokio::test]
    async fn a_resource_is_fetched_once_through_redirects_and_then_reused() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let mut fake = Fake::default();
        fake.answers.insert(
            "https://models.example/eng".into(),
            Answer::Redirect("/blob/eng"),
        );
        fake.answers.insert(
            "https://models.example/blob/eng".into(),
            Answer::Body(CONTENT.to_vec()),
        );
        let resource = declared("https://models.example/eng", CONTENT);

        let path = cache
            .ensure("ocr-tesseract", &resource, &fake)
            .await
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), CONTENT);
        assert!(path.starts_with(cache.plugin_dir("ocr-tesseract")));
        assert_eq!(fake.calls.load(Ordering::SeqCst), 2);

        let again = cache
            .ensure("ocr-tesseract", &resource, &fake)
            .await
            .unwrap();
        assert_eq!(again, path);
        assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
        // Only the resource itself is left in its directory.
        assert_eq!(listing(path.parent().unwrap()), vec!["eng.traineddata"]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_server_that_stops_sending_is_given_up_and_leaves_nothing_behind() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let mut fake = Fake::default();
        fake.answers
            .insert("https://m.example/silent".into(), Answer::Silent);
        fake.answers.insert(
            "https://m.example/stalls".into(),
            Answer::Stalls(CONTENT[..7].to_vec()),
        );
        for url in ["https://m.example/silent", "https://m.example/stalls"] {
            let error = cache
                .ensure("ocr-tesseract", &declared(url, CONTENT), &fake)
                .await
                .unwrap_err();
            assert!(
                matches!(error, ResourceError::Transport(_)),
                "{url}: {error}"
            );
        }
        let dir = cache
            .plugin_dir("ocr-tesseract")
            .join(blake3::hash(CONTENT).to_hex().as_str());
        assert_eq!(listing(&dir), Vec::<String>::new());

        // The cache is not left locked: a good server is fetched afterwards.
        fake.answers.insert(
            "https://m.example/good".into(),
            Answer::Body(CONTENT.to_vec()),
        );
        let path = cache
            .ensure(
                "ocr-tesseract",
                &declared("https://m.example/good", CONTENT),
                &fake,
            )
            .await
            .unwrap();
        assert_eq!(std::fs::read(path).unwrap(), CONTENT);
    }

    /// A server that never stalls, but would take hours for a small file, is
    /// given up. Nothing of it stays, and the next fetch can run.
    #[tokio::test(start_paused = true)]
    async fn a_server_that_only_drips_is_given_up_and_leaves_nothing_behind() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let content = vec![7; 1000];
        let mut fake = Fake::default();
        fake.answers.insert(
            "https://m.example/drips".into(),
            Answer::Drips(content.clone()),
        );
        fake.answers.insert(
            "https://m.example/good".into(),
            Answer::Body(content.clone()),
        );
        let started = tokio::time::Instant::now();

        let error = cache
            .ensure("p", &declared("https://m.example/drips", &content), &fake)
            .await
            .unwrap_err();

        assert_eq!(error, ResourceError::TooSlow);
        assert!(started.elapsed() >= FETCH_ALLOWANCE);
        let dir = cache
            .plugin_dir("p")
            .join(blake3::hash(&content).to_hex().as_str());
        assert_eq!(listing(&dir), Vec::<String>::new());
        let path = cache
            .ensure("p", &declared("https://m.example/good", &content), &fake)
            .await
            .unwrap();
        assert_eq!(std::fs::read(path).unwrap(), content);
    }

    #[test]
    fn a_larger_file_may_take_longer() {
        assert_eq!(fetch_ceiling(0), FETCH_ALLOWANCE);
        assert_eq!(
            fetch_ceiling(FETCH_MIN_BYTES_PER_SECOND * 60),
            FETCH_ALLOWANCE + std::time::Duration::from_mins(1)
        );
    }

    /// While one plugin's file is still being fetched, another plugin's file
    /// that is already here is used at once. The trim it would have made is
    /// left to a later use.
    #[tokio::test]
    async fn a_cached_file_does_not_wait_for_another_fetch() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let (kept, kept_path) = store(&cache, "stays", b"declared--", 10);
        let mut fake = Fake::default();
        fake.answers
            .insert("https://m.example/silent".into(), Answer::Silent);
        let missing = declared("https://m.example/silent", CONTENT);
        let hit = async {
            fake.requested.notified().await;
            cache.set_installed(&[installed("stays", vec![kept.clone()])]);
            cache.ensure("stays", &kept, &fake).await
        };

        let found = tokio::select! {
            fetched = cache.ensure("slow", &missing, &fake) => panic!("{fetched:?}"),
            found = tokio::time::timeout(std::time::Duration::from_mins(1), hit) => found,
        };

        assert_eq!(
            found
                .expect("the cached file waited for the fetch")
                .unwrap(),
            kept_path
        );
        assert!(lock(&cache.claims).changed);
        cache.ensure("stays", &kept, &fake).await.unwrap();
        assert!(!lock(&cache.claims).changed);
    }

    /// An eviction that chose its files before the call took its lease ends
    /// first, and the call then fetches what it removed.
    #[tokio::test]
    async fn a_file_an_eviction_is_removing_is_not_handed_out() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let (resource, path) = store(&cache, "p", b"evicted---", 10);
        let mut fake = Fake::default();
        fake.answers
            .insert(resource.url.clone(), Answer::Body(b"evicted---".to_vec()));
        let evicting = cache.fetching.lock().await;
        lock(&cache.claims).evicting = true;
        let mut call = Box::pin(cache.ensure("p", &resource, &fake));
        assert!(futures_util::poll!(call.as_mut()).is_pending());

        std::fs::remove_file(&path).unwrap();
        drop(Evicting(&cache.claims));
        drop(evicting);

        assert_eq!(std::fs::read(call.await.unwrap()).unwrap(), b"evicted---");
        assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
    }

    /// Calls that miss the same file share one fetch.
    #[tokio::test]
    async fn calls_that_miss_the_same_file_fetch_it_once() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let mut fake = Fake::default();
        fake.answers
            .insert("https://m.example/m".into(), Answer::Body(CONTENT.to_vec()));
        let resource = declared("https://m.example/m", CONTENT);

        let (first, second) = tokio::join!(
            cache.ensure("p", &resource, &fake),
            cache.ensure("p", &resource, &fake)
        );

        assert_eq!(first.unwrap(), second.unwrap());
        assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn wrong_size_wrong_hash_and_plain_http_leave_nothing_behind() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let mut fake = Fake::default();
        fake.answers.insert(
            "https://m.example/long".into(),
            Answer::Body([CONTENT, b"x"].concat()),
        );
        fake.answers.insert(
            "https://m.example/short".into(),
            Answer::Body(CONTENT[1..].to_vec()),
        );
        let mut other = CONTENT.to_vec();
        other[0] ^= 1;
        fake.answers
            .insert("https://m.example/other".into(), Answer::Body(other));
        fake.answers.insert(
            "https://m.example/downgrade".into(),
            Answer::Redirect("http://m.example/x"),
        );

        for (url, want) in [
            ("https://m.example/long", ResourceError::SizeMismatch),
            ("https://m.example/short", ResourceError::SizeMismatch),
            ("https://m.example/other", ResourceError::HashMismatch),
        ] {
            let error = cache
                .ensure("p", &declared(url, CONTENT), &fake)
                .await
                .unwrap_err();
            assert_eq!(error, want, "{url}");
        }
        let error = cache
            .ensure(
                "p",
                &declared("https://m.example/downgrade", CONTENT),
                &fake,
            )
            .await
            .unwrap_err();
        assert!(matches!(error, ResourceError::Destination(_)));

        let dir = cache
            .plugin_dir("p")
            .join(blake3::hash(CONTENT).to_hex().as_str());
        assert!(listing(&dir).is_empty(), "{:?}", listing(&dir));
    }

    #[tokio::test]
    async fn redirect_loops_are_bounded() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let mut fake = Fake::default();
        fake.answers.insert(
            "https://m.example/a".into(),
            Answer::Redirect("https://m.example/a"),
        );
        let error = cache
            .ensure("p", &declared("https://m.example/a", CONTENT), &fake)
            .await
            .unwrap_err();
        assert_eq!(error, ResourceError::TooManyRedirects);
        assert_eq!(fake.calls.load(Ordering::SeqCst), MAX_REDIRECTS + 1);
    }

    #[tokio::test]
    async fn a_damaged_cache_entry_is_fetched_again() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::new(root.path());
        let mut fake = Fake::default();
        fake.answers
            .insert("https://m.example/m".into(), Answer::Body(CONTENT.to_vec()));
        let resource = declared("https://m.example/m", CONTENT);
        let path = cache
            .plugin_dir("p")
            .join(ResourceCache::relative_path(&resource));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let neighbour = path.parent().unwrap().join("fra.traineddata");
        std::fs::write(&neighbour, b"neighbour").unwrap();
        let mut damaged = CONTENT.to_vec();
        damaged[3] ^= 0xFF;
        std::fs::write(&path, &damaged).unwrap();

        // A fresh cache has not verified the file, so it is hashed.
        let fresh = ResourceCache::new(root.path());
        let got = fresh.ensure("p", &resource, &fake).await.unwrap();
        assert_eq!(std::fs::read(got).unwrap(), CONTENT);
        assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(neighbour).unwrap(), b"neighbour");
    }

    fn describing(plugin_id: &str, resources: Vec<PluginResource>) -> PluginDescriptor {
        PluginDescriptor {
            settings: Vec::new(),
            id: plugin_id.to_string(),
            name: "Fixture".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: crate::types::SDK_VERSION.to_string(),
            sdk_constraint: crate::types::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider: crate::types::ProviderDescriptor::Subtitle(
                crate::types::SubtitleDescriptor {
                    provider_type: "fixture-subtitles".to_string(),
                    provider_aliases: Vec::new(),
                    config_fields: Vec::new(),
                    default_base_url: None,
                    allowed_hosts: Vec::new(),
                    capabilities: crate::types::SubtitleCapabilities {
                        generator_resources: resources,
                        ..Default::default()
                    },
                },
            ),
        }
    }

    fn installed(plugin_id: &str, resources: Vec<PluginResource>) -> InstalledPluginResources {
        InstalledPluginResources {
            plugin_id: plugin_id.to_string(),
            descriptor: Some(describing(plugin_id, resources)),
        }
    }

    /// Stores `content` as `plugin`'s resource with a set age and returns its
    /// declaration and path.
    fn store(
        cache: &ResourceCache,
        plugin: &str,
        content: &[u8],
        age_seconds: u64,
    ) -> (PluginResource, PathBuf) {
        let resource = declared("https://m.example/stored", content);
        let path = cache
            .plugin_dir(plugin)
            .join(ResourceCache::relative_path(&resource));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(
                std::time::SystemTime::UNIX_EPOCH
                    + std::time::Duration::from_secs(1_000_000 - age_seconds),
            )
            .unwrap();
        (resource, path)
    }

    /// A fetch past the budget evicts what no installed plugin declares,
    /// oldest first and no more than it must. Declared files, a leased
    /// plugin's files, files of a plugin with an unreadable descriptor and
    /// anything not at a name the cache builds all stay.
    #[tokio::test]
    async fn a_fetch_past_the_budget_evicts_only_unclaimed_files_oldest_first() {
        let root = tempfile::tempdir().unwrap();
        // Seven stored files of ten bytes, and room for the eighth only when
        // one of them goes.
        let cache = ResourceCache::with_budget(root.path(), 70);
        let (kept, declared_path) = store(&cache, "installed", b"declared--", 900);
        let (_, stale_path) = store(&cache, "installed", b"old-model-", 500);
        let (_, oldest_path) = store(&cache, "removed", b"oldest----", 800);
        let (_, newer_path) = store(&cache, "removed", b"newer-----", 100);
        let (_, running_path) = store(&cache, "running", b"running---", 950);
        let (_, unreadable_path) = store(&cache, "unreadable", b"unreadable", 960);
        let (_, spare_path) = store(&cache, "removed", b"spare-----", 50);
        let not_ours = [
            root.path().join("notes.txt"),
            root.path().join("0123456789abcdef").join("notes.txt"),
            root.path().join("operator-folder").join("model.bin"),
        ];
        for path in &not_ours {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(
                path,
                b"a neighbour larger than the whole budget of this cache, kept untouched",
            )
            .unwrap();
        }
        let wanted = declared("https://m.example/new", b"new-model-");
        let mut fake = Fake::default();
        fake.answers.insert(
            "https://m.example/new".into(),
            Answer::Body(b"new-model-".to_vec()),
        );
        cache.set_installed(&[
            installed("installed", vec![kept, wanted.clone()]),
            InstalledPluginResources {
                plugin_id: "unreadable".into(),
                descriptor: None,
            },
        ]);
        let lease = cache.lease("running");

        let fetched = cache.ensure("installed", &wanted, &fake).await.unwrap();

        assert_eq!(std::fs::read(fetched).unwrap(), b"new-model-");
        assert!(!oldest_path.exists());
        assert!(!oldest_path.parent().unwrap().exists());
        for path in [
            &declared_path,
            &stale_path,
            &newer_path,
            &spare_path,
            &running_path,
            &unreadable_path,
        ] {
            assert!(path.exists(), "{}", path.display());
        }
        for path in &not_ours {
            assert!(path.exists(), "{}", path.display());
        }
        drop(lease);
        assert!(lock(&cache.claims).in_use.is_empty());
    }

    /// With every file claimed, or before the installed plugins are known, a
    /// fetch past the budget is refused and nothing is removed or fetched.
    #[tokio::test]
    async fn a_full_cache_refuses_a_fetch_and_keeps_every_file() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::with_budget(root.path(), 15);
        let (kept, path) = store(&cache, "p", b"declared--", 10);
        let wanted = declared("https://m.example/new", b"new-model-");
        let fake = Fake::default();

        let unknown = cache.ensure("p", &wanted, &fake).await.unwrap_err();
        assert_eq!(unknown, ResourceError::CacheFull);
        cache.set_installed(&[installed("p", vec![kept, wanted.clone()])]);
        let claimed = cache.ensure("p", &wanted, &fake).await.unwrap_err();

        assert_eq!(claimed, ResourceError::CacheFull);
        assert!(path.exists());
        assert_eq!(fake.calls.load(Ordering::SeqCst), 0);
    }

    /// A plugin's removal frees its files on the next use of the cache, with
    /// no fetch needed, once the cache is past its budget.
    #[tokio::test]
    async fn the_next_use_after_an_uninstall_trims_the_cache() {
        let root = tempfile::tempdir().unwrap();
        let cache = ResourceCache::with_budget(root.path(), 15);
        let (kept, kept_path) = store(&cache, "stays", b"declared--", 10);
        let (_, gone_path) = store(&cache, "goes", b"gone------", 5);
        cache.set_installed(&[installed("stays", vec![kept.clone()])]);

        let fake = Fake::default();
        assert_eq!(
            cache.ensure("stays", &kept, &fake).await.unwrap(),
            kept_path
        );

        assert!(kept_path.exists());
        assert!(!gone_path.exists());
    }

    #[test]
    fn the_memory_of_checked_files_is_bounded() {
        let cache = ResourceCache::new("/fixture/plugin-resources");
        for index in 0..=MAX_VERIFIED {
            cache.remember(PathBuf::from(format!("/fixture/{index}")));
        }
        assert_eq!(lock(&cache.verified).len(), 1);
        cache.set_installed(&[]);
        assert!(lock(&cache.verified).is_empty());
    }

    #[test]
    fn the_real_transport_refuses_private_addresses() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let hop = runtime
            .block_on(EgressTransport.get(&url::Url::parse("https://127.0.0.1/model").unwrap()));
        assert!(matches!(hop, Err(ResourceError::Destination(_))));
    }
}
