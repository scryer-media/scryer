//! Overlay engine: owns `<data_dir>/overlays/` and the source fetch. Its CPU
//! work runs on the artwork pipeline's pool.
//!
//! File layout (every path is derived from a validated id, never read back
//! from the database):
//!
//! ```text
//! overlays/originals/{title_id}           pristine source poster, as fetched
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
//! `item-originals` and `server-posters`, then `server-posters` when empty.
//! Title originals are only ever replaced by an atomic rename, never
//! deleted.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use scryer_application::overlays::{
    CollectionPosterRequest, ItemArtworkKind, ItemBadgeRenderRequest, OverlayCountdown,
    OverlayFields, PosterCountdownStyle, PosterOverlayEngine, PosterOverlayLayerImage,
    PosterOverlayPreviewRequest, PosterOverlayRenderRequest, PosterOverlayRendered,
    PosterOverlayVariant, PushComposeRequest, PushComposeSource, PushImageFormat, PushPixels,
    PushShape,
};
use scryer_application::{AppError, AppResult};

use super::render::{
    self, BUILTIN_TEMPLATE, COUNTDOWN_BADGE_TEMPLATE, COUNTDOWN_BOOKMARK_TEMPLATE,
    COUNTDOWN_CORNER_LEFT_TEMPLATE, COUNTDOWN_FLAG_TEMPLATE, COUNTDOWN_TEMPLATE, OverlayRenderer,
    normalize_collection_logo,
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
        }
    }

    fn originals_dir(&self) -> PathBuf {
        self.root.join("originals")
    }

    /// Logos uploaded for collection posters, one PNG per list.
    fn collection_logos_dir(&self) -> PathBuf {
        self.root.join("collection-logos")
    }

    fn original_path(&self, title_id: &str) -> AppResult<PathBuf> {
        Ok(self.originals_dir().join(checked_title_id(title_id)?))
    }

    fn output_dir(&self, title_id: &str) -> AppResult<PathBuf> {
        Ok(self.root.join("output").join(checked_title_id(title_id)?))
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
    /// of renders on the artwork pool.
    async fn on_request<T, F>(&self, what: &'static str, work: F) -> AppResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&OverlayRenderer) -> AppResult<T> + Send + 'static,
    {
        let renderer = self.renderer.clone();
        tokio::task::spawn_blocking(move || work(&renderer))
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

fn output_file_name(variant: PosterOverlayVariant) -> String {
    format!("{}.avif", variant.file_stem())
}

fn temp_name(name: &str) -> String {
    format!(".{name}.tmp")
}

fn io_error(action: &str, path: &Path, error: std::io::Error) -> AppError {
    AppError::Repository(format!("failed to {action} {}: {error}", path.display()))
}

/// Write `bytes` beside `target` and rename over it, so readers never see a
/// partial file.
async fn write_atomic(dir: &Path, name: &str, bytes: &[u8]) -> AppResult<()> {
    tokio::fs::create_dir_all(dir)
        .await
        .map_err(|error| io_error("create", dir, error))?;
    let temp = dir.join(temp_name(name));
    let target = dir.join(name);
    tokio::fs::write(&temp, bytes)
        .await
        .map_err(|error| io_error("write", &temp, error))?;
    tokio::fs::rename(&temp, &target)
        .await
        .map_err(|error| io_error("replace", &target, error))
}

async fn read_optional(path: &Path) -> AppResult<Option<Vec<u8>>> {
    match tokio::fs::read(path).await {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error("read", path, error)),
    }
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
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error("remove", path, error)),
    }
}

/// Remove `dir` and then up to `levels - 1` of its lexical ancestors, each
/// only when empty, stopping at the first that is not. Non-recursive: a
/// directory that still holds anything, or is a symlink, stays.
async fn remove_empty_dirs(dir: &Path, levels: usize) {
    for dir in dir.ancestors().take(levels) {
        if tokio::fs::remove_dir(dir).await.is_err() {
            return;
        }
    }
}

/// Remove a directory and everything in it, or a symlink in its place
/// without following it. Missing is fine. Runs on the blocking pool.
async fn remove_tree(target: PathBuf) -> AppResult<()> {
    tokio::task::spawn_blocking(move || match std::fs::remove_dir_all(&target) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error("remove", &target, error)),
    })
    .await
    .map_err(|error| AppError::Repository(format!("removing kept images failed: {error}")))?
}

