use std::io::Cursor;
use std::sync::Arc;

use super::codec;
use super::{normalize_title_image_source_url, title_image_blob_digest};
use async_trait::async_trait;
use fast_image_resize as fir;
use image::codecs::avif::AvifEncoder;
use image::{DynamicImage, ImageBuffer, ImageEncoder, ImageFormat, Rgba, RgbaImage};
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, ETAG, LAST_MODIFIED};
use scryer_application::{
    AppError, AppResult, TitleImageKind, TitleImageProcessor, TitleImageSourceResult,
    TitleImageVariantRecord, TitleImageVariantSpec,
};
use scryer_outbound_http::{
    OutboundHttpClient, OutboundHttpError, RateLimitRegistry, RequestPolicy,
    no_redirect_reqwest_client,
};

const MAX_SOURCE_BYTES: usize = 20 * 1024 * 1024;
/// Most pixels source artwork may have on any host. Provider artwork tops out
/// around 3840x2160; this leaves an order of magnitude more.
const MAX_SOURCE_PIXELS: u64 = 100_000_000;
/// Fewest pixels the memory-scaled limit goes down to: about 64 MiB of RGBA,
/// still twice the largest provider artwork.
const MIN_SOURCE_PIXELS: u64 = 16_000_000;
/// Bytes per source pixel one image holds at its peak: its RGBA copy (4) and
/// the premultiplied linear-light copy the resize reads (16).
const PEAK_BYTES_PER_SOURCE_PIXEL: u64 = 20;
/// One image may use this fraction of the memory available to Scryer, so the
/// four artwork workers together stay within a quarter of it.
const MEMORY_DIVISOR_PER_IMAGE: u64 = 16;
/// The largest decoded sample an accepted format produces: 16-bit RGBA PNG.
const MAX_DECODED_BYTES_PER_PIXEL: u64 = 8;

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
fn source_pixel_limit() -> u64 {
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
/// Posters that are served: title posters, their width copies and the
/// overlay copies the UI serves and media servers receive. Their size
/// matters, so they take the slower, smaller encode.
const AVIF_SPEED: u8 = 4;
/// Overlay masters: encoded once, decoded for every render and never
/// served, so they take the faster encode.
const MASTER_AVIF_SPEED: u8 = 6;
const AVIF_QUALITY: u8 = 85;
/// Backgrounds are large and shown behind other content, so they encode
/// faster and smaller than posters. Only new encodes use this: a stored
/// variant is re-encoded only when its source changes or it is missing.
const BACKGROUND_AVIF_SPEED: u8 = 7;
const BACKGROUND_AVIF_QUALITY: u8 = 80;
const PROXY_AVIF_SPEED: u8 = 10;
const PROXY_AVIF_QUALITY: u8 = 60;
/// Thread name prefix of the artwork workers; short enough that the index
/// survives the 15-byte thread name limit some platforms impose.
pub(crate) const ARTWORK_THREAD_PREFIX: &str = "scry-aw-";

pub(crate) fn artwork_pool(workers: usize) -> AppResult<rayon::ThreadPool> {
    if !(1..=4).contains(&workers) {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_ARTWORK_WORKER_COUNT_INVALID,
            "artwork worker count must be between one and four",
        ));
    }
    // Never more threads than the host has cores.
    let workers = workers.min(std::thread::available_parallelism().map_or(1, |n| n.get()));
    let (ready, results) = std::sync::mpsc::channel();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .thread_name(|index| format!("{ARTWORK_THREAD_PREFIX}{index}"))
        .start_handler(move |index| {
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
    encoding_pool: Arc<tokio::sync::RwLock<Option<Arc<rayon::ThreadPool>>>>,
}

impl HttpTitleImageProcessor {
    pub fn new() -> Self {
        Self {
            outbound_http: OutboundHttpClient::new(
                no_redirect_reqwest_client(),
                RateLimitRegistry::new(),
            ),
            max_source_bytes: MAX_SOURCE_BYTES,
            avif_enabled: true,
            encoding_pool: Arc::new(tokio::sync::RwLock::new(None)),
        }
    }

    #[cfg(test)]
    pub fn new_for_tests(avif_enabled: bool) -> Self {
        Self {
            outbound_http: OutboundHttpClient::new(
                no_redirect_reqwest_client(),
                RateLimitRegistry::new(),
            ),
            max_source_bytes: MAX_SOURCE_BYTES,
            avif_enabled,
            encoding_pool: Arc::new(tokio::sync::RwLock::new(None)),
        }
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

    /// Run CPU work on the artwork pool, starting it with two workers if
    /// title artwork has not configured it yet. A panic fails only this job.
    pub async fn run_on_artwork_pool<T, F>(&self, what: &'static str, work: F) -> AppResult<T>
    where
        T: Send + 'static,
        F: FnOnce() -> AppResult<T> + Send + 'static,
    {
        let existing = self.encoding_pool.read().await.clone();
        let pool = match existing {
            Some(pool) => pool,
            None => {
                let mut slot = self.encoding_pool.write().await;
                match slot.clone() {
                    Some(pool) => pool,
                    None => {
                        let pool = tokio::task::spawn_blocking(|| artwork_pool(2))
                            .await
                            .map_err(|error| {
                                AppError::Repository(format!(
                                    "artwork pool startup failed: {error}"
                                ))
                            })??;
                        let pool = Arc::new(pool);
                        *slot = Some(pool.clone());
                        pool
                    }
                }
            }
        };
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
        let (source_format, rgba) = decode_artwork_with_format(bytes)?;
        let (source_width, source_height) = rgba.dimensions();

        let variants = if self.avif_enabled {
            build_requested_variants(&rgba, kind, &variant_specs)?
        } else {
            Vec::new()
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

/// Decode artwork the way the poster pipeline does: detected format, the
/// pixel limit checked before and during decoding, EXIF orientation
/// applied, as RGBA.
pub(crate) fn decode_artwork(bytes: &[u8]) -> AppResult<RgbaImage> {
    decode_artwork_with_format(bytes).map(|(_, rgba)| rgba)
}

fn decode_artwork_with_format(bytes: &[u8]) -> AppResult<(SupportedImageFormat, RgbaImage)> {
    let guessed_format = image::guess_format(bytes).map_err(|err| {
        AppError::validation_refused(
            crate::error_reasons::MEDIA_IMAGE_FORMAT_DETECTION_FAILED,
            format!("failed to detect image format: {err}"),
        )
    })?;
    let source_format =
        SupportedImageFormat::from_image_format(guessed_format).ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::MEDIA_IMAGE_FORMAT_UNSUPPORTED,
                "unsupported image format".to_string(),
            )
        })?;
    if guessed_format == ImageFormat::Jpeg {
        super::jpeg_sampling::refuse_unsupported_jpeg_sampling(bytes)?;
    }
    let max_pixels = source_pixel_limit();
    let decoded = match source_format {
        // rav1d and libwebp check the declared size before decoding.
        SupportedImageFormat::Avif => {
            DynamicImage::ImageRgba8(decode_avif_rgba(bytes, max_pixels)?)
        }
        SupportedImageFormat::Webp => {
            DynamicImage::ImageRgba8(decode_webp_rgba(bytes, max_pixels)?)
        }
        SupportedImageFormat::Jpeg | SupportedImageFormat::Png => {
            refuse_oversized_dimensions(bytes, guessed_format, max_pixels)?;
            decode_source_image(bytes, guessed_format, max_pixels)?
        }
    };
    // Converting by value frees the decoded buffer as soon as the RGBA
    // copy exists, and costs nothing when the decode is RGBA already.
    let rgba = apply_orientation(decoded, read_exif_orientation(bytes).unwrap_or(1)).into_rgba8();
    if rgba.width() == 0 || rgba.height() == 0 {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_EMPTY,
            "image dimensions must be non-zero".to_string(),
        ));
    }
    Ok((source_format, rgba))
}

/// Artwork decoded as premultiplied RGBA, the layout a tiny-skia canvas
/// holds, in a buffer the caller can draw on without copying it.
pub(crate) struct PremultipliedArtwork {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
    /// False when every pixel is opaque: the bytes are then straight RGBA
    /// as well.
    pub(crate) has_alpha: bool,
}

/// [`decode_artwork`] into premultiplied RGBA. An AVIF without an EXIF
/// rotation, which is what a poster master is, goes from rav1d's planes
/// straight into the buffer; anything else is decoded as [`decode_artwork`]
/// does and multiplied in place.
pub(crate) fn decode_artwork_premultiplied(bytes: &[u8]) -> AppResult<PremultipliedArtwork> {
    let plain_avif = matches!(image::guess_format(bytes), Ok(ImageFormat::Avif))
        && read_exif_orientation(bytes).is_none_or(|orientation| orientation == 1);
    if plain_avif {
        let picture = codec::decode_avif(bytes, source_pixel_limit())?;
        if picture.width() == 0 || picture.height() == 0 {
            return Err(AppError::validation_refused(
                crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_EMPTY,
                "image dimensions must be non-zero".to_string(),
            ));
        }
        let mut rgba = vec![0; picture.rgba_len()];
        picture.write_rgba(&mut rgba, codec::AlphaOutput::Premultiplied)?;
        let has_alpha = picture.has_alpha() && !is_opaque(&rgba);
        return Ok(PremultipliedArtwork {
            width: picture.width(),
            height: picture.height(),
            rgba,
            has_alpha,
        });
    }
    let image = decode_artwork(bytes)?;
    let (width, height) = image.dimensions();
    let mut rgba = image.into_raw();
    let has_alpha = !is_opaque(&rgba);
    if has_alpha {
        codec::premultiply(&mut rgba);
    }
    Ok(PremultipliedArtwork {
        width,
        height,
        rgba,
        has_alpha,
    })
}

/// True when every RGBA pixel has full alpha.
pub(crate) fn is_opaque(rgba: &[u8]) -> bool {
    rgba.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255)
}

