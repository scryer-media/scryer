//! Overlay engine: owns `<data_dir>/overlays/` and the source fetch. Its CPU
//! work runs on the artwork pipeline's pool.
//!
//! File layout (every path is derived from a validated id, never read back
//! from the database):
//!
//! ```text
//! overlays/masters/{title_id}.avif       the title's poster master: the
//!                                         fetched poster as AVIF, within
//!                                         1000x1500; the fetched bytes are
//!                                         not kept
//! overlays/output/{title_id}/full.avif    served copies, AVIF
//! overlays/output/{title_id}/w250.avif
//! overlays/output/{title_id}/w70.avif
//! overlays/collection-logos/{list_id}.png uploaded collection logos
//! overlays/item-originals/{connection_id}/{season|episode}/{entity_id}
//!                                         a season or episode image as the
//!                                         media server showed it before the
//!                                         first countdown badge
//! overlays/server-posters/{connection_id}/{title_id}/{item_id}
//!                                         a title poster an earlier build
//!                                         kept from the media server; no
//!                                         longer written, only read back
//!                                         once and removed
//! ```
//!
//! Copies pushed to media servers are never written here: they are encoded
//! in memory when a push needs one. A captured image never carries Scryer's
//! marker.
//!
//! Deletion is limited to the three fixed output file names, their temp
//! siblings, and the then-empty output directory of one title; to one
//! captured season, episode or title image at a time, which a pass removes
//! only once that image is back on the server or the server shows one that
//! is not Scryer's, followed by the directories that leaves empty, up to the
//! connection's own (for title posters, up to `server-posters` itself); and,
//! once a connection is deleted, to that connection's own directory under
//! `item-originals` and `server-posters`, then `server-posters` when empty;
//! and, once per engine before its first write, to the disk service's
//! atomic-write staging files a crash left behind (see
//! [`sweep_crash_leftovers`]).
//! A title master is replaced only by an atomic rename. It is removed, with
//! its temp sibling, only for a title that was deleted or whose poster state
//! housekeeping has just purged, and only after that commit.

use std::ffi::OsStr;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_application::disk::{
    Access, Disk, DiskError, EntryKind, IfPresent, Removal, Remove, Replace,
};

use async_trait::async_trait;
use scryer_application::overlays::{
    CollectionPosterRequest, ItemArtworkKind, ItemBadgeRenderRequest, OverlayCountdown,
    OverlayFields, OverlayTemplateShape, PosterCountdownStyle, PosterOverlayEngine,
    PosterOverlayLayerImage, PosterOverlayPreviewRequest, PosterOverlayRenderRequest,
    PosterOverlayRendered, PosterOverlayVariant, PushComposeRequest, PushComposeSource,
    PushImageFormat, PushPixels, PushShape, StoredOriginal,
};
use scryer_application::{AppError, AppResult};

use super::render::{
    self, BUILTIN_TEMPLATE, COUNTDOWN_BADGE_TEMPLATE, COUNTDOWN_BOOKMARK_TEMPLATE,
    COUNTDOWN_CORNER_LEFT_TEMPLATE, COUNTDOWN_FLAG_TEMPLATE, COUNTDOWN_TEMPLATE, OverlayRenderer,
    encode_master, normalize_collection_logo,
};
use crate::media::images::processor::HttpTitleImageProcessor;

const MAX_TITLE_ID_LEN: usize = 128;

/// Where originals come from. Production fetches over HTTP; tests inject
/// bytes.
#[async_trait]
pub trait OverlaySourceFetch: Send + Sync {
    async fn fetch(&self, source_url: &str) -> AppResult<Vec<u8>>;
}

/// Fetches the poster URL the title presents, at full resolution, through
/// the title-image transport policy: DNS-pinned public targets, no
/// redirects, bounded size and retries.
pub struct HttpOverlaySourceFetch {
    processor: HttpTitleImageProcessor,
}

impl Default for HttpOverlaySourceFetch {
    fn default() -> Self {
        Self {
            processor: HttpTitleImageProcessor::shared(),
        }
    }
}

#[async_trait]
impl OverlaySourceFetch for HttpOverlaySourceFetch {
    async fn fetch(&self, source_url: &str) -> AppResult<Vec<u8>> {
        let (_, bytes, _, _) = self.processor.fetch_source(source_url).await?;
        Ok(bytes)
    }
}

pub struct OverlayEngine {
    root: PathBuf,
    renderer: OverlayRenderer,
    fetcher: Arc<dyn OverlaySourceFetch>,
    /// The artwork pipeline's processor: its pool and its AVIF switch.
    processor: HttpTitleImageProcessor,
    /// Slots for images drawn while a request waits.
    request_renders: Arc<tokio::sync::Semaphore>,
    /// Set once the crash-leftover sweep has run; every write waits on it.
    swept: tokio::sync::OnceCell<()>,
}

/// Images drawn for requests at once: dated posters and previews. Each is
/// one decode, one draw and one WebP or PNG encode on one thread, so this
/// bounds their threads and memory as the overlay pass bounds its renders.
/// Never more than the host's cores: see [`request_render_slots`].
const REQUEST_RENDERS_IN_FLIGHT: usize = 4;

/// How many request renders run at once on a host with `cores` cores.
fn request_render_slots(cores: usize) -> usize {
    REQUEST_RENDERS_IN_FLIGHT.min(cores).max(1)
}