#[async_trait]
impl PosterOverlayEngine for OverlayEngine {
    async fn fetch_source(&self, source_url: &str) -> AppResult<Vec<u8>> {
        self.fetcher.fetch(source_url).await
    }

    async fn read_original(&self, title_id: &str) -> AppResult<Option<Vec<u8>>> {
        read_optional(&self.original_path(title_id)?).await
    }

    async fn store_original(&self, title_id: &str, bytes: Vec<u8>) -> AppResult<String> {
        let name = checked_title_id(title_id)?;
        let dir = self.originals_dir();
        write_atomic(&dir, name, &bytes).await?;
        Ok(dir.join(name).to_string_lossy().into_owned())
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
        // An editor preview is one small PNG or JPEG with no AVIF encode, so
        // it runs on its own blocking thread instead of queueing on the
        // artwork pool behind a library's worth of renders.
        let renderer = self.renderer.clone();
        let preview = tokio::task::spawn_blocking(move || {
            if request.layer_only {
                renderer.render_preview_layer(&request.template_svg, &request.values)
            } else {
                renderer.render_preview(
                    request.background.as_deref(),
                    &request.template_svg,
                    &request.values,
                )
            }
        });
        preview
            .await
            .map_err(|error| AppError::Repository(format!("overlay preview failed: {error}")))?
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
        write_atomic(&self.collection_logos_dir(), &name, &png).await
    }

    async fn read_collection_logo(&self, subscription_id: &str) -> AppResult<Option<Vec<u8>>> {
        let name = format!("{}.png", checked_collection_id(subscription_id)?);
        read_optional(&self.collection_logos_dir().join(name)).await
    }

    async fn collection_logo_ids(&self) -> AppResult<std::collections::HashSet<String>> {
        let dir = self.collection_logos_dir();
        let mut ids = std::collections::HashSet::new();
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(ids),
            Err(error) => return Err(io_error("list", &dir, error)),
        };
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|error| io_error("list", &dir, error))?
        {
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|name| name.strip_suffix(".png")) else {
                continue;
            };
            if checked_collection_id(id).is_ok() {
                ids.insert(id.to_string());
            }
        }
        Ok(ids)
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
        rendered: &PosterOverlayRendered,
    ) -> AppResult<()> {
        let dir = self.output_dir(title_id)?;
        // With AVIF off nothing is served from here: the plain poster is.
        if rendered.variants.is_empty() {
            return Ok(());
        }
        // Smaller variants first: `full.avif` landing last means a complete
        // set exists whenever the full-size output does.
        for variant in [
            PosterOverlayVariant::W70,
            PosterOverlayVariant::W250,
            PosterOverlayVariant::Full,
        ] {
            let bytes = rendered
                .variants
                .iter()
                .find(|(candidate, _)| *candidate == variant)
                .map(|(_, bytes)| bytes)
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
            remove_if_present(&dir.join(temp_name(&name))).await?;
        }
        // Non-recursive: fails harmlessly if anything unexpected remains.
        match tokio::fs::remove_dir(&dir).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Ok(()),
        }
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
        write_atomic(&dir, &name, &bytes).await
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
        // Deletion: the one poster this key names, kept by an earlier build,
        // and its temp sibling. Callers remove it only after it is back on
        // the server or the server was seen showing a poster that is not
        // Scryer's. Then the title's and the connection's directories and the
        // `server-posters` directory, which nothing writes any more, each
        // only when empty.
        let (dir, name) = self.server_poster_path(connection_id, title_id, item_id)?;
        remove_if_present(&dir.join(&name)).await?;
        remove_if_present(&dir.join(temp_name(&name))).await?;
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
        // `store_item_original`, and its temp sibling. Callers remove it only
        // after the image is back on the server or the server was seen
        // showing one that is not Scryer's. Then the kind's and the
        // connection's directories, each only when empty.
        let (dir, name) = self.item_original_path(connection_id, kind, entity_id)?;
        remove_if_present(&dir.join(&name)).await?;
        remove_if_present(&dir.join(temp_name(&name))).await?;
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
        let values = OverlayFields::default()
            .with_countdown(Some(request.countdown))
            .template_values();
        self.on_pool("season or episode badge render", move |renderer| {
            renderer.render_badge_push(
                &request.original,
                &values,
                &request.input_hash,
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