/// An AVIF through rav1d, as straight-alpha RGBA.
fn decode_avif_rgba(bytes: &[u8], max_pixels: u64) -> AppResult<RgbaImage> {
    let picture = codec::decode_avif(bytes, max_pixels)?;
    let mut rgba = vec![0; picture.rgba_len()];
    picture.write_rgba(&mut rgba, codec::AlphaOutput::Straight)?;
    RgbaImage::from_raw(picture.width(), picture.height(), rgba)
        .ok_or_else(|| AppError::Repository("decoded AVIF has the wrong size".into()))
}

/// A WebP through libwebp, as straight-alpha RGBA.
fn decode_webp_rgba(bytes: &[u8], max_pixels: u64) -> AppResult<RgbaImage> {
    let mut rgba = Vec::new();
    let (width, height) = codec::decode_webp_into(bytes, max_pixels, &mut rgba)?;
    RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| AppError::Repository("decoded WebP has the wrong size".into()))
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

/// Refuses artwork whose header declares more than `max_pixels` before any
/// pixel buffer is allocated. A header the reader cannot parse is left to
/// [`decode_source_image`], whose decoder limit still bounds it.
fn refuse_oversized_dimensions(
    bytes: &[u8],
    format: ImageFormat,
    max_pixels: u64,
) -> AppResult<()> {
    let Ok((width, height)) =
        image::ImageReader::with_format(Cursor::new(bytes), format).into_dimensions()
    else {
        return Ok(());
    };
    let pixels = u64::from(width) * u64::from(height);
    if pixels > max_pixels {
        return Err(oversized_image(
            format!(
                "image is {width}x{height}, more than the {max_pixels} pixels artwork may have"
            ),
            max_pixels,
            Some(pixels),
        ));
    }
    Ok(())
}

/// Decodes source artwork with the decoder's own allocation limit set to what
/// `max_pixels` of the widest accepted sample needs, so a header the
/// dimension check could not read is still refused before its pixels are
/// allocated.
fn decode_source_image(
    bytes: &[u8],
    format: ImageFormat,
    max_pixels: u64,
) -> AppResult<DynamicImage> {
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(max_pixels.saturating_mul(MAX_DECODED_BYTES_PER_PIXEL));
    reader.limits(limits);
    reader.decode().map_err(|err| match err {
        image::ImageError::Limits(_) => oversized_image(
            format!(
                "image needs more memory to decode than {max_pixels} pixels of artwork may use"
            ),
            max_pixels,
            None,
        ),
        err => AppError::validation_refused(
            crate::error_reasons::MEDIA_IMAGE_DECODE_FAILED,
            format!("failed to decode image: {err}"),
        ),
    })
}

pub(crate) fn oversized_image(message: String, max_pixels: u64, pixels: Option<u64>) -> AppError {
    let mut facts = vec![scryer_application::RefusalFact::new(
        "maxPixels",
        max_pixels.to_string(),
    )];
    if let Some(pixels) = pixels {
        facts.push(scryer_application::RefusalFact::new(
            "pixels",
            pixels.to_string(),
        ));
    }
    AppError::validation_refused_with_facts(
        crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE,
        message,
        facts,
    )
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
    async fn encode_cached_jpeg(&self, bytes: Vec<u8>, width: u32) -> AppResult<Vec<u8>> {
        let pool = self.encoding_pool.read().await.clone().ok_or_else(|| {
            AppError::Repository("artwork workers have not been configured".into())
        })?;
        let (send, receive) = tokio::sync::oneshot::channel();
        pool.spawn(move || {
            if send.is_closed() {
                return;
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                encode_proxy_jpeg(&bytes, width)
            }))
            .unwrap_or_else(|_| Err(AppError::Repository("cached JPEG task panicked".into())));
            let _ = send.send(result);
        });
        receive
            .await
            .map_err(|error| AppError::Repository(format!("cached JPEG task failed: {error}")))?
    }

    async fn configure_encoding_workers(&self, workers: usize) -> AppResult<()> {
        let pool = tokio::task::spawn_blocking(move || artwork_pool(workers))
            .await
            .map_err(|error| {
                AppError::Repository(format!("artwork pool startup failed: {error}"))
            })??;
        *self.encoding_pool.write().await = Some(Arc::new(pool));
        Ok(())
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
        let pool = self.encoding_pool.read().await.clone().ok_or_else(|| {
            AppError::Repository("artwork workers have not been configured".into())
        })?;
        let (send, receive) = tokio::sync::oneshot::channel();
        pool.spawn(move || {
            // Keep a panic confined to this image instead of Rayon aborting the process.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                this.process_bytes(kind, &source_url, &bytes, etag, last_modified, variants)
            }))
            .unwrap_or_else(|_| Err(AppError::Repository("image encode task panicked".into())));
            let _ = send.send(result);
        });
        let mut result = receive
            .await
            .map_err(|err| AppError::Repository(format!("image encode task failed: {err}")))??;
        result.requested_source_url = requested_source_url;
        Ok(result)
    }
}

fn encode_proxy_jpeg(bytes: &[u8], width: u32) -> AppResult<Vec<u8>> {
    if bytes.len() > MAX_SOURCE_BYTES || width == 0 || width > 1280 {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_CACHED_JPEG_DIMENSIONS_INVALID,
            "invalid cached JPEG size or target width",
        ));
    }
    if image::guess_format(bytes).ok() != Some(ImageFormat::Jpeg) {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_CACHED_IMAGE_NOT_JPEG,
            "cached image is not a JPEG",
        ));
    }
    super::jpeg_sampling::refuse_unsupported_jpeg_sampling(bytes)?;
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), ImageFormat::Jpeg);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|error| {
        AppError::validation_refused(
            crate::error_reasons::MEDIA_CACHED_JPEG_DECODE_FAILED,
            format!("failed to decode cached JPEG: {error}"),
        )
    })?;
    let rgba = apply_orientation(decoded, read_exif_orientation(bytes).unwrap_or(1)).to_rgba8();
    let width = width.min(rgba.width());
    let height = scaled_height(rgba.width(), rgba.height(), width);
    let resized = if width == rgba.width() {
        rgba
    } else {
        image::imageops::resize(&rgba, width, height, image::imageops::FilterType::Lanczos3)
    };
    encode_avif(&resized, PROXY_AVIF_SPEED, PROXY_AVIF_QUALITY)
}

fn build_requested_variants(
    rgba: &RgbaImage,
    kind: TitleImageKind,
    variant_specs: &[TitleImageVariantSpec],
) -> AppResult<Vec<TitleImageVariantRecord>> {
    let (speed, quality) = avif_settings(kind);
    let mut variants = Vec::with_capacity(variant_specs.len());
    for spec in variant_specs {
        variants.push(build_width_variant_with(
            rgba,
            &spec.variant_key,
            spec.width,
            speed,
            quality,
        )?);
    }
    Ok(variants)
}

/// rav1e speed and quality for one kind of title artwork.
fn avif_settings(kind: TitleImageKind) -> (u8, u8) {
    match kind {
        TitleImageKind::Poster => (AVIF_SPEED, AVIF_QUALITY),
        TitleImageKind::Fanart => (BACKGROUND_AVIF_SPEED, BACKGROUND_AVIF_QUALITY),
    }
}

/// A poster variant at the poster speed and quality.
pub(crate) fn build_width_variant(
    rgba: &RgbaImage,
    variant_key: &str,
    target_width: u32,
) -> AppResult<TitleImageVariantRecord> {
    build_width_variant_with(rgba, variant_key, target_width, AVIF_SPEED, AVIF_QUALITY)
}

