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

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use scryer_application::disk::{Access, Disk, Parents, Replace, Staged};
use scryer_plugin_sdk::PluginResource;

/// The most redirects followed for one resource.
pub const MAX_REDIRECTS: usize = 5;

/// How long a fetch may go without an answer or another piece of the body
/// before it is given up. Only one fetch runs at a time, so a server that
/// stops sending must not hold the others up for good.
pub const FETCH_STALL: std::time::Duration = std::time::Duration::from_secs(120);

/// Bytes gathered before they are handed to the writer thread.
const WRITE_BATCH: usize = 1 << 20;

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
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, ResourceError>;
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
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, ResourceError> {
        self.0
            .chunk()
            .await
            .map(|chunk| chunk.map(|bytes| bytes.to_vec()))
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
        let response = target
            .client()
            .get(target.url().clone())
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

/// The process's resource cache, rooted beside the Wasmtime cache.
pub(crate) fn shared() -> Option<&'static ResourceCache> {
    static SHARED: std::sync::OnceLock<Option<ResourceCache>> = std::sync::OnceLock::new();
    SHARED
        .get_or_init(|| {
            crate::wasmtime_host::engine::plugin_resource_root().map(ResourceCache::new)
        })
        .as_ref()
}

/// The resource cache rooted at one directory.
#[derive(Clone)]
pub struct ResourceCache {
    root: PathBuf,
    /// Files whose hash was checked by this process, so a call does not
    /// rehash a large file it already trusts.
    verified: Arc<Mutex<HashSet<PathBuf>>>,
    /// One fetch per file at a time.
    fetching: Arc<tokio::sync::Mutex<()>>,
}

impl ResourceCache {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            verified: Arc::default(),
            fetching: Arc::default(),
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
        let _fetching = self.fetching.lock().await;
        if self.cached_and_valid(&path, resource).await? {
            return Ok(path);
        }
        if !fetch_into(&path, resource, transport).await? {
            // Another process stored a file under this name first. It is
            // trusted only once it has been read and checked like any other.
            if !self.cached_and_valid(&path, resource).await? {
                return Err(ResourceError::Storage(
                    "another writer left a different file in the cache".to_string(),
                ));
            }
            return Ok(path);
        }
        self.verified
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(path.clone());
        Ok(path)
    }

    /// Whether `path` holds `resource`. A file that does not match is a
    /// damaged cache entry Scryer wrote; it is removed so it can be fetched
    /// again.
    async fn cached_and_valid(
        &self,
        path: &Path,
        resource: &PluginResource,
    ) -> Result<bool, ResourceError> {
        let known = self
            .verified
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .contains(path);
        let path_owned = path.to_path_buf();
        let expected = resource.blake3.clone();
        let size = resource.size_bytes;
        let check = tokio::task::spawn_blocking(move || -> Result<Option<bool>, String> {
            let disk = Disk::process();
            let mut file = match disk
                .open_blocking(&path_owned, scryer_application::disk::Open::read())
            {
                Ok(file) => file,
                Err(error)
                    if error.reason() == scryer_application::disk::reason::DISK_PATH_MISSING =>
                {
                    return Ok(None);
                }
                Err(error) => return Err(error.to_string()),
            };
            let length = file.metadata().map_err(|error| error.to_string())?.len();
            if length != size {
                return Ok(Some(false));
            }
            if known {
                return Ok(Some(true));
            }
            let mut hasher = blake3::Hasher::new();
            std::io::copy(&mut file, &mut hasher).map_err(|error| error.to_string())?;
            Ok(Some(hasher.finalize().to_hex().as_str() == expected))
        })
        .await
        .map_err(|error| ResourceError::Storage(error.to_string()))?
        .map_err(ResourceError::Storage)?;
        match check {
            None => Ok(false),
            Some(true) => {
                self.verified
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .insert(path.to_path_buf());
                Ok(true)
            }
            Some(false) => {
                Disk::process()
                    .remove(path.to_path_buf(), scryer_application::disk::Remove::File)
                    .await
                    .map_err(|error| ResourceError::Storage(error.to_string()))?;
                Ok(false)
            }
        }
    }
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
        async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, ResourceError> {
            Ok((!self.0.is_empty()).then(|| self.0.remove(0)))
        }
    }

    enum Answer {
        Redirect(&'static str),
        Body(Vec<u8>),
        /// Sends these bytes, then never another piece.
        Stalls(Vec<u8>),
        /// Never answers the request.
        Silent,
    }

    struct ThenSilence(Option<Vec<u8>>);

    #[async_trait]
    impl BodyChunks for ThenSilence {
        async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, ResourceError> {
            match self.0.take() {
                Some(bytes) => Ok(Some(bytes)),
                None => std::future::pending().await,
            }
        }
    }

    #[derive(Default)]
    struct Fake {
        answers: HashMap<String, Answer>,
        calls: AtomicUsize,
    }

    #[async_trait]
    impl ResourceTransport for Fake {
        async fn get(&self, url: &url::Url) -> Result<Hop, ResourceError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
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
