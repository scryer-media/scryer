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
//! ```
//!
//! Copies pushed to media servers are never written here: they are encoded
//! in memory when a push needs one.
//!
//! Deletion is limited to the three fixed output file names, their temp
//! siblings, and the then-empty output directory of one title. Originals are
//! only ever replaced by an atomic rename, never deleted.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use scryer_application::overlays::{
    CollectionPosterRequest, PosterOverlayEngine, PosterOverlayPreviewRequest,
    PosterOverlayRenderRequest, PosterOverlayRendered, PosterOverlayVariant, PushImageFormat,
    PushShape,
};
use scryer_application::{AppError, AppResult};

use super::render::{self, BUILTIN_TEMPLATE, OverlayRenderer, normalize_collection_logo};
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

async fn remove_if_present(path: &Path) -> AppResult<()> {
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error("remove", path, error)),
    }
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
            )
        })
        .await
    }

    async fn render_push(
        &self,
        request: PosterOverlayRenderRequest,
        shape: PushShape,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        self.on_pool("overlay push render", move |renderer| {
            renderer.render_push(
                &request.original,
                &request.template_svg,
                &request.values,
                &request.input_hash,
                shape,
                format,
            )
        })
        .await
    }

    async fn render_preview(&self, request: PosterOverlayPreviewRequest) -> AppResult<Vec<u8>> {
        self.on_pool("overlay preview", move |renderer| {
            renderer.render_preview(
                request.background.as_deref(),
                &request.template_svg,
                &request.values,
            )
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

    fn has_marker(&self, bytes: &[u8]) -> bool {
        render::has_marker(bytes)
    }

    fn validate_template(&self, svg: &str) -> AppResult<()> {
        self.renderer.validate(svg)
    }

    fn builtin_template(&self) -> &'static str {
        BUILTIN_TEMPLATE
    }
}