fn build_width_variant_with(
    rgba: &RgbaImage,
    variant_key: &str,
    target_width: u32,
    speed: u8,
    quality: u8,
) -> AppResult<TitleImageVariantRecord> {
    let (source_width, source_height) = rgba.dimensions();
    let actual_width = source_width.min(target_width);
    let actual_height = scaled_height(source_width, source_height, actual_width);
    let bytes = if actual_width == source_width {
        // No resize is needed. `encode_avif` only borrows the pixels, so encode
        // the shared source directly instead of deep-copying the whole RGBA
        // buffer for each variant that happens to be >= the source width.
        encode_avif(rgba, speed, quality)?
    } else {
        let variant_image = resize_rgba_linear_box(rgba, actual_width, actual_height)?;
        encode_avif(&variant_image, speed, quality)?
    };
    Ok(TitleImageVariantRecord {
        variant_key: variant_key.to_string(),
        format: SupportedImageFormat::Avif.as_str().to_string(),
        width: actual_width as i32,
        height: actual_height as i32,
        digest: title_image_blob_digest(&bytes),
        bytes,
    })
}

pub(crate) fn resize_rgba_linear_box(
    image: &RgbaImage,
    width: u32,
    height: u32,
) -> AppResult<RgbaImage> {
    let linear = rgba_to_premultiplied_linear(image);
    resize_linear_box(linear, image.dimensions(), width, height)
}

/// [`resize_rgba_linear_box`] for a source that is not needed afterwards:
/// it is dropped once converted, so it is not held while resizing.
pub(crate) fn resize_rgba_linear_box_owned<C: std::ops::Deref<Target = [u8]>>(
    image: ImageBuffer<Rgba<u8>, C>,
    width: u32,
    height: u32,
) -> AppResult<RgbaImage> {
    let dimensions = image.dimensions();
    let linear = rgba_to_premultiplied_linear(&image);
    drop(image);
    resize_linear_box(linear, dimensions, width, height)
}

/// Box-resizes premultiplied linear pixels. The colour arrives already
/// multiplied by alpha once, from [`rgba_to_premultiplied_linear`], and is
/// divided by alpha once, in [`linear_to_rgba`], so `fir`'s own alpha
/// handling stays off: it would multiply and divide a second time.
fn resize_linear_box(
    linear: Vec<fir::pixels::F32x4>,
    (source_width, source_height): (u32, u32),
    width: u32,
    height: u32,
) -> AppResult<RgbaImage> {
    let src = fir::images::TypedImageRef::new(source_width, source_height, &linear)
        .map_err(|err| AppError::Repository(format!("failed to prepare resize source: {err}")))?;
    let mut dst_pixels = vec![fir::pixels::F32x4::default(); width as usize * height as usize];
    let mut resizer = fir::Resizer::new();

    {
        let mut dst = fir::images::TypedImage::from_pixels_slice(width, height, &mut dst_pixels)
            .map_err(|err| {
                AppError::Repository(format!("failed to prepare resize destination: {err}"))
            })?;
        resizer
            .resize_typed(
                &src,
                &mut dst,
                &fir::ResizeOptions::new()
                    .resize_alg(fir::ResizeAlg::Convolution(fir::FilterType::Box))
                    .use_alpha(false),
            )
            .map_err(|err| AppError::Repository(format!("failed to resize image: {err}")))?;
    }
    drop(linear);

    Ok(linear_to_rgba(width, height, &dst_pixels))
}

fn rgba_to_premultiplied_linear<C: std::ops::Deref<Target = [u8]>>(
    image: &ImageBuffer<Rgba<u8>, C>,
) -> Vec<fir::pixels::F32x4> {
    let mut out = Vec::with_capacity(image.width() as usize * image.height() as usize);
    for pixel in image.as_raw().as_chunks::<4>().0 {
        let alpha = pixel[3] as f32 / 255.0;
        out.push(fir::pixels::F32x4::new([
            srgb_to_linear(pixel[0]) * alpha,
            srgb_to_linear(pixel[1]) * alpha,
            srgb_to_linear(pixel[2]) * alpha,
            alpha,
        ]));
    }
    out
}

fn linear_to_rgba(width: u32, height: u32, pixels: &[fir::pixels::F32x4]) -> RgbaImage {
    let mut out = Vec::with_capacity(width as usize * height as usize * 4);
    for pixel in pixels {
        let [r, g, b, a] = pixel.0;
        let alpha = a.clamp(0.0, 1.0);
        let scale = if alpha > 0.00001 { 1.0 / alpha } else { 0.0 };
        out.push(linear_to_srgb_u8((r * scale).clamp(0.0, 1.0)));
        out.push(linear_to_srgb_u8((g * scale).clamp(0.0, 1.0)));
        out.push(linear_to_srgb_u8((b * scale).clamp(0.0, 1.0)));
        out.push((alpha * 255.0).round() as u8);
    }
    RgbaImage::from_raw(width, height, out)
        .expect("linear resize conversion should preserve dimensions")
}

fn srgb_to_linear(value: u8) -> f32 {
    let channel = value as f32 / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb_u8(value: f32) -> u8 {
    let channel = if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// sRGB levels to linear light, once per level instead of once per pixel.
#[cfg(test)]
fn srgb_to_linear_table() -> &'static [f32; 256] {
    static TABLE: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|level| srgb_to_linear(level as u8)))
}

/// Where one source column or row lands in an image shrunk along that axis:
/// the first output index it covers, its share of that output pixel, and
/// its share of the next one (zero when it ends inside the first).
#[cfg(test)]
#[derive(Clone, Copy)]
struct AreaSpan {
    first: usize,
    weight: f32,
    next_weight: f32,
}

/// One [`AreaSpan`] per source index for shrinking `source` to `output`.
#[cfg(test)]
fn area_spans(source: u32, output: u32) -> Vec<AreaSpan> {
    let scale = f64::from(source) / f64::from(output);
    (0..source)
        .map(|index| {
            let start = f64::from(index);
            let first = ((start / scale) as usize).min(output as usize - 1);
            let boundary = (first as f64 + 1.0) * scale;
            let weight = (start + 1.0).min(boundary) - start;
            let next_weight = if first + 1 < output as usize {
                (start + 1.0 - boundary).max(0.0)
            } else {
                0.0
            };
            AreaSpan {
                first,
                weight: weight as f32,
                next_weight: next_weight as f32,
            }
        })
        .collect()
}

/// The source columns one output column covers when shrinking: `start` up
/// to `end`, the first taking `first_weight` of a pixel, the last (when it
/// is another) `last_weight`, and every one between them a whole pixel.
#[cfg(test)]
#[derive(Clone, Copy)]
struct ColumnSpan {
    start: usize,
    end: usize,
    first_weight: f32,
    last_weight: f32,
}

/// One [`ColumnSpan`] per output column for shrinking `source` to `output`.
#[cfg(test)]
fn column_spans(source: u32, output: u32) -> Vec<ColumnSpan> {
    let scale = f64::from(source) / f64::from(output);
    (0..output)
        .map(|index| {
            let from = f64::from(index) * scale;
            let to = (f64::from(index + 1) * scale).min(f64::from(source));
            let start = (from as usize).min(source as usize - 1);
            let end = (to.ceil() as usize).clamp(start + 1, source as usize);
            let first_weight = ((start + 1) as f64).min(to) - from;
            let last_weight = if end - 1 > start {
                to - (end - 1) as f64
            } else {
                0.0
            };
            ColumnSpan {
                start,
                end,
                first_weight: first_weight as f32,
                last_weight: last_weight as f32,
            }
        })
        .collect()
}