impl OverlayEngine {
    /// `data_dir` is Scryer's data directory; the engine owns
    /// `data_dir/overlays`.
    pub fn new(data_dir: &Path, fetcher: Arc<dyn OverlaySourceFetch>) -> AppResult<Self> {
        Ok(Self::with_processor(
            data_dir,
            fetcher,
            HttpTitleImageProcessor::shared(),
        ))
    }

    pub fn with_http_fetch(data_dir: &Path) -> AppResult<Self> {
        Self::new(data_dir, Arc::new(HttpOverlaySourceFetch::default()))
    }

    pub(crate) fn with_processor(
        data_dir: &Path,
        fetcher: Arc<dyn OverlaySourceFetch>,
        processor: HttpTitleImageProcessor,
    ) -> Self {
        Self {
            root: data_dir.join("overlays"),
            renderer: OverlayRenderer::new(),
            fetcher,
            processor,
            request_renders: Arc::new(tokio::sync::Semaphore::new(request_render_slots(
                std::thread::available_parallelism().map_or(1, |n| n.get()),
            ))),
            swept: tokio::sync::OnceCell::new(),
        }
    }

    /// Wait until the crash-leftover sweep has run, running it on the first
    /// call. Every write into the overlay directories calls this first, so
    /// the sweep finishes before this engine starts any write, and writes
    /// that arrive meanwhile wait for it.
    async fn swept(&self) {
        self.swept
            .get_or_init(|| async {
                let swept = sweep_crash_leftovers(&self.root).await;
                if swept.removed > 0 {
                    tracing::info!(
                        removed = swept.removed,
                        "removed staging files a crash left in the overlay directories"
                    );
                }
                if swept.failed > 0 {
                    tracing::warn!(
                        failed = swept.failed,
                        "could not list or remove every staging file a crash left in the \
                         overlay directories"
                    );
                }
            })
            .await;
    }

    fn masters_dir(&self) -> PathBuf {
        self.root.join(MASTERS_DIR)
    }

    /// Logos uploaded for collection posters, one PNG per list.
    fn collection_logos_dir(&self) -> PathBuf {
        self.root.join(COLLECTION_LOGOS_DIR)
    }

    fn output_dir(&self, title_id: &str) -> AppResult<PathBuf> {
        Ok(self.root.join(OUTPUT_DIR).join(checked_title_id(title_id)?))
    }

    /// The directory and file name of a captured season or episode image.
    /// Every component is a checked id, so the path stays under
    /// `overlays/item-originals`.
    fn item_original_path(
        &self,
        connection_id: &str,
        kind: ItemArtworkKind,
        entity_id: &str,
    ) -> AppResult<(PathBuf, String)> {
        let dir = self
            .root
            .join(ITEM_ORIGINALS_DIR)
            .join(checked_title_id(connection_id)?)
            .join(kind.as_str());
        Ok((dir, checked_title_id(entity_id)?.to_string()))
    }

    /// The directory and file name of a title poster an earlier build kept
    /// from a server before its first upload. Every component is a checked
    /// id, so the path stays under `overlays/server-posters`.
    fn server_poster_path(
        &self,
        connection_id: &str,
        title_id: &str,
        item_id: &str,
    ) -> AppResult<(PathBuf, String)> {
        let dir = self
            .root
            .join(SERVER_POSTERS_DIR)
            .join(checked_title_id(connection_id)?)
            .join(checked_title_id(title_id)?);
        Ok((dir, checked_title_id(item_id)?.to_string()))
    }

