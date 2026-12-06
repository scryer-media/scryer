use std::cell::Cell;
use std::sync::Arc;

use super::normalize_title_image_source_url;
use super::{MAX_SOURCE_BYTES, pixels};
use async_trait::async_trait;
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, ETAG, LAST_MODIFIED};
use scryer_application::host_tier::{HostTier, host_tier};
use scryer_application::{
    AppError, AppResult, TitleImageKind, TitleImageProcessor, TitleImageSourceResult,
    TitleImageVariantSpec,
};
use scryer_image_processing::jpeg::ProgressiveRows;
use scryer_image_processing::limits::MAX_SOURCE_PIXELS;
use scryer_outbound_http::{
    OutboundHttpClient, OutboundHttpError, RateLimitRegistry, RequestPolicy,
    no_redirect_reqwest_client,
};

/// Fewest pixels the memory-scaled limit goes down to: about 64 MiB of RGBA,
/// still twice the largest provider artwork.
const MIN_SOURCE_PIXELS: u64 = 16_000_000;
/// Bytes per source pixel budgeted for one image at its peak.
const PEAK_BYTES_PER_SOURCE_PIXEL: u64 = 20;
/// One image may use this fraction of the memory available to Scryer, so the
/// four artwork workers together stay within a quarter of it.
const MEMORY_DIVISOR_PER_IMAGE: u64 = 16;

/// Most pixels source artwork may have, scaled to the memory available to
/// Scryer: never above [`MAX_SOURCE_PIXELS`], never below
/// [`MIN_SOURCE_PIXELS`], and [`MAX_SOURCE_PIXELS`] when memory is unknown.
fn source_pixel_limit_for_memory(memory_bytes: Option<u64>) -> u64 {
    memory_bytes.map_or(MAX_SOURCE_PIXELS, |bytes| {
        (bytes / MEMORY_DIVISOR_PER_IMAGE / PEAK_BYTES_PER_SOURCE_PIXEL)
            .clamp(MIN_SOURCE_PIXELS, MAX_SOURCE_PIXELS)
    })
}

/// [`source_pixel_limit_for_memory`] for this host, read once per process.
pub(crate) fn source_pixel_limit() -> u64 {
    static LIMIT: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| {
        let memory_bytes = scryer_application::host_memory::memory_available_to_process_bytes();
        let limit = source_pixel_limit_for_memory(memory_bytes);
        tracing::info!(
            memory_bytes,
            max_pixels = limit,
            "artwork source pixel limit set"
        );
        limit
    })
}

/// How title artwork and cached JPEGs decode a progressive JPEG's rows on a
/// host of `tier`: banded on a small host, for the least memory; with whole
/// planes on a standard host, the faster decode.
fn progressive_rows_for(tier: HostTier) -> ProgressiveRows {
    match tier {
        HostTier::Small => ProgressiveRows::Banded,
        HostTier::Standard => ProgressiveRows::WholePlanes,
    }
}

/// [`progressive_rows_for`] this host's tier.
pub(crate) fn progressive_rows() -> ProgressiveRows {
    progressive_rows_for(host_tier())
}

/// Posters that are served: title posters, their width copies and the
/// overlay copies the UI serves and media servers receive. Their size
/// matters, so they take the slower, smaller encode.
pub(crate) const AVIF_SPEED: u8 = 4;
/// Overlay masters: encoded once, decoded for every render and never
/// served, so they take the faster encode.
pub(crate) const MASTER_AVIF_SPEED: u8 = 6;
pub(crate) const AVIF_QUALITY: u8 = 85;
/// Backgrounds are large and shown behind other content, so they encode
/// faster and smaller than posters. Only new encodes use this: a stored
/// variant is re-encoded only when its source changes or it is missing.
const BACKGROUND_AVIF_SPEED: u8 = 7;
const BACKGROUND_AVIF_QUALITY: u8 = 80;
/// Thread name prefix of the artwork workers; short enough that the index
/// survives the 15-byte thread name limit some platforms impose.
pub(crate) const ARTWORK_THREAD_PREFIX: &str = "scry-aw-";

thread_local! {
    /// Set on each artwork worker as it starts, and on no other thread.
    static ARTWORK_WORKER: Cell<bool> = const { Cell::new(false) };
}

/// Refuses work that must run on an artwork worker when the calling
/// thread is not one. AVIF encodes go through this, so rav1e's nested work
/// always lands on the artwork pool and peak memory stays within its
/// workers.
pub(crate) fn require_artwork_worker() -> AppResult<()> {
    if ARTWORK_WORKER.with(Cell::get) {
        Ok(())
    } else {
        Err(AppError::Repository(
            "AVIF encoding requires an artwork worker".into(),
        ))
    }
}