/// `rgba` (straight alpha, `width` x `height`) shrunk to `out_width` x
/// `out_height`: each output pixel is the area-weighted mean of the source
/// pixels it covers, taken in premultiplied linear light, with alpha applied
/// once and divided out once. It works a source row at a time and holds
/// three rows of output-width accumulators, never a full-size intermediate,
/// so the only full-size buffer is the caller's. Across a row, the source
/// pixels wholly inside an output column are summed as they are and only
/// the two edge pixels are weighted; a fully opaque row skips the alpha
/// arithmetic. Neither edge may grow.
///
/// Test and measurement only: no product path resizes through it. The
/// product keeps [`resize_rgba_linear_box`].
#[cfg(test)]
pub(crate) fn shrink_rgba_linear_area(
    rgba: &[u8],
    (width, height): (u32, u32),
    (out_width, out_height): (u32, u32),
) -> AppResult<RgbaImage> {
    if out_width == 0 || out_height == 0 || out_width > width || out_height > height {
        return Err(AppError::Repository(format!(
            "cannot shrink {width}x{height} to {out_width}x{out_height}"
        )));
    }
    if rgba.len() != width as usize * height as usize * 4 {
        return Err(AppError::Repository(
            "pixel buffer does not match the image size".into(),
        ));
    }
    let linear = srgb_to_linear_table();
    let columns = column_spans(width, out_width);
    let rows = area_spans(height, out_height);
    let area = (f64::from(width) / f64::from(out_width) * f64::from(height) / f64::from(out_height))
        as f32;
    let out_row_len = out_width as usize;
    let mut source_row = vec![[0f32; 4]; out_row_len];
    let mut current = vec![[0f32; 4]; out_row_len];
    let mut following = vec![[0f32; 4]; out_row_len];
    let mut out = Vec::with_capacity(out_row_len * out_height as usize * 4);
    let mut current_index = 0usize;
    let emit = |row: &[[f32; 4]], out: &mut Vec<u8>| {
        for sums in row {
            let alpha = (sums[3] / area).clamp(0.0, 1.0);
            let scale = if alpha > 0.00001 {
                1.0 / (alpha * area)
            } else {
                0.0
            };
            for &channel in &sums[..3] {
                out.push(linear_to_srgb_u8((channel * scale).clamp(0.0, 1.0)));
            }
            out.push((alpha * 255.0).round() as u8);
        }
    };
    // What an opaque source row adds to each output column's alpha: the
    // area of the source row it covers.
    let opaque_alpha = columns
        .iter()
        .map(|column| {
            let whole = column.end.saturating_sub(column.start + 2) as f32;
            column.first_weight + whole + column.last_weight
        })
        .collect::<Vec<_>>();
    for (pixels, row_span) in rgba.chunks_exact(width as usize * 4).zip(&rows) {
        while row_span.first > current_index {
            emit(&current, &mut out);
            std::mem::swap(&mut current, &mut following);
            following.fill([0.0; 4]);
            current_index += 1;
        }
        let pixels = pixels.as_chunks::<4>().0;
        let opaque = pixels.iter().all(|pixel| pixel[3] == u8::MAX);
        for ((sums, column), coverage) in source_row.iter_mut().zip(&columns).zip(&opaque_alpha) {
            let covered = &pixels[column.start..column.end];
            let (first, rest) = covered.split_first().expect("a column covers a pixel");
            let (last, inner) = match rest.split_last() {
                Some((last, inner)) => (Some(last), inner),
                None => (None, rest),
            };
            if opaque {
                // Alpha is exactly 1.0: the levels go in as they are.
                let level = |pixel: &[u8; 4]| {
                    [
                        linear[usize::from(pixel[0])],
                        linear[usize::from(pixel[1])],
                        linear[usize::from(pixel[2])],
                    ]
                };
                let mut whole = [0f32; 3];
                for pixel in inner {
                    let value = level(pixel);
                    for channel in 0..3 {
                        whole[channel] += value[channel];
                    }
                }
                let edge = level(first);
                for channel in 0..3 {
                    whole[channel] += edge[channel] * column.first_weight;
                }
                if let Some(last) = last {
                    let edge = level(last);
                    for channel in 0..3 {
                        whole[channel] += edge[channel] * column.last_weight;
                    }
                }
                *sums = [whole[0], whole[1], whole[2], *coverage];
            } else {
                let premultiplied = |pixel: &[u8; 4]| {
                    let alpha = f32::from(pixel[3]) / 255.0;
                    [
                        linear[usize::from(pixel[0])] * alpha,
                        linear[usize::from(pixel[1])] * alpha,
                        linear[usize::from(pixel[2])] * alpha,
                        alpha,
                    ]
                };
                let mut whole = [0f32; 4];
                for pixel in inner {
                    let value = premultiplied(pixel);
                    for channel in 0..4 {
                        whole[channel] += value[channel];
                    }
                }
                let edge = premultiplied(first);
                for channel in 0..4 {
                    whole[channel] += edge[channel] * column.first_weight;
                }
                if let Some(last) = last {
                    let edge = premultiplied(last);
                    for channel in 0..4 {
                        whole[channel] += edge[channel] * column.last_weight;
                    }
                }
                *sums = whole;
            }
        }
        for (sums, value) in current.iter_mut().zip(&source_row) {
            for channel in 0..4 {
                sums[channel] += value[channel] * row_span.weight;
            }
        }
        if row_span.next_weight > 0.0 {
            for (sums, value) in following.iter_mut().zip(&source_row) {
                for channel in 0..4 {
                    sums[channel] += value[channel] * row_span.next_weight;
                }
            }
        }
    }
    while current_index < out_height as usize {
        emit(&current, &mut out);
        std::mem::swap(&mut current, &mut following);
        following.fill([0.0; 4]);
        current_index += 1;
    }
    RgbaImage::from_raw(out_width, out_height, out)
        .ok_or_else(|| AppError::Repository("shrunk image has the wrong size".into()))
}

/// AVIF at the poster pipeline's speed and quality, with `exif` attached
/// when given. Runs on an artwork worker only.
pub(crate) fn encode_artwork_avif<C: std::ops::Deref<Target = [u8]>>(
    image: &ImageBuffer<Rgba<u8>, C>,
    exif: Option<Vec<u8>>,
) -> AppResult<Vec<u8>> {
    encode_avif_inner(image, AVIF_SPEED, AVIF_QUALITY, exif)
}

/// AVIF of an overlay master: the poster quality at the master's speed, with
/// no metadata. Runs on an artwork worker only.
pub(crate) fn encode_master_avif(image: &RgbaImage) -> AppResult<Vec<u8>> {
    encode_avif_inner(image, MASTER_AVIF_SPEED, AVIF_QUALITY, None)
}

fn encode_avif(image: &RgbaImage, speed: u8, quality: u8) -> AppResult<Vec<u8>> {
    encode_avif_inner(image, speed, quality, None)
}

fn encode_avif_inner<C: std::ops::Deref<Target = [u8]>>(
    image: &ImageBuffer<Rgba<u8>, C>,
    speed: u8,
    quality: u8,
    exif: Option<Vec<u8>>,
) -> AppResult<Vec<u8>> {
    // A Rayon worker of the artwork pool, so rav1e's nested work stays there.
    if rayon::current_thread_index().is_none()
        || !std::thread::current()
            .name()
            .is_some_and(|name| name.starts_with(ARTWORK_THREAD_PREFIX))
    {
        return Err(AppError::Repository(
            "AVIF encoding requires an artwork worker".into(),
        ));
    }
    let mut bytes = Vec::new();
    let mut encoder = AvifEncoder::new_with_speed_quality(&mut bytes, speed, quality)
        // None keeps ravif/rav1e's nested Rayon work in our current pool.
        .with_num_threads(None);
    if let Some(exif) = exif {
        encoder
            .set_exif_metadata(exif)
            .map_err(|err| AppError::Repository(format!("failed to attach AVIF EXIF: {err}")))?;
    }
    encoder
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ColorType::Rgba8.into(),
        )
        .map_err(|err| AppError::Repository(format!("failed to encode AVIF image: {err}")))?;
    Ok(bytes)
}

pub(crate) fn scaled_height(source_width: u32, source_height: u32, target_width: u32) -> u32 {
    if target_width >= source_width {
        source_height
    } else {
        ((source_height as u64 * target_width as u64) / source_width as u64).max(1) as u32
    }
}

fn read_exif_orientation(bytes: &[u8]) -> Option<u16> {
    let mut cursor = Cursor::new(bytes);
    let reader = exif::Reader::new().read_from_container(&mut cursor).ok()?;
    reader
        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
        .and_then(|field| field.value.get_uint(0))
        .map(|value| value as u16)
}