    /// Run `work` with the renderer on a blocking thread of its own, for an
    /// image a request waits on: it must not queue behind a library's worth
    /// of renders on the artwork pool. At most [`request_render_slots`] run
    /// at once. A request past them waits, holding no thread, until one
    /// finishes; it never fails for want of a slot.
    async fn on_request<T, F>(&self, what: &'static str, work: F) -> AppResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&OverlayRenderer) -> AppResult<T> + Send + 'static,
    {
        let slot = self
            .request_renders
            .clone()
            .acquire_owned()
            .await
            .map_err(|error| AppError::Repository(format!("{what} failed: {error}")))?;
        let renderer = self.renderer.clone();
        tokio::task::spawn_blocking(move || {
            let _slot = slot;
            work(&renderer)
        })
        .await
        .map_err(|error| AppError::Repository(format!("{what} failed: {error}")))?
    }

    /// Run `work` with the renderer on the artwork pool.
    async fn on_pool<T, F>(&self, what: &'static str, work: F) -> AppResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&OverlayRenderer) -> AppResult<T> + Send + 'static,
    {
        let renderer = self.renderer.clone();
        self.processor
            .run_on_artwork_pool(what, move || work(&renderer))
            .await
    }
}

/// Title poster masters, one file per title.
const MASTERS_DIR: &str = "masters";
/// Uploaded collection logos, one file per list.
const COLLECTION_LOGOS_DIR: &str = "collection-logos";
/// Served copies, one directory per title.
const OUTPUT_DIR: &str = "output";
/// Captured season and episode images, one directory per connection.
const ITEM_ORIGINALS_DIR: &str = "item-originals";
/// Title posters kept by earlier builds, one directory per connection.
const SERVER_POSTERS_DIR: &str = "server-posters";

/// Title ids become path components, so only a conservative character set is
/// accepted. Anything else is refused before a path is built.
/// Uploaded collection logos larger than this are refused.
pub const MAX_COLLECTION_LOGO_BYTES: usize = 2 * 1024 * 1024;

/// A list subscription id usable as a file name: the same rule as title ids.
fn checked_collection_id(subscription_id: &str) -> AppResult<&str> {
    checked_title_id(subscription_id).map_err(|_| {
        AppError::Validation(format!(
            "list id is not usable as a logo path: {subscription_id:?}"
        ))
    })
}

fn checked_title_id(title_id: &str) -> AppResult<&str> {
    let valid = !title_id.is_empty()
        && title_id.len() <= MAX_TITLE_ID_LEN
        && title_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if valid {
        Ok(title_id)
    } else {
        Err(AppError::Validation(format!(
            "title id is not usable as an overlay path: {title_id:?}"
        )))
    }
}

fn master_file_name(title_id: &str) -> AppResult<String> {
    Ok(format!("{}.avif", checked_title_id(title_id)?))
}

fn output_file_name(variant: PosterOverlayVariant) -> String {
    format!("{}.avif", variant.file_stem())
}

fn io_error(action: &str, path: &Path, error: DiskError) -> AppError {
    let error = std::io::Error::from(error);
    AppError::Repository(format!("failed to {action} {}: {error}", path.display()))
}

/// Write `bytes` as `dir/name` through the disk service's atomic write, so
/// readers never see a partial file.
async fn write_atomic(dir: &Path, name: &str, bytes: Vec<u8>) -> AppResult<()> {
    let target = dir.join(name);
    Disk::process()
        .write_atomic(&target, bytes, Replace::Allowed, Access::Default)
        .await
        .map(drop)
        .map_err(|error| io_error("write", &target, error))
}

async fn read_optional(path: &Path) -> AppResult<Option<Vec<u8>>> {
    Disk::process()
        .read(path)
        .await
        .if_present()
        .map_err(|error| io_error("read", path, error))
}

/// A captured original is the user's artwork; one of Scryer's own copies is
/// never kept as one.
fn refuse_marked(bytes: &[u8]) -> AppResult<()> {
    if render::has_marker(bytes) {
        return Err(AppError::Repository(
            "an image carrying Scryer's overlay marker is not kept as an original".into(),
        ));
    }
    Ok(())
}

async fn remove_if_present(path: &Path) -> AppResult<()> {
    // A file already gone is `Removal::AlreadyAbsent`, not a failure.
    Disk::process()
        .remove(path, Remove::File)
        .await
        .map(drop)
        .map_err(|error| io_error("remove", path, error))
}

/// Remove `dir` and then up to `levels - 1` of its lexical ancestors, each
/// only when empty, stopping at the first that is not. Non-recursive: a
/// directory that still holds anything, or is a symlink, stays.
async fn remove_empty_dirs(dir: &Path, levels: usize) {
    let disk = Disk::process();
    for dir in dir.ancestors().take(levels) {
        // A directory already gone stops the walk too, as a failure does.
        if !matches!(
            disk.remove(dir, Remove::EmptyDir).await,
            Ok(Removal::Removed)
        ) {
            return;
        }
    }
}

/// Remove a directory and everything in it, or a symlink in its place
/// without following it. Missing is fine. Runs on the blocking pool.
async fn remove_tree(target: PathBuf) -> AppResult<()> {
    Disk::process()
        .remove(&target, Remove::Tree)
        .await
        .map(drop)
        .map_err(|error| io_error("remove", &target, error))
}

/// What a crash-leftover sweep did.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Swept {
    /// Staging files removed.
    pub(crate) removed: usize,
    /// Directories that could not be listed and staging files that could
    /// not be removed; each is left as it was.
    pub(crate) failed: usize,
}

/// Whether `name` is one the disk service's atomic write gives its staging
/// file: `.scryer-`, nine lowercase hex digits, `.partial`, and nothing else.
fn is_staging_name(name: &OsStr) -> bool {
    name.to_str()
        .and_then(|name| name.strip_prefix(".scryer-"))
        .and_then(|name| name.strip_suffix(".partial"))
        .is_some_and(|hex| {
            hex.len() == 9
                && hex
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        })
}

/// One directory's entries the sweep acts on.
#[derive(Default)]
struct SweepListing {
    /// Regular files with a staging name.
    leftovers: Vec<PathBuf>,
    /// Directories whose names `descend` accepts.
    dirs: Vec<PathBuf>,
    failed: usize,
}

/// List `dir` once: regular files with a staging name when `leftovers` is
/// set, and the directories whose names `descend` accepts. Kinds are read
/// only for those names, from the listing where it carries them. A missing
/// directory lists as empty.
async fn sweep_listing(dir: PathBuf, leftovers: bool, descend: fn(&str) -> bool) -> SweepListing {
    let disk = Disk::process();
    let listed = disk.visit(
        dir,
        SweepListing::default(),
        move |listing: &mut SweepListing, entry| {
            let Ok(entry) = entry else {
                listing.failed += 1;
                return ControlFlow::Continue(());
            };
            let name = entry.name();
            let wanted = if leftovers && is_staging_name(name) {
                EntryKind::File
            } else if name.to_str().is_some_and(descend) {
                EntryKind::Directory
            } else {
                return ControlFlow::Continue(());
            };
            match entry.kind() {
                Ok(kind) if kind != wanted => {}
                Ok(EntryKind::File) => listing.leftovers.push(entry.into_path()),
                Ok(_) => listing.dirs.push(entry.into_path()),
                Err(_) => listing.failed += 1,
            }
            ControlFlow::Continue(())
        },
    );
    match listed.await.if_present() {
        Ok(listing) => listing.unwrap_or_default(),
        Err(_) => SweepListing {
            failed: 1,
            ..SweepListing::default()
        },
    }
}

/// Remove the staging files the disk service's atomic write leaves when the
/// process dies between writing one and renaming it into place. Only
/// regular files named `.scryer-<nine lowercase hex>.partial`, and only in
/// the directories this engine writes into: `masters`, `collection-logos`,
/// each `output/{title_id}` and each `item-originals/{connection_id}/{kind}`.
/// Nothing deeper is listed, and only names a checked id or kind could have
/// are descended into. Each listing reads the directory once; a file is
/// removed by name, as a file, never followed.
///
/// No write of this process can own one of these files while this runs:
/// the engine is the only writer under `overlays`, and it runs this before
/// its first write and holds every write until it is done. When nothing is
/// found it removes nothing and writes nothing.
pub(crate) async fn sweep_crash_leftovers(root: &Path) -> Swept {
    fn none(_: &str) -> bool {
        false
    }
    fn checked_id(name: &str) -> bool {
        checked_title_id(name).is_ok()
    }
    fn item_kind(name: &str) -> bool {
        ItemArtworkKind::parse(name).is_some()
    }

    let mut swept = Swept::default();
    let mut targets = vec![root.join(MASTERS_DIR), root.join(COLLECTION_LOGOS_DIR)];
    let outputs = sweep_listing(root.join(OUTPUT_DIR), false, checked_id).await;
    swept.failed += outputs.failed;
    targets.extend(outputs.dirs);
    let connections = sweep_listing(root.join(ITEM_ORIGINALS_DIR), false, checked_id).await;
    swept.failed += connections.failed;
    for connection in connections.dirs {
        let kinds = sweep_listing(connection, false, item_kind).await;
        swept.failed += kinds.failed;
        targets.extend(kinds.dirs);
    }
    let disk = Disk::process();
    for dir in targets {
        let listing = sweep_listing(dir, true, none).await;
        swept.failed += listing.failed;
        for leftover in listing.leftovers {
            match disk.remove(&leftover, Remove::File).await {
                Ok(Removal::Removed) => swept.removed += 1,
                Ok(Removal::AlreadyAbsent) => {}
                Err(_) => swept.failed += 1,
            }
        }
    }
    swept
}

#[async_trait]
impl PosterOverlayEngine for OverlayEngine {
    async fn fetch_source(&self, source_url: &str) -> AppResult<Vec<u8>> {
        self.fetcher.fetch(source_url).await
    }