/// A pool of `workers` artwork workers at background priority. Only these
/// threads pass [`require_artwork_worker`].
pub(crate) fn artwork_pool(workers: usize) -> AppResult<rayon::ThreadPool> {
    if !(1..=4).contains(&workers) {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_ARTWORK_WORKER_COUNT_INVALID,
            "artwork worker count must be between one and four",
        ));
    }
    let (ready, results) = std::sync::mpsc::channel();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .thread_name(|index| format!("{ARTWORK_THREAD_PREFIX}{index}"))
        .start_handler(move |index| {
            ARTWORK_WORKER.with(|worker| worker.set(true));
            let result = scryer_application::background_worker_priority();
            match &result {
                Ok(()) => tracing::debug!(index, "artwork worker priority initialized"),
                Err(error) => tracing::error!(index, %error, "artwork worker priority failed"),
            }
            let _ = ready.send(result);
        })
        .build()
        .map_err(|error| AppError::Repository(format!("artwork pool creation failed: {error}")))?;
    for _ in 0..workers {
        results
            .recv()
            .map_err(|error| {
                AppError::Repository(format!("artwork worker startup failed: {error}"))
            })?
            .map_err(|error| {
                AppError::Repository(format!("artwork worker priority failed: {error}"))
            })?;
    }
    tracing::info!(workers, "dedicated artwork pool ready");
    Ok(pool)
}

#[derive(Clone)]
pub struct HttpTitleImageProcessor {
    outbound_http: OutboundHttpClient,
    max_source_bytes: usize,
    avif_enabled: bool,
    /// How many artwork workers the pool has, fixed when the processor is
    /// made.
    workers: usize,
    /// The one artwork pool, started with [`Self::workers`] on first use.
    encoding_pool: Arc<tokio::sync::OnceCell<rayon::ThreadPool>>,
}

impl HttpTitleImageProcessor {
    /// A processor whose pool has the host tier's artwork workers: one on
    /// a small host, four on a standard one.
    pub fn new() -> Self {
        Self::with_workers(true, host_tier().artwork_workers())
    }

    fn with_workers(avif_enabled: bool, workers: usize) -> Self {
        Self {
            outbound_http: OutboundHttpClient::new(
                no_redirect_reqwest_client(),
                RateLimitRegistry::new(),
            ),
            max_source_bytes: MAX_SOURCE_BYTES,
            avif_enabled,
            workers,
            encoding_pool: Arc::new(tokio::sync::OnceCell::new()),
        }
    }

    /// A processor with a two-worker pool.
    #[cfg(test)]
    pub fn new_for_tests(avif_enabled: bool) -> Self {
        Self::with_workers(avif_enabled, 2)
    }

    /// How many artwork workers the pool has.
    #[cfg(test)]
    pub(crate) fn workers(&self) -> usize {
        self.workers
    }