fn apply_orientation(image: DynamicImage, orientation: u16) -> DynamicImage {
    match orientation {
        2 => image.fliph(),
        3 => image.rotate180(),
        4 => image.flipv(),
        5 => image.rotate90().fliph(),
        6 => image.rotate90(),
        7 => image.rotate270().fliph(),
        8 => image.rotate270(),
        _ => image,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SupportedImageFormat {
    Jpeg,
    Png,
    Webp,
    Avif,
}

impl SupportedImageFormat {
    fn from_image_format(format: ImageFormat) -> Option<Self> {
        match format {
            ImageFormat::Jpeg => Some(Self::Jpeg),
            ImageFormat::Png => Some(Self::Png),
            ImageFormat::WebP => Some(Self::Webp),
            ImageFormat::Avif => Some(Self::Avif),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::images::synthesize_local_title_image_url;
    use std::collections::HashMap;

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
                let workers = workers.min(std::thread::available_parallelism().unwrap().get());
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
                        let bytes = encode_avif(&pixels, AVIF_SPEED, AVIF_QUALITY).unwrap();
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
    async fn cached_jpeg_uses_fast_avif_and_bounds_dimensions_without_upscaling() {
        let processor = HttpTitleImageProcessor::new();
        processor.configure_encoding_workers(2).await.unwrap();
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
            assert_eq!(image::guess_format(&encoded).unwrap(), ImageFormat::Avif);
            let ispe = encoded
                .array_windows::<4>()
                .position(|v| v == b"ispe")
                .unwrap();
            let width = u32::from_be_bytes(*encoded[ispe + 8..ispe + 12].as_array().unwrap());
            let height = u32::from_be_bytes(*encoded[ispe + 12..ispe + 16].as_array().unwrap());
            assert_eq!((width, height), expected);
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
        assert_eq!((PROXY_AVIF_SPEED, PROXY_AVIF_QUALITY), (10, 60));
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
            let source = RgbaImage::from_pixel(64, 96, image::Rgba([12, 34, 56, 255]));
            let direct = encode_avif(&source, AVIF_SPEED, AVIF_QUALITY).expect("direct encode");

            // Target wider than the source: no upscaling, and the encoded
            // bytes must be exactly what encoding the shared source gives.
            let variant = build_width_variant(&source, "w128", 128).expect("variant encode");
            assert_eq!((variant.width, variant.height), (64, 96));
            assert_eq!(variant.bytes, direct);
            assert_eq!(variant.digest, title_image_blob_digest(&direct));

            // Equal width takes the same no-resize path.
            let exact = build_width_variant(&source, "w64", 64).expect("variant encode");
            assert_eq!(exact.bytes, direct);
        });
    }

    #[test]
    fn resize_variant_still_downscales_to_the_target_width() {
        artwork_pool(2).expect("artwork pool").install(|| {
            let source = RgbaImage::from_pixel(64, 96, image::Rgba([12, 34, 56, 255]));
            let variant = build_width_variant(&source, "w32", 32).expect("variant encode");
            assert_eq!((variant.width, variant.height), (32, 48));
            assert_ne!(
                variant.bytes,
                encode_avif(&source, AVIF_SPEED, AVIF_QUALITY).expect("direct encode")
            );
        });
    }

    /// The resize as it was before alpha was applied only once: the source
    /// arrives premultiplied and `fir` multiplies a copy of it by alpha again
    /// and divides the result, before `linear_to_rgba` divides once more.
    fn resize_with_double_alpha(image: &RgbaImage, width: u32, height: u32) -> RgbaImage {
        let linear = rgba_to_premultiplied_linear(image);
        let src = fir::images::ImageRef::from_pixels(image.width(), image.height(), &linear)
            .expect("source");
        let mut dst_pixels = vec![fir::pixels::F32x4::default(); width as usize * height as usize];
        {
            let (_, dst_bytes, _) = unsafe { dst_pixels.align_to_mut::<u8>() };
            let mut dst =
                fir::images::Image::from_slice_u8(width, height, dst_bytes, fir::PixelType::F32x4)
                    .expect("destination");
            fir::Resizer::new()
                .resize(
                    &src,
                    &mut dst,
                    &fir::ResizeOptions::new()
                        .resize_alg(fir::ResizeAlg::Convolution(fir::FilterType::Box)),
                )
                .expect("resize");
        }
        linear_to_rgba(width, height, &dst_pixels)
    }

    /// Opaque, graded and fully transparent pixels, with colour behind the
    /// transparent ones.
    fn graded_alpha_image(width: u32, height: u32) -> RgbaImage {
        RgbaImage::from_fn(width, height, |x, y| {
            let alpha = match (x + y) % 7 {
                0 => 0,
                1 => 255,
                n => (n * 37 + x) as u8,
            };
            image::Rgba([(x * 5) as u8, (y * 3) as u8, ((x ^ y) * 7) as u8, alpha])
        })
    }

    /// The premultiplied-alpha box resample for an integer downscale factor,
    /// worked out in f64 independently of the code under test: sRGB to
    /// linear, multiply by alpha once, average each block, divide by the
    /// averaged alpha once, back to sRGB.
    fn reference_box_downscale(image: &RgbaImage, factor: u32) -> Vec<[f64; 4]> {
        fn to_linear(value: u8) -> f64 {
            let channel = f64::from(value) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        }
        fn to_srgb_levels(value: f64) -> f64 {
            let channel = if value <= 0.0031308 {
                value * 12.92
            } else {
                1.055 * value.powf(1.0 / 2.4) - 0.055
            };
            channel.clamp(0.0, 1.0) * 255.0
        }
        let (width, height) = (image.width() / factor, image.height() / factor);
        let count = f64::from(factor * factor);
        let mut out = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let mut sums = [0.0f64; 4];
                for dy in 0..factor {
                    for dx in 0..factor {
                        let pixel = image.get_pixel(x * factor + dx, y * factor + dy).0;
                        let alpha = f64::from(pixel[3]) / 255.0;
                        for channel in 0..3 {
                            sums[channel] += to_linear(pixel[channel]) * alpha;
                        }
                        sums[3] += alpha;
                    }
                }
                let alpha = sums[3] / count;
                let colour = |sum: f64| {
                    if alpha > 0.0 {
                        to_srgb_levels(sum / count / alpha)
                    } else {
                        0.0
                    }
                };
                out.push([
                    colour(sums[0]),
                    colour(sums[1]),
                    colour(sums[2]),
                    alpha * 255.0,
                ]);
            }
        }
        out
    }

    /// The largest distance, in 8-bit levels, between `actual` and the
    /// reference over every channel of every pixel.
    fn worst_level_error(actual: &RgbaImage, reference: &[[f64; 4]]) -> f64 {
        actual
            .pixels()
            .zip(reference)
            .flat_map(|(pixel, expected)| {
                (0..4).map(move |channel| (f64::from(pixel.0[channel]) - expected[channel]).abs())
            })
            .fold(0.0, f64::max)
    }

    #[test]
    fn resize_applies_alpha_once_like_a_premultiplied_box_resample() {
        let source = graded_alpha_image(48, 72);
        for factor in [2, 3, 4] {
            let (width, height) = (48 / factor, 72 / factor);
            let reference = reference_box_downscale(&source, factor);
            let resized = resize_rgba_linear_box(&source, width, height).expect("resize");
            let owned =
                resize_rgba_linear_box_owned(source.clone(), width, height).expect("resize");
            assert_eq!(resized, owned, "factor {factor}");
            let error = worst_level_error(&resized, &reference);
            assert!(error <= 1.0, "factor {factor}: off by {error} levels");

            // The double multiply this replaces blends edges with alpha
            // squared and misses the reference by far more than a level.
            let old_error = worst_level_error(
                &resize_with_double_alpha(&source, width, height),
                &reference,
            );
            assert!(
                old_error > 8.0,
                "factor {factor}: old path off by {old_error}"
            );
        }
    }

    #[test]
    fn streaming_shrink_matches_the_premultiplied_box_resample() {
        let source = graded_alpha_image(48, 72);
        for factor in [2, 3, 4] {
            let (width, height) = (48 / factor, 72 / factor);
            let shrunk = shrink_rgba_linear_area(source.as_raw(), (48, 72), (width, height))
                .expect("shrink");
            assert_eq!(shrunk.dimensions(), (width, height));
            let error = worst_level_error(&shrunk, &reference_box_downscale(&source, factor));
            assert!(error <= 1.0, "factor {factor}: off by {error} levels");
        }
    }

    /// The exact area-weighted premultiplied mean for any shrink, in f64:
    /// each source pixel counts by how much of the output pixel it covers.
    fn reference_area_downscale(image: &RgbaImage, width: u32, height: u32) -> Vec<[f64; 4]> {
        fn overlap(index: u32, out: u32, scale: f64) -> f64 {
            let (start, end) = (f64::from(out) * scale, f64::from(out + 1) * scale);
            (f64::from(index + 1).min(end) - f64::from(index).max(start)).max(0.0)
        }
        fn to_linear(value: u8) -> f64 {
            let channel = f64::from(value) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        }
        fn to_srgb_levels(value: f64) -> f64 {
            let channel = if value <= 0.0031308 {
                value * 12.92
            } else {
                1.055 * value.powf(1.0 / 2.4) - 0.055
            };
            channel.clamp(0.0, 1.0) * 255.0
        }
        let scale_x = f64::from(image.width()) / f64::from(width);
        let scale_y = f64::from(image.height()) / f64::from(height);
        let mut out = Vec::new();
        for oy in 0..height {
            for ox in 0..width {
                let mut sums = [0.0f64; 4];
                let mut covered = 0.0;
                for (x, y, pixel) in image.enumerate_pixels() {
                    let weight = overlap(x, ox, scale_x) * overlap(y, oy, scale_y);
                    if weight == 0.0 {
                        continue;
                    }
                    covered += weight;
                    let alpha = f64::from(pixel[3]) / 255.0;
                    for channel in 0..3 {
                        sums[channel] += to_linear(pixel[channel]) * alpha * weight;
                    }
                    sums[3] += alpha * weight;
                }
                let alpha = sums[3] / covered;
                let colour = |sum: f64| {
                    if sums[3] > 0.0 {
                        to_srgb_levels(sum / sums[3])
                    } else {
                        0.0
                    }
                };
                out.push([
                    colour(sums[0]),
                    colour(sums[1]),
                    colour(sums[2]),
                    alpha * 255.0,
                ]);
            }
        }
        out
    }

    #[test]
    fn streaming_shrink_is_the_exact_area_mean_at_any_size() {
        let opaque = RgbaImage::from_fn(97, 143, |x, y| {
            image::Rgba([(x * 5) as u8, (y * 3) as u8, ((x ^ y) * 7) as u8, 255])
        });
        let graded = graded_alpha_image(97, 143);
        for source in [&opaque, &graded] {
            for (width, height) in [(48, 71), (31, 45), (96, 142), (13, 143), (1, 1)] {
                let shrunk = shrink_rgba_linear_area(source.as_raw(), (97, 143), (width, height))
                    .expect("shrink");
                let reference = reference_area_downscale(source, width, height);
                let error = worst_level_error(&shrunk, &reference);
                assert!(error <= 1.0, "{width}x{height}: off by {error} levels");
            }
        }
        assert_eq!(
            shrink_rgba_linear_area(opaque.as_raw(), (97, 143), (97, 143)).expect("same size"),
            opaque,
            "a same-size shrink keeps every pixel"
        );
    }

    /// An opaque poster-like image: soft gradients, hard-edged blocks and a
    /// fine grain, from a fixed seed.
    fn poster_like(width: u32, height: u32) -> RgbaImage {
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        RgbaImage::from_fn(width, height, |x, y| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let grain = (state & 0x0f) as i32 - 8;
            let (fx, fy) = (x as f32 / width as f32, y as f32 / height as f32);
            let mut rgb = [
                (40.0 + 150.0 * fy) as i32,
                (30.0 + 90.0 * fx) as i32,
                (90.0 + 120.0 * (1.0 - fy)) as i32,
            ];
            // A title block and a figure with hard edges.
            if (0.1..0.9).contains(&fx) && (0.78..0.86).contains(&fy) {
                rgb = [235, 220, 190];
            } else if (fx - 0.5).powi(2) / 0.04 + (fy - 0.4).powi(2) / 0.06 < 1.0 {
                rgb = [rgb[0] / 3, rgb[1] / 3 + 20, rgb[2] / 2];
            }
            let [r, g, b] = rgb.map(|value| (value + grain).clamp(0, 255) as u8);
            image::Rgba([r, g, b, 255])
        })
    }

    /// The streaming shrink as it stood before the column-span pass, kept
    /// for the before-and-after timings.
    fn shrink_before_the_column_spans(
        rgba: &[u8],
        (width, height): (u32, u32),
        (out_width, out_height): (u32, u32),
    ) -> RgbaImage {
        let linear = srgb_to_linear_table();
        let columns = area_spans(width, out_width);
        let rows = area_spans(height, out_height);
        let area = (f64::from(width) / f64::from(out_width) * f64::from(height)
            / f64::from(out_height)) as f32;
        let out_row_len = out_width as usize;
        let mut source_row = vec![[0f32; 4]; out_row_len];
        let mut current = vec![[0f32; 4]; out_row_len];
        let mut following = vec![[0f32; 4]; out_row_len];
        let mut out = Vec::with_capacity(out_row_len * out_height as usize * 4);
        let mut current_index = 0usize;
        let emit = |row: &[[f32; 4]], out: &mut Vec<u8>| {
            for sums in row {
                let alpha = (sums[3] / area).clamp(0.0, 1.0);
                let scale = if alpha > 0.00001 {
                    1.0 / (alpha * area)
                } else {
                    0.0
                };
                for &channel in &sums[..3] {
                    out.push(linear_to_srgb_u8((channel * scale).clamp(0.0, 1.0)));
                }
                out.push((alpha * 255.0).round() as u8);
            }
        };
        for (pixels, row_span) in rgba.chunks_exact(width as usize * 4).zip(&rows) {
            while row_span.first > current_index {
                emit(&current, &mut out);
                std::mem::swap(&mut current, &mut following);
                following.fill([0.0; 4]);
                current_index += 1;
            }
            source_row.fill([0.0; 4]);
            for (pixel, column) in pixels.as_chunks::<4>().0.iter().zip(&columns) {
                let alpha = f32::from(pixel[3]) / 255.0;
                let value = [
                    linear[usize::from(pixel[0])] * alpha,
                    linear[usize::from(pixel[1])] * alpha,
                    linear[usize::from(pixel[2])] * alpha,
                    alpha,
                ];
                let first = &mut source_row[column.first];
                for channel in 0..4 {
                    first[channel] += value[channel] * column.weight;
                }
                if column.next_weight > 0.0 {
                    let next = &mut source_row[column.first + 1];
                    for channel in 0..4 {
                        next[channel] += value[channel] * column.next_weight;
                    }
                }
            }
            for (sums, value) in current.iter_mut().zip(&source_row) {
                for channel in 0..4 {
                    sums[channel] += value[channel] * row_span.weight;
                }
            }
            if row_span.next_weight > 0.0 {
                for (sums, value) in following.iter_mut().zip(&source_row) {
                    for channel in 0..4 {
                        sums[channel] += value[channel] * row_span.next_weight;
                    }
                }
            }
        }
        while current_index < out_height as usize {
            emit(&current, &mut out);
            std::mem::swap(&mut current, &mut following);
            following.fill([0.0; 4]);
            current_index += 1;
        }
        RgbaImage::from_raw(out_width, out_height, out).unwrap()
    }

    /// The exact area mean in f64: every source pixel weighted by the area
    /// it shares with the output pixel, premultiplied in linear light.
    fn exact_area_mean(
        rgba: &[u8],
        (width, height): (u32, u32),
        (out_width, out_height): (u32, u32),
    ) -> Vec<u8> {
        let to_linear = |level: u8| {
            let channel = f64::from(level) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        let to_srgb = |value: f64| {
            let channel = if value <= 0.0031308 {
                value * 12.92
            } else {
                1.055 * value.powf(1.0 / 2.4) - 0.055
            };
            (channel.clamp(0.0, 1.0) * 255.0).round() as u8
        };
        let overlap = |index: u32, source: u32, output: u32| {
            let scale = f64::from(source) / f64::from(output);
            let (from, to) = (f64::from(index) * scale, f64::from(index + 1) * scale);
            (from.floor() as u32..(to.ceil() as u32).min(source))
                .map(move |s| (s, (f64::from(s + 1)).min(to) - f64::from(s).max(from)))
        };
        let mut out = Vec::new();
        for oy in 0..out_height {
            for ox in 0..out_width {
                let mut sums = [0f64; 4];
                for (sy, wy) in overlap(oy, height, out_height) {
                    for (sx, wx) in overlap(ox, width, out_width) {
                        let at = (sy as usize * width as usize + sx as usize) * 4;
                        let pixel = &rgba[at..at + 4];
                        let alpha = f64::from(pixel[3]) / 255.0;
                        let weight = wx * wy;
                        for channel in 0..3 {
                            sums[channel] += to_linear(pixel[channel]) * alpha * weight;
                        }
                        sums[3] += alpha * weight;
                    }
                }
                let area = f64::from(width) / f64::from(out_width) * f64::from(height)
                    / f64::from(out_height);
                let alpha = (sums[3] / area).clamp(0.0, 1.0);
                for channel in 0..3 {
                    out.push(if sums[3] > 0.0 {
                        to_srgb(sums[channel] / sums[3])
                    } else {
                        0
                    });
                }
                out.push((alpha * 255.0).round() as u8);
            }
        }
        out
    }

    #[test]
    fn the_shrink_stays_within_one_level_of_the_exact_area_mean() {
        // Opaque, translucent throughout, and opaque with translucent rows
        // and single translucent pixels, so both row paths and the switch
        // between them are covered, at whole and fractional ratios.
        let opaque = poster_like(301, 452);
        let translucent = graded_alpha_image(301, 452);
        let mut mixed = poster_like(301, 452);
        for y in (0..452).step_by(7) {
            for x in 0..301 {
                mixed.get_pixel_mut(x, y)[3] = (x % 256) as u8;
            }
        }
        mixed.get_pixel_mut(150, 200)[3] = 254;
        mixed.get_pixel_mut(0, 451)[3] = 0;
        for image in [&opaque, &translucent, &mixed] {
            for size in [
                (301, 452),
                (300, 451),
                (250, 375),
                (151, 226),
                (70, 105),
                (1, 1),
            ] {
                let shrunk = shrink_rgba_linear_area(image.as_raw(), (301, 452), size).unwrap();
                let exact = exact_area_mean(image.as_raw(), (301, 452), size);
                for (index, (got, want)) in shrunk.as_raw().iter().zip(&exact).enumerate() {
                    // A colour channel of a pixel with almost no alpha is
                    // not visible; only its alpha is held to the bound.
                    let alpha = exact[index / 4 * 4 + 3];
                    if index % 4 != 3 && alpha <= 1 {
                        continue;
                    }
                    assert!(
                        got.abs_diff(*want) <= 1,
                        "301x452 -> {size:?}: byte {index} is {got}, exactly {want}"
                    );
                }
            }
        }
    }

    /// Seconds spent in each stage of one staged shrink.
    #[derive(Clone, Copy, Default)]
    struct ShrinkStages {
        premultiply: f64,
        horizontal: f64,
        vertical: f64,
        unpremultiply: f64,
        to_srgb: f64,
        write: f64,
    }

    /// The streaming shrink split into separately timed stages: as it was
    /// before, or with the column-span pass and the opaque-row path when
    /// `opaque_path`. It stages each step through its own scratch row so the
    /// clocks can sit between them, so its total runs a little above the
    /// real one; its bytes match the version it stands for.
    fn shrink_staged(
        rgba: &[u8],
        (width, height): (u32, u32),
        (out_width, out_height): (u32, u32),
        opaque_path: bool,
    ) -> (Vec<u8>, ShrinkStages) {
        use std::time::Instant;
        let mut stages = ShrinkStages::default();
        let linear = srgb_to_linear_table();
        let columns = area_spans(width, out_width);
        let rows = area_spans(height, out_height);
        let area = (f64::from(width) / f64::from(out_width) * f64::from(height)
            / f64::from(out_height)) as f32;
        let out_row_len = out_width as usize;
        let spans = column_spans(width, out_width);
        let span_alpha = spans
            .iter()
            .map(|column| {
                let whole = column.end.saturating_sub(column.start + 2) as f32;
                column.first_weight + whole + column.last_weight
            })
            .collect::<Vec<_>>();
        let mut premultiplied = vec![[0f32; 4]; width as usize];
        let mut source_row = vec![[0f32; 4]; out_row_len];
        let mut current = vec![[0f32; 4]; out_row_len];
        let mut following = vec![[0f32; 4]; out_row_len];
        let mut straight = vec![[0f32; 3]; out_row_len];
        let mut alphas = vec![0u8; out_row_len];
        let mut encoded = vec![0u8; out_row_len * 4];
        let mut out = Vec::with_capacity(out_row_len * out_height as usize * 4);
        let mut emit = |row: &[[f32; 4]], out: &mut Vec<u8>, stages: &mut ShrinkStages| {
            let clock = Instant::now();
            for ((sums, straight), alpha_out) in row.iter().zip(&mut straight).zip(&mut alphas) {
                let alpha = (sums[3] / area).clamp(0.0, 1.0);
                let scale = if alpha > 0.00001 {
                    1.0 / (alpha * area)
                } else {
                    0.0
                };
                for channel in 0..3 {
                    straight[channel] = (sums[channel] * scale).clamp(0.0, 1.0);
                }
                *alpha_out = (alpha * 255.0).round() as u8;
            }
            let unpremultiplied = Instant::now();
            for ((pixel, straight), alpha) in encoded
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(&straight)
                .zip(&alphas)
            {
                *pixel = [
                    linear_to_srgb_u8(straight[0]),
                    linear_to_srgb_u8(straight[1]),
                    linear_to_srgb_u8(straight[2]),
                    *alpha,
                ];
            }
            let converted = Instant::now();
            out.extend_from_slice(&encoded);
            let written = Instant::now();
            stages.unpremultiply += (unpremultiplied - clock).as_secs_f64();
            stages.to_srgb += (converted - unpremultiplied).as_secs_f64();
            stages.write += (written - converted).as_secs_f64();
        };
        let mut current_index = 0usize;
        for (pixels, row_span) in rgba.chunks_exact(width as usize * 4).zip(&rows) {
            while row_span.first > current_index {
                emit(&current, &mut out, &mut stages);
                std::mem::swap(&mut current, &mut following);
                following.fill([0.0; 4]);
                current_index += 1;
            }
            let clock = Instant::now();
            let pixels = pixels.as_chunks::<4>().0;
            let opaque = opaque_path && pixels.iter().all(|pixel| pixel[3] == u8::MAX);
            if opaque {
                for (value, pixel) in premultiplied.iter_mut().zip(pixels) {
                    value[0] = linear[usize::from(pixel[0])];
                    value[1] = linear[usize::from(pixel[1])];
                    value[2] = linear[usize::from(pixel[2])];
                }
            } else {
                for (value, pixel) in premultiplied.iter_mut().zip(pixels) {
                    let alpha = f32::from(pixel[3]) / 255.0;
                    *value = [
                        linear[usize::from(pixel[0])] * alpha,
                        linear[usize::from(pixel[1])] * alpha,
                        linear[usize::from(pixel[2])] * alpha,
                        alpha,
                    ];
                }
            }
            let looked_up = Instant::now();
            if opaque_path {
                // The column-span pass: whole pixels summed as they are, the
                // two edge pixels weighted.
                for ((sums, column), coverage) in source_row.iter_mut().zip(&spans).zip(&span_alpha)
                {
                    let covered = &premultiplied[column.start..column.end];
                    let channels = if opaque { 3 } else { 4 };
                    let mut whole = [0f32; 4];
                    if covered.len() > 2 {
                        for value in &covered[1..covered.len() - 1] {
                            for channel in 0..channels {
                                whole[channel] += value[channel];
                            }
                        }
                    }
                    for channel in 0..channels {
                        whole[channel] += covered[0][channel] * column.first_weight;
                    }
                    if covered.len() > 1 {
                        for channel in 0..channels {
                            whole[channel] +=
                                covered[covered.len() - 1][channel] * column.last_weight;
                        }
                    }
                    if opaque {
                        whole[3] = *coverage;
                    }
                    *sums = whole;
                }
            } else {
                source_row.fill([0.0; 4]);
                for (value, column) in premultiplied.iter().zip(&columns) {
                    let first = &mut source_row[column.first];
                    for channel in 0..4 {
                        first[channel] += value[channel] * column.weight;
                    }
                    if column.next_weight > 0.0 {
                        let next = &mut source_row[column.first + 1];
                        for channel in 0..4 {
                            next[channel] += value[channel] * column.next_weight;
                        }
                    }
                }
            }
            let across = Instant::now();
            for (sums, value) in current.iter_mut().zip(&source_row) {
                for channel in 0..4 {
                    sums[channel] += value[channel] * row_span.weight;
                }
            }
            if row_span.next_weight > 0.0 {
                for (sums, value) in following.iter_mut().zip(&source_row) {
                    for channel in 0..4 {
                        sums[channel] += value[channel] * row_span.next_weight;
                    }
                }
            }
            let down = Instant::now();
            stages.premultiply += (looked_up - clock).as_secs_f64();
            stages.horizontal += (across - looked_up).as_secs_f64();
            stages.vertical += (down - across).as_secs_f64();
        }
        while current_index < out_height as usize {
            emit(&current, &mut out, &mut stages);
            std::mem::swap(&mut current, &mut following);
            following.fill([0.0; 4]);
            current_index += 1;
        }
        (out, stages)
    }

    fn median_ms(mut samples: Vec<f64>) -> f64 {
        samples.sort_by(f64::total_cmp);
        samples[samples.len() / 2] * 1000.0
    }

    /// Times the streaming shrink stage by stage, before and after the
    /// opaque path, with each one's peak heap beside it, and compares it
    /// with the resampler. Run single-threaded with
    /// `--cargo-profile release-thin --run-ignored only --no-capture`.
    #[test]
    #[ignore = "measurement"]
    fn measure_the_streaming_shrink_against_the_resampler() {
        use std::time::Instant;
        const RUNS: usize = 21;
        for ((width, height), (out_width, out_height)) in [
            ((1000, 1500), (250, 375)),
            ((1000, 1500), (70, 105)),
            ((2000, 3000), (1000, 1500)),
            ((3840, 2160), (1280, 720)),
            ((2000, 3000), (250, 375)),
            ((2000, 3000), (70, 105)),
        ] {
            let source = poster_like(width, height);
            let (from, to) = ((width, height), (out_width, out_height));
            let timed = |shrink: &dyn Fn() -> RgbaImage| {
                let before = crate::test_alloc::reset_peak();
                let image = shrink();
                let peak = crate::test_alloc::peak() - before;
                drop(image);
                let samples = (0..RUNS)
                    .map(|_| {
                        let clock = Instant::now();
                        std::hint::black_box(shrink());
                        clock.elapsed().as_secs_f64()
                    })
                    .collect();
                (median_ms(samples), peak)
            };
            let (before_ms, before_peak) =
                timed(&|| shrink_before_the_column_spans(source.as_raw(), from, to));
            let (after_ms, after_peak) =
                timed(&|| shrink_rgba_linear_area(source.as_raw(), from, to).unwrap());
            let (resize_ms, resize_peak) =
                timed(&|| resize_rgba_linear_box(&source, out_width, out_height).unwrap());
            eprintln!(
                "{width}x{height} -> {out_width}x{out_height}: before {before_ms:.2} ms \
                 (peak {before_peak} B), after {after_ms:.2} ms (peak {after_peak} B), \
                 resampler {resize_ms:.2} ms (peak {resize_peak} B)"
            );
            let after = shrink_rgba_linear_area(source.as_raw(), from, to).unwrap();
            let before = shrink_before_the_column_spans(source.as_raw(), from, to);
            let exact = exact_area_mean(source.as_raw(), from, to);
            let worst = |image: &RgbaImage| {
                image
                    .as_raw()
                    .iter()
                    .zip(&exact)
                    .map(|(a, b)| a.abs_diff(*b))
                    .max()
                    .unwrap()
            };
            eprintln!(
                "  max channel error against the exact area mean: before {}, after {}",
                worst(&before),
                worst(&after)
            );
            for (label, opaque_path) in [("before", false), ("after", true)] {
                let reference = if opaque_path { &after } else { &before };
                let mut runs = Vec::new();
                for _ in 0..RUNS {
                    let (bytes, stages) = shrink_staged(source.as_raw(), from, to, opaque_path);
                    assert_eq!(&bytes, reference.as_raw(), "the staged shrink matches");
                    runs.push(stages);
                }
                let stage =
                    |pick: fn(&ShrinkStages) -> f64| median_ms(runs.iter().map(pick).collect());
                let columns = [
                    ("lookup+premultiply", stage(|s| s.premultiply)),
                    ("horizontal", stage(|s| s.horizontal)),
                    ("vertical", stage(|s| s.vertical)),
                    ("unpremultiply", stage(|s| s.unpremultiply)),
                    ("linear->sRGB", stage(|s| s.to_srgb)),
                    ("write", stage(|s| s.write)),
                ];
                let total: f64 = columns.iter().map(|(_, ms)| ms).sum();
                let cells = columns
                    .iter()
                    .map(|(name, ms)| format!("{name} {ms:.3} ms ({:.1}%)", 100.0 * ms / total))
                    .collect::<Vec<_>>()
                    .join(", ");
                eprintln!("  staged {label}: {cells}; sum {total:.3} ms");
            }
        }
    }

    #[test]
    fn streaming_shrink_refuses_to_grow_or_misread_a_buffer() {
        let image = graded_alpha_image(8, 12);
        assert!(shrink_rgba_linear_area(image.as_raw(), (8, 12), (9, 12)).is_err());
        assert!(shrink_rgba_linear_area(image.as_raw(), (8, 12), (8, 13)).is_err());
        assert!(shrink_rgba_linear_area(image.as_raw(), (8, 12), (0, 6)).is_err());
        assert!(shrink_rgba_linear_area(&image.as_raw()[4..], (8, 12), (4, 6)).is_err());
    }

    #[test]
    fn opaque_resize_is_unchanged_by_the_alpha_fix() {
        let opaque = RgbaImage::from_fn(97, 143, |x, y| {
            image::Rgba([(x * 5) as u8, (y * 3) as u8, ((x ^ y) * 7) as u8, 255])
        });
        for (width, height) in [(48, 71), (31, 45), (96, 142), (97, 143), (13, 143), (1, 1)] {
            let expected = resize_with_double_alpha(&opaque, width, height);
            assert_eq!(
                resize_rgba_linear_box(&opaque, width, height).expect("resize"),
                expected,
                "{width}x{height}"
            );
            assert_eq!(
                resize_rgba_linear_box_owned(opaque.clone(), width, height).expect("resize"),
                expected,
                "owned {width}x{height}"
            );
        }
    }

    #[test]
    fn same_size_resize_is_unchanged_by_the_alpha_fix() {
        // A same-size resize never took the second alpha pass.
        let source = graded_alpha_image(97, 143);
        assert_eq!(
            resize_rgba_linear_box(&source, 97, 143).expect("resize"),
            resize_with_double_alpha(&source, 97, 143)
        );
    }

    #[test]
    fn transparent_pixels_contribute_no_colour() {
        // Left column fully transparent with bright red behind it, right
        // column opaque blue: the result is pure blue at half alpha.
        let split = RgbaImage::from_fn(4, 4, |x, _| {
            if x % 2 == 0 {
                image::Rgba([255, 0, 0, 0])
            } else {
                image::Rgba([0, 0, 255, 255])
            }
        });
        let resized = resize_rgba_linear_box(&split, 2, 2).expect("resize");
        for pixel in resized.pixels() {
            assert_eq!(pixel.0, [0, 0, 255, 128]);
        }

        // All transparent: zero colour and zero alpha, never NaN noise.
        let clear = RgbaImage::from_pixel(9, 7, image::Rgba([200, 100, 50, 0]));
        for (width, height) in [(3, 2), (4, 3), (9, 7)] {
            let resized = resize_rgba_linear_box(&clear, width, height).expect("resize");
            assert!(resized.pixels().all(|pixel| pixel.0 == [0, 0, 0, 0]));
        }
    }

    #[test]
    fn orientation_transform_rotates_image() {
        let mut image = RgbaImage::new(2, 1);
        image.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        image.put_pixel(1, 0, image::Rgba([0, 255, 0, 255]));

        let rotated = apply_orientation(DynamicImage::ImageRgba8(image), 6).to_rgba8();

        assert_eq!(rotated.dimensions(), (1, 2));
        assert_eq!(rotated.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(rotated.get_pixel(0, 1).0, [0, 255, 0, 255]);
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
                encode_avif(&source, BACKGROUND_AVIF_SPEED, BACKGROUND_AVIF_QUALITY)
                    .expect("background encode"),
                encode_avif(&source, AVIF_SPEED, AVIF_QUALITY).expect("poster encode"),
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
        use crate::media::images::jpeg_sampling::tests::{Coding, synthetic_jpeg};
        let refused = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
        let error = encode_proxy_jpeg(&refused, 7).expect_err("finer chroma is refused");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED)
        );

        let supported = synthetic_jpeg(7, 9, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive);
        artwork_pool(2)
            .expect("artwork pool")
            .install(|| encode_proxy_jpeg(&supported, 7))
            .expect("4:2:0 still encodes");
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

        // Exactly the limit passes the check; one more row does not.
        let check = |width, height, max_pixels| {
            refuse_oversized_dimensions(
                &jpeg_claiming(width, height),
                ImageFormat::Jpeg,
                max_pixels,
            )
        };
        assert!(check(10_000, 10_000, MAX_SOURCE_PIXELS).is_ok());
        assert!(check(10_000, 10_001, MAX_SOURCE_PIXELS).is_err());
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
        assert!(check(4_000, 4_000, MIN_SOURCE_PIXELS).is_ok());
        // A header the reader cannot parse is left to the decode, as before.
        assert!(
            refuse_oversized_dimensions(b"not an image", ImageFormat::Jpeg, MAX_SOURCE_PIXELS)
                .is_ok()
        );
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
        let refused = match decode_source_image(&bytes, ImageFormat::Png, 1_000) {
            Ok(_) => panic!("the decoder limit holds"),
            Err(refused) => refused,
        };
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
        );
        assert_eq!(
            refused.refusal_facts(),
            [scryer_application::RefusalFact::new(
                "maxPixels",
                "1000".to_string()
            )]
        );
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
            let decoded =
                decode_source_image(&encode_test_image(format), format, MIN_SOURCE_PIXELS)
                    .unwrap_or_else(|_| panic!("{format:?} under the floor decodes"));
            assert_eq!((decoded.width(), decoded.height()), (800, 1200));
        }
    }

    #[test]
    fn pipeline_decodes_supported_formats() {
        let processor = HttpTitleImageProcessor::new_for_tests(false);
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
            let bytes = encode_test_image(format);
            let processed = processor
                .process_bytes_for_tests(
                    TitleImageKind::Poster,
                    "https://example.com/poster",
                    &bytes,
                    Vec::new(),
                )
                .expect("supported image should decode");
            assert_eq!(processed.source_width, 800);
            assert_eq!(processed.source_height, 1200);
        }
    }
}