    async fn read_original(&self, title_id: &str) -> AppResult<Option<Vec<u8>>> {
        read_optional(&self.masters_dir().join(master_file_name(title_id)?)).await
    }

    async fn store_original(&self, title_id: &str, fetched: Vec<u8>) -> AppResult<StoredOriginal> {
        let name = master_file_name(title_id)?;
        let master = self
            .on_pool("poster master encode", move |_| encode_master(&fetched))
            .await?;
        let dir = self.masters_dir();
        self.swept().await;
        // The master is returned as well, so the disk write takes a copy.
        write_atomic(&dir, &name, master.clone()).await?;
        Ok(StoredOriginal {
            path: dir.join(name).to_string_lossy().into_owned(),
            master,
        })
    }

    async fn encode_original(
        &self,
        master: Vec<u8>,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        self.on_pool("poster restore encode", move |renderer| {
            renderer.encode_original(&master, format)
        })
        .await
    }

    async fn render(
        &self,
        request: PosterOverlayRenderRequest,
    ) -> AppResult<PosterOverlayRendered> {
        let avif_enabled = self.processor.avif_enabled();
        self.on_pool("overlay render", move |renderer| {
            renderer.render(
                &request.original,
                &request.template_svg,
                &request.values,
                avif_enabled,
                request.keep_push_base,
            )
        })
        .await
    }

    async fn compose_push(&self, request: PushComposeRequest) -> AppResult<PushPixels> {
        self.on_pool("overlay push compose", move |renderer| {
            renderer.compose_push(request.source, &request.template_svg, &request.values)
        })
        .await
    }

    async fn encode_push(
        &self,
        pixels: PushPixels,
        format: PushImageFormat,
        change_key: &str,
    ) -> AppResult<Vec<u8>> {
        let change_key = change_key.to_string();
        self.on_pool("overlay push encode", move |renderer| {
            renderer.encode_push(&pixels, format, &change_key)
        })
        .await
    }