    pub(crate) async fn fetch_source(
        &self,
        source_url: &str,
    ) -> AppResult<(String, Vec<u8>, Option<String>, Option<String>)> {
        let source_url = normalize_title_image_source_url(source_url)?;
        let target =
            scryer_outbound_http::prepare_untrusted_public_http_target(&source_url, "title image")
                .await
                .map_err(|error| {
                    AppError::validation_refused(
                        crate::error_reasons::MEDIA_IMAGE_SOURCE_REJECTED,
                        error.to_string(),
                    )
                })?;
        let scope = title_image_scope(&source_url);
        let response = self
            .outbound_http
            .send(
                // Redirect hops would escape the DNS-pinned target client, so
                // this untrusted fetch must never auto-follow.
                RequestPolicy::safe_read(scope, "title_image_fetch")
                    .without_redirects()
                    .with_max_retries(2)
                    .with_backoff(
                        std::time::Duration::from_millis(500),
                        std::time::Duration::from_secs(10),
                    ),
                || target.client().get(target.url().clone()),
            )
            .await
            .map_err(|error| match error {
                OutboundHttpError::DispatchRejected => {
                    AppError::canceled("outbound dispatch is closed")
                }
                OutboundHttpError::RateLimited(rate_limited) => AppError::Repository(
                    match rate_limited.retry_after.filter(|delay| !delay.is_zero()) {
                        Some(delay) => format!(
                            "title image fetch was rate limited; retry after {}s",
                            delay.as_secs()
                        ),
                        None => "title image fetch was rate limited".to_string(),
                    },
                ),
                OutboundHttpError::Transport { source, .. } => {
                    AppError::Repository(format!("failed to fetch title image: {source}"))
                }
            })?;

        if response.status().is_redirection() {
            return Err(AppError::validation_refused(
                crate::error_reasons::MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN,
                "title image redirects are not allowed",
            ));
        }

        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "title image fetch failed with status {}",
                response.status()
            )));
        }

        if let Some(length) = response
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<usize>().ok())
            && length > self.max_source_bytes
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::MEDIA_TITLE_IMAGE_TOO_LARGE,
                format!(
                    "title image exceeds max size of {} bytes",
                    self.max_source_bytes
                ),
            ));
        }

        if let Some(content_type) = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            && !content_type.starts_with("image/")
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED,
                format!("unsupported title image content type: {content_type}"),
            ));
        }

        let etag = response
            .headers()
            .get(ETAG)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let last_modified = response
            .headers()
            .get(LAST_MODIFIED)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);

        let bytes = read_title_image_body(response, self.max_source_bytes).await?;

        Ok((source_url, bytes, etag, last_modified))
    }

    /// One processor for the whole process, so title artwork and poster
    /// overlays share the one artwork pool.
    pub fn shared() -> Self {
        static SHARED: std::sync::OnceLock<HttpTitleImageProcessor> = std::sync::OnceLock::new();
        SHARED.get_or_init(Self::new).clone()
    }

    /// Whether AVIF variants are built. When off, no variants are stored
    /// and the source is what gets served.
    pub fn avif_enabled(&self) -> bool {
        self.avif_enabled
    }

    /// The artwork pool, started with [`Self::workers`] the first time any
    /// clone of this processor asks for it.
    async fn pool(&self) -> AppResult<&rayon::ThreadPool> {
        let workers = self.workers;
        self.encoding_pool
            .get_or_try_init(|| async move {
                tokio::task::spawn_blocking(move || artwork_pool(workers))
                    .await
                    .map_err(|error| {
                        AppError::Repository(format!("artwork pool startup failed: {error}"))
                    })?
            })
            .await
    }

    /// Run CPU work on the artwork pool, starting the pool on first use. A
    /// panic fails only this job, and a job whose caller has gone is
    /// skipped.
    pub async fn run_on_artwork_pool<T, F>(&self, what: &'static str, work: F) -> AppResult<T>
    where
        T: Send + 'static,
        F: FnOnce() -> AppResult<T> + Send + 'static,
    {
        let pool = self.pool().await?;
        let (send, receive) = tokio::sync::oneshot::channel();
        pool.spawn(move || {
            if send.is_closed() {
                return;
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
                .unwrap_or_else(|_| Err(AppError::Repository(format!("{what} panicked"))));
            let _ = send.send(result);
        });
        receive
            .await
            .map_err(|error| AppError::Repository(format!("{what} was dropped: {error}")))?
    }

    fn process_bytes(
        &self,
        kind: TitleImageKind,
        source_url: &str,
        bytes: &[u8],
        source_etag: Option<String>,
        source_last_modified: Option<String>,
        variant_specs: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult> {
        let (source_format, (source_width, source_height), variants) = if self.avif_enabled {
            let (speed, quality) = avif_settings(kind);
            pixels::load_width_variants(
                bytes,
                source_pixel_limit(),
                progressive_rows(),
                &variant_specs,
                speed,
                quality,
            )?
        } else {
            let (source_format, picture) = pixels::load(bytes, source_pixel_limit())?;
            (
                source_format,
                (picture.width(), picture.height()),
                Vec::new(),
            )
        };

        Ok(TitleImageSourceResult {
            kind,
            requested_source_url: source_url.to_string(),
            source_url: source_url.to_string(),
            source_etag,
            source_last_modified,
            source_format: source_format.as_str().to_string(),
            source_width: source_width as i32,
            source_height: source_height as i32,
            variants,
        })
    }

    #[cfg(test)]
    pub fn process_bytes_for_tests(
        &self,
        kind: TitleImageKind,
        source_url: &str,
        bytes: &[u8],
        variant_specs: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult> {
        artwork_pool(2)?
            .install(|| self.process_bytes(kind, source_url, bytes, None, None, variant_specs))
    }
}

/// Reads a title image body, refusing it once it passes `max_source_bytes`
/// whether or not the server declared its length.
async fn read_title_image_body(
    response: reqwest::Response,
    max_source_bytes: usize,
) -> AppResult<Vec<u8>> {
    scryer_outbound_http::read_body_bounded(response, max_source_bytes)
        .await
        .map_err(|error| match error {
            scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
                AppError::validation_refused(
                    crate::error_reasons::MEDIA_TITLE_IMAGE_TOO_LARGE,
                    format!("title image exceeds max size of {max_source_bytes} bytes"),
                )
            }
            scryer_outbound_http::BoundedBodyError::Read(err) => {
                AppError::Repository(format!("failed to read title image bytes: {err}"))
            }
        })
}

fn title_image_scope(source_url: &str) -> String {
    match reqwest::Url::parse(source_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
    {
        Some(host) => format!("title_image:{host}"),
        None => "title_image:unknown".to_string(),
    }
}

impl Default for HttpTitleImageProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TitleImageProcessor for HttpTitleImageProcessor {
    async fn start_encoding_workers(&self) -> AppResult<()> {
        self.pool().await.map(|_| ())
    }

    async fn encode_cached_jpeg(&self, bytes: Vec<u8>, width: u32) -> AppResult<Vec<u8>> {
        self.run_on_artwork_pool("cached JPEG task", move || {
            pixels::encode_proxy_webp(&bytes, width, progressive_rows())
        })
        .await
    }

    async fn fetch_and_process_image(
        &self,
        kind: TitleImageKind,
        source_url: &str,
        variants: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult> {
        let requested_source_url = source_url.to_string();
        let (source_url, bytes, etag, last_modified) = self.fetch_source(source_url).await?;
        let this = self.clone();
        let mut result = self
            .run_on_artwork_pool("image encode task", move || {
                this.process_bytes(kind, &source_url, &bytes, etag, last_modified, variants)
            })
            .await?;
        result.requested_source_url = requested_source_url;
        Ok(result)
    }
}
/// rav1e speed and quality for one kind of title artwork.
pub(crate) fn avif_settings(kind: TitleImageKind) -> (u8, u8) {
    match kind {
        TitleImageKind::Poster => (AVIF_SPEED, AVIF_QUALITY),
        TitleImageKind::Fanart => (BACKGROUND_AVIF_SPEED, BACKGROUND_AVIF_QUALITY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::images::synthesize_local_title_image_url;
    use image::{DynamicImage, ImageEncoder, ImageFormat, RgbaImage};
    use scryer_image_processing::Rgba8;
    use scryer_image_processing::artwork::encode_avif;
    use std::borrow::Cow;
    use std::collections::HashMap;
    use std::io::Cursor;

    fn rgba8(image: &RgbaImage) -> Rgba8 {
        Rgba8::from_vec(image.width(), image.height(), image.as_raw().clone()).unwrap()
    }

    fn specs(widths: &[(&str, u32)]) -> Vec<TitleImageVariantSpec> {
        widths
            .iter()
            .map(|&(variant_key, width)| TitleImageVariantSpec {
                variant_key: variant_key.to_string(),
                width,
            })
            .collect()
    }

    #[tokio::test]
    async fn avif_nested_work_stays_on_background_pool_when_global_pool_is_busy() {
        // Nextest runs this test in its own process. A blocked, normal-priority global
        // worker detects accidental fallback anywhere in image -> ravif -> rav1e.
        rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build_global()
            .unwrap();
        let (release, wait) = std::sync::mpsc::channel();
        let (started, ready) = std::sync::mpsc::channel();
        rayon::spawn(move || {
            started.send(()).unwrap();
            let _ = wait.recv();
        });
        ready.recv().unwrap();
        let encode = tokio::task::spawn_blocking(|| {
            for workers in [2, 4] {
                let pool = artwork_pool(workers).unwrap();
                let names = pool.broadcast(|_| {
                    // Reapplying and reading back QoS is checked on macOS by this helper.
                    scryer_application::background_worker_priority().unwrap();
                    std::thread::current().name().unwrap().to_string()
                });
                assert_eq!(names.len(), workers);
                assert!(
                    names
                        .iter()
                        .all(|name| name.starts_with(ARTWORK_THREAD_PREFIX))
                );
                pool.install(|| {
                    for alpha in [255, 96] {
                        let mut pixels = RgbaImage::new(64, 96);
                        for (x, y, pixel) in pixels.enumerate_pixels_mut() {
                            *pixel = image::Rgba([x as u8, y as u8, 180, alpha]);
                        }
                        let bytes =
                            encode_avif(rgba8(&pixels).view(), AVIF_SPEED, AVIF_QUALITY).unwrap();
                        assert!(!bytes.is_empty());
                        assert_eq!(image::guess_format(&bytes).unwrap(), ImageFormat::Avif);
                        // ravif's color/alpha join and all nested parallel operations
                        // share this pool's fixed total worker budget.
                        assert_eq!(rayon::current_num_threads(), workers);
                    }
                });
            }
        });
        // Only a deadlock bound: low-priority AVIF encoding on a loaded runner
        // can take tens of seconds.
        let outcome = tokio::time::timeout(std::time::Duration::from_mins(2), encode).await;
        let _ = release.send(());
        outcome
            .expect("AVIF must finish without the global pool")
            .unwrap();
    }

    #[tokio::test]
    async fn cached_jpeg_becomes_webp_and_bounds_dimensions_without_upscaling() {
        let processor = HttpTitleImageProcessor::new_for_tests(true);
        for (w, h, target, expected) in [
            (600, 900, 300, (300, 450)),
            (300, 450, 300, (300, 450)),
            (40, 60, 300, (40, 60)),
            (1600, 900, 1280, (1280, 720)),
        ] {
            let rgb = image::RgbImage::from_pixel(w, h, image::Rgb([45, 89, 120]));
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
                .write_image(rgb.as_raw(), w, h, image::ExtendedColorType::Rgb8)
                .unwrap();
            let encoded = processor.encode_cached_jpeg(jpeg, target).await.unwrap();
            assert_eq!(image::guess_format(&encoded).unwrap(), ImageFormat::WebP);
            let decoded = image::load_from_memory(&encoded).unwrap();
            assert_eq!((decoded.width(), decoded.height()), expected);
        }
        assert!(
            processor
                .encode_cached_jpeg(b"not a JPEG".to_vec(), 300)
                .await
                .is_err()
        );
        assert_eq!((AVIF_SPEED, AVIF_QUALITY), (4, 85));
        assert_eq!(MASTER_AVIF_SPEED, 6);
        assert_eq!((BACKGROUND_AVIF_SPEED, BACKGROUND_AVIF_QUALITY), (7, 80));
        assert_eq!(pixels::PROXY_WEBP_QUALITY, 70.0);
        assert_eq!(
            pixels::PROXY_WEBP_CHROMA,
            scryer_image_processing::codec::webp::WebpChroma::Sharp
        );
    }

    /// A production processor's pool has the host tier's workers, and every
    /// clone shares the one pool, which starts once.
    #[tokio::test]
    async fn the_pool_has_the_tier_workers_and_starts_once_for_every_clone() {
        let processor = HttpTitleImageProcessor::new();
        assert_eq!(processor.workers(), host_tier().artwork_workers());
        let clone = processor.clone();
        processor.start_encoding_workers().await.unwrap();
        processor.start_encoding_workers().await.unwrap();
        let first = processor.pool().await.unwrap();
        let second = clone.pool().await.unwrap();
        assert!(std::ptr::eq(first, second));
        assert_eq!(first.current_num_threads(), processor.workers());
        let threads = clone
            .run_on_artwork_pool("thread count", || Ok(rayon::current_num_threads()))
            .await
            .unwrap();
        assert_eq!(threads, processor.workers());
    }

    /// Title artwork variants encode on the artwork pool and are refused
    /// anywhere else.
    #[tokio::test]
    async fn title_artwork_variants_are_refused_off_the_artwork_pool() {
        let processor = HttpTitleImageProcessor::new_for_tests(true);
        let bytes = encode_test_image(ImageFormat::Png);
        let specs = || {
            vec![TitleImageVariantSpec {
                variant_key: "w70".to_string(),
                width: 70,
            }]
        };
        let url = "https://example.com/poster.png";
        let off_pool =
            processor.process_bytes(TitleImageKind::Poster, url, &bytes, None, None, specs());
        assert!(off_pool.is_err());
        let this = processor.clone();
        let on_pool = processor
            .run_on_artwork_pool("variants", move || {
                this.process_bytes(TitleImageKind::Poster, url, &bytes, None, None, specs())
            })
            .await
            .unwrap();
        assert_eq!(on_pool.variants.len(), 1);
    }

    fn test_image() -> RgbaImage {
        let mut image = RgbaImage::new(800, 1200);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            let red = (x % 255) as u8;
            let green = (y % 255) as u8;
            *pixel = image::Rgba([red, green, 180, 255]);
        }
        image
    }

    fn encode_test_image(format: ImageFormat) -> Vec<u8> {
        let dynamic = DynamicImage::ImageRgba8(test_image());
        let mut bytes = Vec::new();
        dynamic
            .write_to(&mut Cursor::new(&mut bytes), format)
            .expect("test image should encode");
        bytes
    }

    #[test]
    fn no_resize_variant_encodes_the_source_unchanged() {
        artwork_pool(2).expect("artwork pool").install(|| {
            let source = rgba8(&RgbaImage::from_pixel(
                64,
                96,
                image::Rgba([12, 34, 56, 255]),
            ));
            let direct =
                encode_avif(source.view(), AVIF_SPEED, AVIF_QUALITY).expect("direct encode");

            // Target wider than the source: no upscaling, and the encoded
            // bytes must be exactly what encoding the shared source gives.
            // Equal width takes the same no-resize path.
            let variants = pixels::build_width_variants(
                Cow::Borrowed(&source),
                &specs(&[("w128", 128), ("w64", 64)]),
                AVIF_SPEED,
                AVIF_QUALITY,
            )
            .expect("variant encode");
            assert_eq!((variants[0].width, variants[0].height), (64, 96));
            assert_eq!(variants[0].bytes, direct);
            assert_eq!(
                variants[0].digest,
                super::super::title_image_blob_digest(&direct)
            );
            assert_eq!(variants[1].bytes, direct);
        });
    }

    #[test]
    fn resize_variant_still_downscales_to_the_target_width() {
        artwork_pool(2).expect("artwork pool").install(|| {
            let source = rgba8(&RgbaImage::from_pixel(
                64,
                96,
                image::Rgba([12, 34, 56, 255]),
            ));
            let variant = pixels::build_width_variants(
                Cow::Borrowed(&source),
                &specs(&[("w32", 32)]),
                AVIF_SPEED,
                AVIF_QUALITY,
            )
            .expect("variant encode")
            .remove(0);
            assert_eq!((variant.width, variant.height), (32, 48));
            assert_ne!(
                variant.bytes,
                encode_avif(source.view(), AVIF_SPEED, AVIF_QUALITY).expect("direct encode")
            );
        });
    }

    #[test]
    fn synthesize_local_url_honors_base_path() {
        assert_eq!(
            synthesize_local_title_image_url(
                "/scryer",
                "title-1",
                TitleImageKind::Poster,
                "w500",
                "abcdef0123456789"
            ),
            "/scryer/images/titles/title-1/poster/w500?v=abcdef0123456789"
        );
    }

    #[test]
    fn avif_pipeline_generates_expected_variants() {
        let processor = HttpTitleImageProcessor::new_for_tests(true);
        let bytes = encode_test_image(ImageFormat::Png);
        let processed = processor
            .process_bytes_for_tests(
                TitleImageKind::Poster,
                "https://example.com/poster.png",
                &bytes,
                vec![
                    TitleImageVariantSpec {
                        variant_key: "w250".to_string(),
                        width: 250,
                    },
                    TitleImageVariantSpec {
                        variant_key: "w70".to_string(),
                        width: 70,
                    },
                ],
            )
            .expect("processing should succeed");

        assert_eq!(processed.source_format, "png");
        assert_eq!(processed.source_width, 800);
        assert_eq!(processed.source_height, 1200);

        let widths = processed
            .variants
            .iter()
            .map(|variant| (variant.variant_key.clone(), (variant.width, variant.height)))
            .collect::<HashMap<_, _>>();
        assert_eq!(widths.get("w250"), Some(&(250, 375)));
        assert_eq!(widths.get("w70"), Some(&(70, 105)));
        assert!(
            processed
                .variants
                .iter()
                .all(|variant| variant.digest.starts_with("blake3:"))
        );
    }

    #[test]
    fn fanart_avif_pipeline_generates_w1280_variant_without_upscaling() {
        let processor = HttpTitleImageProcessor::new_for_tests(true);
        let bytes = encode_test_image(ImageFormat::Png);

        let processed = processor
            .process_bytes_for_tests(
                TitleImageKind::Fanart,
                "https://example.com/fanart.png",
                &bytes,
                vec![TitleImageVariantSpec {
                    variant_key: "w1280".to_string(),
                    width: 1280,
                }],
            )
            .expect("processing should succeed");

        assert_eq!(processed.source_format, "png");

        let widths = processed
            .variants
            .iter()
            .map(|variant| (variant.variant_key.clone(), (variant.width, variant.height)))
            .collect::<HashMap<_, _>>();
        assert_eq!(widths.get("w1280"), Some(&(800, 1200)));
    }

    #[test]
    fn backgrounds_encode_at_background_settings_and_posters_at_poster_settings() {
        let processor = HttpTitleImageProcessor::new_for_tests(true);
        let source = RgbaImage::from_fn(64, 96, |x, y| {
            image::Rgba([(x * 4) as u8, (y * 2) as u8, 90, 255])
        });
        let mut png = Vec::new();
        DynamicImage::ImageRgba8(source.clone())
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .expect("png");
        let spec = || {
            vec![TitleImageVariantSpec {
                variant_key: "w128".to_string(),
                width: 128,
            }]
        };
        let (background, poster) = artwork_pool(2).expect("artwork pool").install(|| {
            (
                encode_avif(
                    rgba8(&source).view(),
                    BACKGROUND_AVIF_SPEED,
                    BACKGROUND_AVIF_QUALITY,
                )
                .expect("background encode"),
                encode_avif(rgba8(&source).view(), AVIF_SPEED, AVIF_QUALITY)
                    .expect("poster encode"),
            )
        });
        assert_ne!(background, poster);
        let fanart = processor
            .process_bytes_for_tests(
                TitleImageKind::Fanart,
                "https://example.com/background.png",
                &png,
                spec(),
            )
            .expect("fanart");
        assert_eq!(fanart.variants[0].bytes, background);
        let poster_result = processor
            .process_bytes_for_tests(
                TitleImageKind::Poster,
                "https://example.com/poster.png",
                &png,
                spec(),
            )
            .expect("poster");
        assert_eq!(poster_result.variants[0].bytes, poster);
    }

    #[test]
    fn no_variants_are_stored_when_avif_disabled() {
        let processor = HttpTitleImageProcessor::new_for_tests(false);
        let bytes = encode_test_image(ImageFormat::Jpeg);
        let processed = processor
            .process_bytes_for_tests(
                TitleImageKind::Poster,
                "https://example.com/poster.jpg",
                &bytes,
                vec![TitleImageVariantSpec {
                    variant_key: "w250".to_string(),
                    width: 250,
                }],
            )
            .expect("processing should succeed");

        assert_eq!(processed.source_format, "jpeg");
        assert!(processed.variants.is_empty());
    }

    #[test]
    fn poster_variants_do_not_upscale_small_images() {
        let processor = HttpTitleImageProcessor::new_for_tests(true);
        let mut image = RgbaImage::new(120, 180);
        for pixel in image.pixels_mut() {
            *pixel = image::Rgba([32, 96, 160, 255]);
        }
        let bytes = {
            let dynamic = DynamicImage::ImageRgba8(image);
            let mut bytes = Vec::new();
            dynamic
                .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
                .expect("test image should encode");
            bytes
        };

        let processed = processor
            .process_bytes_for_tests(
                TitleImageKind::Poster,
                "https://example.com/poster-small.png",
                &bytes,
                vec![
                    TitleImageVariantSpec {
                        variant_key: "w250".to_string(),
                        width: 250,
                    },
                    TitleImageVariantSpec {
                        variant_key: "w70".to_string(),
                        width: 70,
                    },
                ],
            )
            .expect("processing should succeed");

        let widths = processed
            .variants
            .iter()
            .map(|variant| (variant.variant_key.clone(), (variant.width, variant.height)))
            .collect::<HashMap<_, _>>();
        assert_eq!(widths.get("w250"), Some(&(120, 180)));
        assert_eq!(widths.get("w70"), Some(&(70, 105)));
    }

    #[test]
    fn normalize_title_image_source_url_expands_relative_tvdb_paths() {
        assert_eq!(
            normalize_title_image_source_url(
                "/banners/movies/147325/backgrounds//5vyMUvxy6W0xU9Unnh5M7WXkh4l.jpg"
            )
            .expect("relative TVDB path should normalize"),
            "https://artworks.thetvdb.com/banners/movies/147325/backgrounds/5vyMUvxy6W0xU9Unnh5M7WXkh4l.jpg"
        );
    }

    #[test]
    fn normalize_title_image_source_url_collapses_duplicate_path_separators() {
        assert_eq!(
            normalize_title_image_source_url(
                "https://artworks.thetvdb.com/banners/posters//example.jpg"
            )
            .expect("absolute TVDB URL should normalize"),
            "https://artworks.thetvdb.com/banners/posters/example.jpg"
        );
    }

    #[tokio::test]
    async fn title_image_untrusted_fetch_blocks_local_and_private_addresses() {
        for raw in [
            "http://127.0.0.1/poster.jpg",
            "http://10.0.0.5/poster.jpg",
            "http://172.16.0.5/poster.jpg",
            "http://192.168.1.5/poster.jpg",
            "http://169.254.1.1/poster.jpg",
            "http://224.0.0.1/poster.jpg",
            "http://[::1]/poster.jpg",
            "http://[fd00::1]/poster.jpg",
            "http://[fe80::1]/poster.jpg",
            "http://[ff02::1]/poster.jpg",
        ] {
            assert!(
                scryer_outbound_http::prepare_untrusted_public_http_target(raw, "title image")
                    .await
                    .is_err(),
                "{raw} should be blocked"
            );
        }
    }

    #[tokio::test]
    async fn title_image_untrusted_fetch_allows_public_addresses() {
        scryer_outbound_http::prepare_untrusted_public_http_target(
            "http://93.184.216.34/poster.jpg",
            "title image",
        )
        .await
        .expect("literal public IP should be allowed");
    }

    /// Serves one canned HTTP reply on a local port and returns its URL.
    async fn serve_once(reply: Vec<u8>) -> String {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind fixture listener");
        let address = listener.local_addr().expect("listener address");
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept fixture request");
            let mut seen = Vec::new();
            let mut buffer = [0_u8; 1024];
            while !seen
                .array_windows::<4>()
                .any(|window| window == b"\r\n\r\n")
            {
                let read = stream
                    .read(&mut buffer)
                    .await
                    .expect("read fixture request");
                if read == 0 {
                    return;
                }
                seen.extend_from_slice(&buffer[..read]);
            }
            let _ = stream.write_all(&reply).await;
            let _ = stream.shutdown().await;
        });
        format!("http://{address}/image")
    }

    fn chunked_reply(chunks: &[&[u8]]) -> Vec<u8> {
        let mut reply = b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_vec();
        for chunk in chunks {
            reply.extend_from_slice(format!("{:x}\r\n", chunk.len()).as_bytes());
            reply.extend_from_slice(chunk);
            reply.extend_from_slice(b"\r\n");
        }
        reply.extend_from_slice(b"0\r\n\r\n");
        reply
    }

    async fn read_fixture_body(reply: Vec<u8>, limit: usize) -> AppResult<Vec<u8>> {
        let url = serve_once(reply).await;
        scryer_outbound_http::install_default_rustls_provider();
        let response = reqwest::Client::new()
            .get(url)
            .send()
            .await
            .expect("fixture response");
        tokio::time::timeout(
            std::time::Duration::from_mins(1),
            read_title_image_body(response, limit),
        )
        .await
        .expect("body read should finish")
    }

    #[tokio::test]
    async fn title_image_body_without_a_length_is_refused_once_it_passes_the_limit() {
        let chunk = [7_u8; 16];
        let refused = read_fixture_body(chunked_reply(&[&chunk, &chunk, &chunk]), 40)
            .await
            .expect_err("a body past the limit is refused");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::MEDIA_TITLE_IMAGE_TOO_LARGE)
        );

        let read = read_fixture_body(chunked_reply(&[&chunk, &chunk]), 32)
            .await
            .expect("a body exactly at the limit is read");
        assert_eq!(read, [7_u8; 32]);
    }

    #[tokio::test]
    async fn title_image_body_declaring_a_length_past_the_limit_is_refused() {
        let mut reply =
            b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 64\r\nConnection: close\r\n\r\n"
                .to_vec();
        reply.extend_from_slice(&[9_u8; 64]);
        let refused = read_fixture_body(reply, 63)
            .await
            .expect_err("a declared length past the limit is refused");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::MEDIA_TITLE_IMAGE_TOO_LARGE)
        );
    }

    #[test]
    fn cached_progressive_jpeg_sampled_finer_across_than_its_first_component_is_refused() {
        // The guard reads only up to the frame header: SOI, then a
        // progressive 7x9 frame sampled 1x1, 3x1, 1x1. The image crate's
        // tests cover the layouts themselves.
        let refused = [
            0xFF, 0xD8, 0xFF, 0xC2, 0x00, 0x11, 0x08, 0x00, 0x09, 0x00, 0x07, 0x03, 0x01, 0x11,
            0x00, 0x02, 0x31, 0x00, 0x03, 0x11, 0x00,
        ];
        let error = pixels::proxy_picture(&refused, 7, ProgressiveRows::Banded)
            .expect_err("finer chroma is refused");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED)
        );
        let error = pixels::load(&refused, MAX_SOURCE_PIXELS).expect_err("finer chroma is refused");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED)
        );
    }

    /// A real JPEG whose frame header is rewritten to claim other dimensions.
    fn jpeg_claiming(width: u16, height: u16) -> Vec<u8> {
        let rgb = image::RgbImage::from_pixel(8, 8, image::Rgb([45, 89, 120]));
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
            .write_image(rgb.as_raw(), 8, 8, image::ExtendedColorType::Rgb8)
            .unwrap();
        let sof = jpeg
            .windows(2)
            .position(|marker| marker == [0xFF, 0xC0])
            .expect("baseline JPEG has a frame header");
        jpeg[sof + 5..sof + 7].copy_from_slice(&height.to_be_bytes());
        jpeg[sof + 7..sof + 9].copy_from_slice(&width.to_be_bytes());
        jpeg
    }

    #[test]
    fn artwork_past_the_pixel_limit_is_refused_before_it_is_decoded() {
        let oversized = jpeg_claiming(20_000, 20_000);
        assert_eq!(
            image::ImageReader::with_format(Cursor::new(&oversized), ImageFormat::Jpeg)
                .into_dimensions()
                .expect("header parses"),
            (20_000, 20_000)
        );
        let processor = HttpTitleImageProcessor::new_for_tests(false);
        let refused = processor
            .process_bytes_for_tests(
                TitleImageKind::Fanart,
                "https://example.com/fanart.jpg",
                &oversized,
                Vec::new(),
            )
            .expect_err("oversized artwork is refused");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
        );
        assert_eq!(
            refused.refusal_facts(),
            [
                scryer_application::RefusalFact::new("maxPixels", source_pixel_limit().to_string()),
                scryer_application::RefusalFact::new("pixels", "400000000".to_string()),
            ]
        );

        // Exactly the limit passes the check; one more row is refused on its
        // header.
        let check = |width, height, max_pixels| {
            pixels::load(&jpeg_claiming(width, height), max_pixels).map(|_| ())
        };
        let too_large = |result: AppResult<()>| {
            result.is_err_and(|error| {
                error.validation_reason()
                    == Some(crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
            })
        };
        assert!(!too_large(check(100, 100, 10_000)));
        assert!(too_large(check(100, 101, 10_000)));
        assert!(too_large(check(10_000, 10_001, MAX_SOURCE_PIXELS)));
        // A lower, memory-scaled limit refuses what the ceiling allows.
        let refused = check(5_000, 5_000, MIN_SOURCE_PIXELS).expect_err("25 MP over a 16 MP limit");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
        );
        assert_eq!(
            refused.refusal_facts(),
            [
                scryer_application::RefusalFact::new("maxPixels", "16000000".to_string()),
                scryer_application::RefusalFact::new("pixels", "25000000".to_string()),
            ]
        );
        // Under that limit the header passes the check.
        assert!(!too_large(check(4_000, 4_000, MIN_SOURCE_PIXELS)));
        // A JPEG whose data runs out before a frame header is cut short,
        // never a size refusal; bytes that are no image at all are not
        // detected.
        let unparsable = pixels::load(b"\xFF\xD8\xFFnot a frame header", MAX_SOURCE_PIXELS)
            .expect_err("no frame header");
        assert_eq!(
            unparsable.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_TRUNCATED)
        );
        let not_an_image =
            pixels::load(b"not an image", MAX_SOURCE_PIXELS).expect_err("not an image");
        assert_eq!(
            not_an_image.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_FORMAT_DETECTION_FAILED)
        );
    }

    #[test]
    fn small_hosts_decode_progressive_rows_in_bands() {
        assert_eq!(
            progressive_rows_for(HostTier::Small),
            ProgressiveRows::Banded
        );
        assert_eq!(
            progressive_rows_for(HostTier::Standard),
            ProgressiveRows::WholePlanes
        );
        assert_eq!(progressive_rows(), progressive_rows_for(host_tier()));
    }

    #[test]
    fn the_pixel_limit_follows_memory_between_its_floor_and_ceiling() {
        const GIB: u64 = 1 << 30;
        // Unknown memory keeps the ceiling; no figure ever raises it.
        assert_eq!(source_pixel_limit_for_memory(None), MAX_SOURCE_PIXELS);
        for memory in [64 * GIB, 1 << 50, u64::MAX] {
            assert_eq!(
                source_pixel_limit_for_memory(Some(memory)),
                MAX_SOURCE_PIXELS
            );
        }
        // A tiny figure stops at the floor.
        for memory in [0, 1, 256 << 20, 2 * GIB, 4 * GIB] {
            assert_eq!(
                source_pixel_limit_for_memory(Some(memory)),
                MIN_SOURCE_PIXELS
            );
        }
        // In between it scales: a sixteenth of 8 GiB at 20 bytes a pixel.
        assert_eq!(source_pixel_limit_for_memory(Some(8 * GIB)), 26_843_545);
        assert!(source_pixel_limit() <= MAX_SOURCE_PIXELS);
        assert!(source_pixel_limit() >= MIN_SOURCE_PIXELS);
    }

    #[test]
    fn the_decoder_limit_refuses_before_allocating_and_passes_what_fits() {
        let bytes = encode_test_image(ImageFormat::Png);
        // 800x1200 needs more than a 1,000-pixel allowance; the decoder
        // refuses it before reserving the output buffer.
        let refused = match pixels::load(&bytes, 1_000) {
            Ok(_) => panic!("the decoder limit holds"),
            Err(refused) => refused,
        };
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
        );
        assert_eq!(
            refused.refusal_facts(),
            [
                scryer_application::RefusalFact::new("maxPixels", "1000".to_string()),
                scryer_application::RefusalFact::new("pixels", "960000".to_string()),
            ]
        );
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
            let (_, decoded) = pixels::load(&encode_test_image(format), MIN_SOURCE_PIXELS)
                .unwrap_or_else(|_| panic!("{format:?} under the floor decodes"));
            assert_eq!((decoded.width(), decoded.height()), (800, 1200));
        }
    }

    #[test]
    fn pipeline_decodes_supported_formats() {
        let processor = HttpTitleImageProcessor::new_for_tests(false);
        let avif = artwork_pool(2)
            .unwrap()
            .install(|| encode_avif(rgba8(&test_image()).view(), 10, 60))
            .unwrap();
        for (format, bytes) in [
            ("png", encode_test_image(ImageFormat::Png)),
            ("jpeg", encode_test_image(ImageFormat::Jpeg)),
            ("webp", encode_test_image(ImageFormat::WebP)),
            ("avif", avif),
        ] {
            let processed = processor
                .process_bytes_for_tests(
                    TitleImageKind::Poster,
                    "https://example.com/poster",
                    &bytes,
                    Vec::new(),
                )
                .expect("supported image should decode");
            assert_eq!(processed.source_format, format);
            assert_eq!(processed.source_width, 800);
            assert_eq!(processed.source_height, 1200);
        }
    }
}