    async fn render_preview(&self, request: PosterOverlayPreviewRequest) -> AppResult<Vec<u8>> {
        // An editor preview is one small WebP with no AVIF encode, so
        // it runs on its own blocking thread instead of queueing on the
        // artwork pool behind a library's worth of renders.
        self.on_request("overlay preview", move |renderer| {
            match (request.shape, request.layer_only) {
                (OverlayTemplateShape::Poster, true) => {
                    renderer.render_preview_layer(&request.template_svg, &request.values)
                }
                (OverlayTemplateShape::Poster, false) => renderer.render_preview(
                    request.background.as_deref(),
                    &request.template_svg,
                    &request.values,
                ),
                (OverlayTemplateShape::Episode, true) => {
                    renderer.render_episode_preview_layer(&request.template_svg, &request.values)
                }
                (OverlayTemplateShape::Episode, false) => {
                    renderer.render_episode_preview(&request.template_svg, &request.values)
                }
            }
        })
        .await
    }

    async fn render_preview_still(&self, still: Vec<u8>) -> AppResult<Vec<u8>> {
        self.on_request("episode preview still", move |renderer| {
            renderer.render_episode_preview_still(&still)
        })
        .await
    }

    async fn store_collection_logo(&self, subscription_id: &str, bytes: Vec<u8>) -> AppResult<()> {
        let name = format!("{}.png", checked_collection_id(subscription_id)?);
        if bytes.len() > MAX_COLLECTION_LOGO_BYTES {
            return Err(AppError::validation_refused(
                scryer_application::overlays::reasons::COLLECTION_LOGO_TOO_LARGE,
                format!(
                    "logos may be at most {} MB",
                    MAX_COLLECTION_LOGO_BYTES / (1024 * 1024)
                ),
            ));
        }
        let png = self
            .on_pool("reading the logo", move |_| {
                normalize_collection_logo(&bytes)
            })
            .await?;
        self.swept().await;
        write_atomic(&self.collection_logos_dir(), &name, png).await
    }

    async fn read_collection_logo(&self, subscription_id: &str) -> AppResult<Option<Vec<u8>>> {
        let name = format!("{}.png", checked_collection_id(subscription_id)?);
        read_optional(&self.collection_logos_dir().join(name)).await
    }

    async fn collection_logo_ids(&self) -> AppResult<std::collections::HashSet<String>> {
        let dir = self.collection_logos_dir();
        // Names only: no entry's kind is read.
        let disk = Disk::process();
        let found = disk.visit(
            dir.clone(),
            Ok(std::collections::HashSet::new()),
            |ids: &mut Result<std::collections::HashSet<String>, DiskError>, entry| {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(error) => {
                        *ids = Err(error);
                        return ControlFlow::Break(());
                    }
                };
                let id = entry
                    .path()
                    .file_name()
                    .and_then(|name| name.to_str())
                    .and_then(|name| name.strip_suffix(".png"));
                if let (Ok(ids), Some(id)) = (ids.as_mut(), id)
                    && checked_collection_id(id).is_ok()
                {
                    ids.insert(id.to_string());
                }
                ControlFlow::Continue(())
            },
        );
        // Only a missing directory reads as no logos; a failed entry fails.
        match found.await.if_present() {
            Ok(None) => Ok(std::collections::HashSet::new()),
            Ok(Some(ids)) => ids.map_err(|error| io_error("list", &dir, error)),
            Err(error) => Err(io_error("list", &dir, error)),
        }
    }

    async fn render_collection_poster(
        &self,
        request: CollectionPosterRequest,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        self.on_pool("collection poster render", move |renderer| {
            renderer.render_collection_poster(
                request.background,
                request.logo.as_deref(),
                request.custom_logo.as_deref(),
                &request.text,
                format,
            )
        })
        .await
    }

    async fn write_outputs(
        &self,
        title_id: &str,
        mut variants: Vec<(PosterOverlayVariant, Vec<u8>)>,
    ) -> AppResult<()> {
        let dir = self.output_dir(title_id)?;
        // With AVIF off nothing is served from here: the plain poster is.
        if variants.is_empty() {
            return Ok(());
        }
        self.swept().await;
        // Smaller variants first: `full.avif` landing last means a complete
        // set exists whenever the full-size output does.
        for variant in [
            PosterOverlayVariant::W70,
            PosterOverlayVariant::W250,
            PosterOverlayVariant::Full,
        ] {
            let bytes = variants
                .iter_mut()
                .find(|(candidate, _)| *candidate == variant)
                .map(|(_, bytes)| std::mem::take(bytes))
                .ok_or_else(|| {
                    AppError::Repository(format!(
                        "overlay render is missing the {} variant",
                        variant.file_stem()
                    ))
                })?;
            write_atomic(&dir, &output_file_name(variant), bytes).await?;
        }
        Ok(())
    }

    async fn read_output(
        &self,
        title_id: &str,
        variant: PosterOverlayVariant,
    ) -> AppResult<Option<Vec<u8>>> {
        read_optional(&self.output_dir(title_id)?.join(output_file_name(variant))).await
    }

    async fn remove_outputs(&self, title_id: &str) -> AppResult<()> {
        let dir = self.output_dir(title_id)?;
        for variant in PosterOverlayVariant::ALL {
            let name = output_file_name(variant);
            remove_if_present(&dir.join(&name)).await?;
        }
        // Non-recursive: fails harmlessly if anything unexpected remains.
        let _ = Disk::process().remove(&dir, Remove::EmptyDir).await;
        Ok(())
    }

    async fn remove_master(&self, title_id: &str) -> AppResult<()> {
        let dir = self.masters_dir();
        let name = master_file_name(title_id)?;
        remove_if_present(&dir.join(&name)).await
    }

    async fn read_item_original(
        &self,
        connection_id: &str,
        kind: ItemArtworkKind,
        entity_id: &str,
    ) -> AppResult<Option<Vec<u8>>> {
        let (dir, name) = self.item_original_path(connection_id, kind, entity_id)?;
        read_optional(&dir.join(name)).await
    }

    async fn store_item_original(
        &self,
        connection_id: &str,
        kind: ItemArtworkKind,
        entity_id: &str,
        bytes: Vec<u8>,
    ) -> AppResult<()> {
        refuse_marked(&bytes)?;
        let (dir, name) = self.item_original_path(connection_id, kind, entity_id)?;
        self.swept().await;
        write_atomic(&dir, &name, bytes).await
    }

    async fn read_server_poster(
        &self,
        connection_id: &str,
        title_id: &str,
        item_id: &str,
    ) -> AppResult<Option<Vec<u8>>> {
        let (dir, name) = self.server_poster_path(connection_id, title_id, item_id)?;
        read_optional(&dir.join(name)).await
    }

    async fn remove_server_poster(
        &self,
        connection_id: &str,
        title_id: &str,
        item_id: &str,
    ) -> AppResult<()> {
        // Deletion: the one poster this key names, kept by an earlier build.
        // Callers remove it only after it is back on
        // the server or the server was seen showing a poster that is not
        // Scryer's. Then the title's and the connection's directories and the
        // `server-posters` directory, which nothing writes any more, each
        // only when empty.
        let (dir, name) = self.server_poster_path(connection_id, title_id, item_id)?;
        remove_if_present(&dir.join(&name)).await?;
        remove_empty_dirs(&dir, 3).await;
        Ok(())
    }

    async fn remove_item_original(
        &self,
        connection_id: &str,
        kind: ItemArtworkKind,
        entity_id: &str,
    ) -> AppResult<()> {
        // Deletion: the one captured image this key names, written by
        // `store_item_original`. Callers remove it only
        // after the image is back on the server or the server was seen
        // showing one that is not Scryer's. Then the kind's and the
        // connection's directories, each only when empty.
        let (dir, name) = self.item_original_path(connection_id, kind, entity_id)?;
        remove_if_present(&dir.join(&name)).await?;
        remove_empty_dirs(&dir, 2).await;
        Ok(())
    }

    async fn remove_connection_captures(&self, connection_id: &str) -> AppResult<()> {
        // Deletion: once the connection is deleted, its own directory under
        // each of the two fixed capture roots, and nothing else. The id is a
        // checked single path component, so each target is a direct child
        // of its root; a symlink there is removed, never followed.
        let connection_id = checked_title_id(connection_id)?;
        let mut failed = None;
        for root in [SERVER_POSTERS_DIR, ITEM_ORIGINALS_DIR] {
            let base = self.root.join(root);
            let target = base.join(connection_id);
            if target.parent() != Some(base.as_path()) {
                return Err(AppError::Validation(format!(
                    "connection id is not usable as an overlay path: {connection_id:?}"
                )));
            }
            if let Err(error) = remove_tree(target).await {
                failed = Some(error);
            }
        }
        // Nothing writes `server-posters` any more: it goes once empty.
        remove_empty_dirs(&self.root.join(SERVER_POSTERS_DIR), 1).await;
        failed.map_or(Ok(()), Err)
    }

    async fn render_item_badge(
        &self,
        request: ItemBadgeRenderRequest,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        let (template, fields) = match request.template {
            Some(template) => (Some(template.svg), template.fields),
            None => (None, OverlayFields::default()),
        };
        let values = fields.with_countdown(request.countdown).template_values();
        self.on_pool("season or episode badge render", move |renderer| {
            renderer.render_badge_push(
                &request.original,
                template.as_deref(),
                &values,
                request.input_hash.as_deref(),
                request.shape,
                format,
            )
        })
        .await
    }

    fn has_marker(&self, bytes: &[u8]) -> bool {
        render::has_marker(bytes)
    }

    fn validate_template(&self, svg: &str) -> AppResult<()> {
        self.renderer.validate(svg)
    }

    fn builtin_template(&self) -> &'static str {
        BUILTIN_TEMPLATE
    }

    fn builtin_episode_template(&self) -> &'static str {
        super::template::EPISODE_BUILTIN_TEMPLATE
    }

    fn countdown_style_template(&self, style: PosterCountdownStyle) -> &'static str {
        match style {
            PosterCountdownStyle::CornerRibbon => COUNTDOWN_TEMPLATE,
            PosterCountdownStyle::CornerRibbonLeft => COUNTDOWN_CORNER_LEFT_TEMPLATE,
            PosterCountdownStyle::Flag => COUNTDOWN_FLAG_TEMPLATE,
            PosterCountdownStyle::Bookmark => COUNTDOWN_BOOKMARK_TEMPLATE,
            PosterCountdownStyle::Badge => COUNTDOWN_BADGE_TEMPLATE,
        }
    }

    fn countdown_template(&self) -> Arc<str> {
        self.renderer.countdown_template()
    }

    fn set_countdown_template(&self, svg: Option<&str>) {
        self.renderer.set_countdown_template(svg);
    }

    async fn render_dated_poster(
        &self,
        request: PushComposeRequest,
        variant: PosterOverlayVariant,
    ) -> AppResult<PosterOverlayLayerImage> {
        let PushComposeSource::Original(original) = request.source else {
            return Err(AppError::Repository(
                "a dated poster is drawn from the original".into(),
            ));
        };
        self.on_request("dated poster render", move |renderer| {
            let (bytes, content_type) = renderer.render_dated_poster(
                original,
                &request.template_svg,
                &request.values,
                variant.width(),
            )?;
            Ok(PosterOverlayLayerImage {
                bytes,
                content_type,
            })
        })
        .await
    }

    async fn render_countdown_layer(
        &self,
        countdown: OverlayCountdown,
        shape: PushShape,
        width: u32,
        height: u32,
    ) -> AppResult<PosterOverlayLayerImage> {
        let values = OverlayFields::default()
            .with_countdown(Some(countdown))
            .template_values();
        self.on_request("countdown layer render", move |renderer| {
            Ok(PosterOverlayLayerImage {
                bytes: renderer.render_countdown_layer(shape, width, height, &values)?,
                content_type: "image/png",
            })
        })
        .await
    }
}

#[cfg(test)]
mod request_slot_tests {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    use super::*;

    struct NoFetch;

    #[async_trait]
    impl OverlaySourceFetch for NoFetch {
        async fn fetch(&self, _source_url: &str) -> AppResult<Vec<u8>> {
            Err(AppError::Repository("no source in this test".into()))
        }
    }

    #[test]
    fn request_slots_never_exceed_the_cores() {
        assert_eq!(request_render_slots(1), 1);
        assert_eq!(request_render_slots(2), 2);
        assert_eq!(request_render_slots(4), 4);
        assert_eq!(request_render_slots(64), REQUEST_RENDERS_IN_FLIGHT);
        assert_eq!(request_render_slots(0), 1);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_request_past_the_slots_waits_until_one_frees() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Arc::new(OverlayEngine::new(dir.path(), Arc::new(NoFetch)).unwrap());
        let slots = engine.request_renders.available_permits();
        assert!((1..=REQUEST_RENDERS_IN_FLIGHT).contains(&slots));

        // Each render says when it starts, then holds its slot until its
        // Notify is signalled. `notify_one` keeps a permit when no one waits
        // yet, so a release sent before the render waits is not lost.
        let (started_tx, mut started_rx) = tokio::sync::mpsc::unbounded_channel::<usize>();
        let order = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let render = |index: usize| {
            let engine = engine.clone();
            let started_tx = started_tx.clone();
            let order = order.clone();
            let release = Arc::new(tokio::sync::Notify::new());
            let held = release.clone();
            let run = async move {
                engine
                    .on_request("slot test", move |_| {
                        order.lock().unwrap().push(format!("start {index}"));
                        started_tx.send(index).unwrap();
                        tokio::runtime::Handle::current().block_on(held.notified());
                        Ok(index)
                    })
                    .await
            };
            (run, release)
        };

        let mut holders = Vec::new();
        for index in 0..slots {
            let (run, release) = render(index);
            holders.push((tokio::spawn(run), release));
        }
        for _ in 0..slots {
            started_rx.recv().await.unwrap();
        }
        assert_eq!(engine.request_renders.available_permits(), 0);

        // One more: polled while every slot is held, it waits for one and
        // has not started.
        let (extra, extra_release) = render(slots);
        let mut extra = Box::pin(extra);
        let mut cx = Context::from_waker(Waker::noop());
        assert!(matches!(extra.as_mut().poll(&mut cx), Poll::Pending));
        assert!(started_rx.try_recv().is_err());

        // A slot frees; only then does it start.
        let (first, first_release) = holders.remove(0);
        order.lock().unwrap().push("release 0".into());
        first_release.notify_one();
        assert_eq!(first.await.unwrap().unwrap(), 0);
        let extra = tokio::spawn(extra);
        assert_eq!(started_rx.recv().await.unwrap(), slots);
        extra_release.notify_one();
        assert_eq!(extra.await.unwrap().unwrap(), slots);
        for (holder, release) in holders {
            release.notify_one();
            holder.await.unwrap().unwrap();
        }

        let order = order.lock().unwrap().clone();
        let released = order.iter().position(|entry| entry == "release 0").unwrap();
        let extra_started = order
            .iter()
            .position(|entry| *entry == format!("start {slots}"))
            .unwrap();
        assert!(released < extra_started, "{order:?}");
        assert_eq!(engine.request_renders.available_permits(), slots);
    }
}

#[cfg(test)]
mod sweep_tests {
    use std::collections::BTreeSet;

    use super::*;

    struct NoFetch;

    #[async_trait]
    impl OverlaySourceFetch for NoFetch {
        async fn fetch(&self, _source_url: &str) -> AppResult<Vec<u8>> {
            Err(AppError::Repository("no fetch in these tests".into()))
        }
    }

    fn put(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"synthetic").unwrap();
    }

    /// Every file under `root`, relative to it.
    fn files(root: &Path) -> BTreeSet<String> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_symlink() || !path.is_dir() {
                    let relative = path.strip_prefix(root).unwrap();
                    out.insert(relative.to_string_lossy().replace('\\', "/"));
                } else {
                    walk(root, &path, out);
                }
            }
        }
        let mut out = BTreeSet::new();
        if root.exists() {
            walk(root, root, &mut out);
        }
        out
    }

    const LEFTOVERS: [&str; 5] = [
        "masters/.scryer-0a1b2c3d4.partial",
        "collection-logos/.scryer-fedcba987.partial",
        "output/title-1/.scryer-00000000a.partial",
        "item-originals/conn-1/season/.scryer-abcdef012.partial",
        "item-originals/conn-1/episode/.scryer-999999999.partial",
    ];

    /// Names and places the sweep must leave alone.
    const KEPT: [&str; 17] = [
        "masters/title-1.avif",
        "masters/.scryer-0a1b2c3d.partial",
        "masters/.scryer-0a1b2c3d4e.partial",
        // Not a case twin of a leftover: some filesystems fold case.
        "masters/.scryer-ABCDEF012.partial",
        "masters/.scryer-0a1b2c3d4.tmp",
        "masters/.scryer-0a1b2c3d4.partial.bak",
        "masters/x.scryer-0a1b2c3d4.partial",
        "masters/.scryer-0a1b2c3g4.partial",
        "masters/.scry-sf-0a1b2c3d4.partial",
        "masters/.scryer-123456789.partial/inside",
        "output/title-1/full.avif",
        "output/title-1/deeper/.scryer-333333333.partial",
        ".scryer-111111111.partial",
        "server-posters/conn-1/title-1/.scryer-222222222.partial",
        "item-originals/conn-1/.scryer-444444444.partial",
        "item-originals/conn-1/other/.scryer-555555555.partial",
        "output/.scryer-777777777.partial",
    ];

    #[tokio::test]
    async fn removes_only_staging_files_in_the_directories_the_engine_writes() {
        let data = tempfile::tempdir().unwrap();
        let root = data.path().join("overlays");
        for name in LEFTOVERS.iter().chain(&KEPT) {
            put(&root.join(name));
        }
        // Next to the overlay directory, not in it.
        put(&data.path().join(".scryer-666666666.partial"));
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            root.join("masters/title-1.avif"),
            root.join("collection-logos/.scryer-bbbbbbbbb.partial"),
        )
        .unwrap();

        let swept = sweep_crash_leftovers(&root).await;

        assert_eq!(
            swept,
            Swept {
                removed: LEFTOVERS.len(),
                failed: 0
            }
        );
        let mut expected: BTreeSet<String> = KEPT.iter().map(|name| name.to_string()).collect();
        #[cfg(unix)]
        expected.insert("collection-logos/.scryer-bbbbbbbbb.partial".into());
        assert_eq!(files(&root), expected);
        assert!(data.path().join(".scryer-666666666.partial").exists());
    }

    #[tokio::test]
    async fn with_nothing_to_remove_it_removes_and_creates_nothing() {
        let data = tempfile::tempdir().unwrap();
        let root = data.path().join("overlays");
        assert_eq!(sweep_crash_leftovers(&root).await, Swept::default());
        assert!(!root.exists(), "a missing overlay directory stays missing");

        for name in KEPT {
            put(&root.join(name));
        }
        let before = files(&root);
        assert_eq!(sweep_crash_leftovers(&root).await, Swept::default());
        assert_eq!(files(&root), before);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_staging_file_that_cannot_be_removed_is_counted_and_kept() {
        use std::os::unix::fs::PermissionsExt;

        let data = tempfile::tempdir().unwrap();
        let root = data.path().join("overlays");
        let masters = root.join(MASTERS_DIR);
        put(&masters.join(".scryer-0a1b2c3d4.partial"));
        put(&root.join("collection-logos/.scryer-fedcba987.partial"));
        std::fs::set_permissions(&masters, std::fs::Permissions::from_mode(0o555)).unwrap();
        // A user who can still create files here can remove them too, and
        // the failure cannot be produced.
        let writable = std::fs::write(masters.join("probe"), b"").is_ok();

        let swept = sweep_crash_leftovers(&root).await;
        std::fs::set_permissions(&masters, std::fs::Permissions::from_mode(0o755)).unwrap();

        if writable {
            return;
        }
        assert_eq!(
            swept,
            Swept {
                removed: 1,
                failed: 1
            }
        );
        assert!(masters.join(".scryer-0a1b2c3d4.partial").exists());
        assert!(
            !root
                .join("collection-logos/.scryer-fedcba987.partial")
                .exists()
        );
    }

    #[tokio::test]
    async fn the_engine_sweeps_once_before_its_first_write() {
        let data = tempfile::tempdir().unwrap();
        let root = data.path().join("overlays");
        put(&root.join(LEFTOVERS[0]));
        let engine = OverlayEngine::new(data.path(), Arc::new(NoFetch)).unwrap();
        // Reads do not sweep.
        assert!(engine.read_original("title-1").await.unwrap().is_none());
        assert!(root.join(LEFTOVERS[0]).exists());

        let variants = || {
            PosterOverlayVariant::ALL
                .into_iter()
                .map(|variant| (variant, b"synthetic".to_vec()))
                .collect()
        };
        engine.write_outputs("title-1", variants()).await.unwrap();
        assert!(!root.join(LEFTOVERS[0]).exists());

        // A later write does not sweep again.
        put(&root.join(LEFTOVERS[1]));
        engine.write_outputs("title-2", variants()).await.unwrap();
        assert!(root.join(LEFTOVERS[1]).exists());
    }
}
