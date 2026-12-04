//! CPU side of poster overlays: SVG rendering, compositing, encoding and the
//! output metadata marker. Nothing here touches the filesystem or the async
//! runtime.
//!
//! A poster is composed once, at the source's own pixel size. Every smaller
//! copy is then made from that composite with the artwork pipeline's linear
//! light box filter, so an overlaid poster is no softer than a plain one.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::sync::{Arc, PoisonError, RwLock};

use image::buffer::ConvertBuffer;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::{
    DynamicImage, ExtendedColorType, ImageBuffer, ImageEncoder, RgbImage, Rgba, RgbaImage,
};
use resvg::{tiny_skia, usvg};
use scryer_application::overlays::{
    MAX_PUSH_SIZE_STEPS, PUSH_SIZE_STEP_PERCENT, PosterOverlayRendered, PosterOverlayVariant,
    PushComposeSource, PushImageFormat, PushPixels, PushShape, fit_within, output_digest_of_pixels,
};
use scryer_application::{AppError, AppResult};

use super::template;
use crate::media::images::processor::{
    build_width_variant, decode_artwork, encode_artwork_avif, resize_rgba_linear_box_owned,
};

/// RGBA pixels borrowed from a buffer someone else keeps.
type RgbaView<'a> = ImageBuffer<Rgba<u8>, &'a [u8]>;

/// Inter Bold, SIL Open Font License 1.1: `assets/overlays/Inter-OFL.txt`.
static EMBEDDED_FONT: &[u8] = include_bytes!("../../../assets/overlays/Inter-Bold.ttf");
pub const EMBEDDED_FONT_FAMILY: &str = "Inter";
pub static BUILTIN_TEMPLATE: &str = include_str!("../../../assets/overlays/default.svg");
/// The default lifecycle countdown, a ribbon across the top-right corner,
/// drawn over templates that do not place one unless the overlay settings
/// choose another style or template for it.
pub static COUNTDOWN_TEMPLATE: &str = include_str!("../../../assets/overlays/countdown.svg");
/// The other built-in countdown styles.
pub static COUNTDOWN_CORNER_LEFT_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-corner-left.svg");
pub static COUNTDOWN_FLAG_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-flag.svg");
pub static COUNTDOWN_BOOKMARK_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-bookmark.svg");
pub static COUNTDOWN_BADGE_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-badge.svg");
/// The countdown for 16:9 episode title cards.
pub static COUNTDOWN_LANDSCAPE_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-landscape.svg");

/// Written as the EXIF image description of every pushed copy. Its presence
/// is how an overlaid poster is recognised and never treated as an original,
/// whatever format it is in.
pub const MARKER_PREFIX: &[u8] = b"scryer-overlay:";
const MARKER_VERSION: &str = "v1";

/// JPEG is only pushed to servers that take nothing else; 4:4:4, as the
/// encoder always writes.
const JPEG_QUALITY: u8 = 90;
/// Editor previews: 2:3 like the template viewBox, so element positions in
/// the editor line up with the image exactly.
pub const PREVIEW_WIDTH: u32 = 500;
pub const PREVIEW_HEIGHT: u32 = 750;

#[derive(Clone)]
pub struct OverlayRenderer {
    fontdb: Arc<usvg::fontdb::Database>,
    /// The portrait countdown template. Shared by every clone, so a change
    /// of the setting reaches renders already queued.
    countdown: Arc<RwLock<Arc<str>>>,
}

impl Default for OverlayRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayRenderer {
    /// Builds the font database from the embedded font only. Called once at
    /// startup; system fonts are never consulted.
    pub fn new() -> Self {
        let mut fontdb = usvg::fontdb::Database::new();
        fontdb.load_font_data(EMBEDDED_FONT.to_vec());
        fontdb.set_sans_serif_family(EMBEDDED_FONT_FAMILY);
        fontdb.set_serif_family(EMBEDDED_FONT_FAMILY);
        fontdb.set_monospace_family(EMBEDDED_FONT_FAMILY);
        fontdb.set_cursive_family(EMBEDDED_FONT_FAMILY);
        fontdb.set_fantasy_family(EMBEDDED_FONT_FAMILY);
        Self {
            fontdb: Arc::new(fontdb),
            countdown: Arc::new(RwLock::new(Arc::from(COUNTDOWN_TEMPLATE))),
        }
    }

    /// The portrait countdown template every render draws.
    pub fn countdown_template(&self) -> Arc<str> {
        self.countdown
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Draw `svg` as the portrait countdown from now on; `None` restores
    /// [`COUNTDOWN_TEMPLATE`].
    pub fn set_countdown_template(&self, svg: Option<&str>) {
        let svg: Arc<str> = Arc::from(svg.unwrap_or(COUNTDOWN_TEMPLATE));
        *self
            .countdown
            .write()
            .unwrap_or_else(PoisonError::into_inner) = svg;
    }

    fn options(&self) -> usvg::Options<'static> {
        usvg::Options {
            resources_dir: None,
            font_family: EMBEDDED_FONT_FAMILY.to_string(),
            fontdb: self.fontdb.clone(),
            // Templates may not reference images; refuse any that slip past
            // validation instead of resolving them.
            image_href_resolver: usvg::ImageHrefResolver {
                resolve_data: Box::new(|_, _, _| None),
                resolve_string: Box::new(|_, _| None),
            },
            ..usvg::Options::default()
        }
    }

    /// Validate a template end to end: contract rules, then that resvg can
    /// parse the result.
    pub fn validate(&self, svg: &str) -> AppResult<()> {
        template::validate(svg)?;
        let values = template::TEMPLATE_FIELDS
            .iter()
            .map(|field| (*field, String::new()))
            .collect::<BTreeMap<_, _>>();
        let options = self.options();
        let resolved = template::preprocess_measured(svg, &values, &FontMeasure::new(&options))?;
        usvg::Tree::from_str(&resolved, &options)
            .map(|_| ())
            .map_err(|error| {
                AppError::validation_refused(
                    scryer_application::overlays::reasons::TEMPLATE_INVALID,
                    format!("overlay template: {error}"),
                )
            })
    }

    /// The overlay drawn onto the original at the original's own size. The
    /// original is decoded the way the artwork pipeline decodes it.
    pub fn compose(
        &self,
        original: &[u8],
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<RgbaImage> {
        let mut base = decode_artwork(original)?;
        self.draw(&mut base, template_svg, values)?;
        Ok(base)
    }

    /// The copies the UI serves: AVIF at the poster pipeline's speed and
    /// quality, at full size and at the title poster's variant widths. With
    /// AVIF off, as in the artwork pipeline, nothing is built and the plain
    /// poster is served. The output hash identifies the composite's pixels.
    /// With `keep_push_base`, the composite is also returned fitted for
    /// pushing when a pushed copy can be drawn from it.
    pub fn render(
        &self,
        original: &[u8],
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
        avif_enabled: bool,
        keep_push_base: bool,
    ) -> AppResult<PosterOverlayRendered> {
        let composed = self.compose(original, template_svg, values)?;
        let output_hash =
            output_digest_of_pixels(composed.width(), composed.height(), composed.as_raw());
        let mut variants = Vec::new();
        if avif_enabled {
            for variant in PosterOverlayVariant::ALL {
                let width = variant.width().unwrap_or(composed.width());
                let record = build_width_variant(&composed, variant.file_stem(), width)?;
                variants.push((variant, record.bytes));
            }
        }
        // A template that draws the lifecycle fields itself draws them
        // differently on the pushed copy, so that copy starts over.
        let push_base = if keep_push_base && !template::uses_lifecycle_fields(template_svg) {
            Some(push_pixels(fitted_for_push(composed)?))
        } else {
            None
        };
        Ok(PosterOverlayRendered {
            variants,
            output_hash,
            push_base,
        })
    }

    /// A title poster to push, fitted within the portrait push bounds
    /// without enlarging it. From the original, the template is drawn at
    /// the source's own size; the countdown, when the template does not
    /// draw the lifecycle fields itself, is drawn after fitting, so a copy
    /// made from the overlay Scryer serves is the same image.
    pub fn compose_push(
        &self,
        source: PushComposeSource,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<PushPixels> {
        let mut base = match source {
            PushComposeSource::Original(original) => {
                let mut base = decode_artwork(&original)?;
                self.draw_layer(&mut base, template_svg, values)?;
                fitted_for_push(base)?
            }
            // Undated, the overlay is the copy: nothing to draw, nothing to copy.
            PushComposeSource::Overlay(pixels) if !dates_on_top(template_svg, values) => {
                return Ok(pixels);
            }
            PushComposeSource::Overlay(pixels) => owned_image(pixels)?,
        };
        if dates_on_top(template_svg, values) {
            self.draw_layer(&mut base, &self.countdown_template(), values)?;
        }
        Ok(push_pixels(base))
    }

    /// A dated title poster as Scryer shows it: the copy
    /// [`Self::compose_push`] makes from the original, made `width` wide
    /// when that is smaller, as JPEG. It is the pushed poster, only smaller.
    /// A request waits on it, and AVIF is encoded only on the artwork pool,
    /// behind a library's worth of renders, so it is never AVIF.
    pub fn render_dated_poster(
        &self,
        original: Vec<u8>,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
        width: Option<u32>,
    ) -> AppResult<(Vec<u8>, &'static str)> {
        let pushed = owned_image(self.compose_push(
            PushComposeSource::Original(original),
            template_svg,
            values,
        )?)?;
        let image = match width {
            Some(width) if width < pushed.width() => {
                let height = u64::from(pushed.height()) * u64::from(width)
                    / u64::from(pushed.width().max(1));
                let height = u32::try_from(height.max(1)).unwrap_or(1);
                resized(pushed, width, height)?
            }
            _ => pushed,
        };
        Ok((
            encode_image(&image, PushImageFormat::Jpeg, None)?,
            "image/jpeg",
        ))
    }

    /// A pushed title poster encoded as `format` with the marker. A copy
    /// above [`MAX_PUSH_BYTES`] is made smaller.
    pub fn encode_push(
        &self,
        pixels: &PushPixels,
        format: PushImageFormat,
        change_key: &str,
    ) -> AppResult<Vec<u8>> {
        // The pixels are shared with the other formats' copies: borrowed,
        // not copied.
        encode_push(
            pixel_view(pixels)?,
            PushShape::Portrait,
            format,
            Some(change_key),
            scryer_application::overlays::MAX_PUSH_BYTES,
        )
    }

    /// A countdown badge alone, drawn over a season poster or an episode
    /// title card at its own size, then fitted and encoded as
    /// [`Self::encode_push`] does. A portrait image gets the countdown
    /// template in use; a landscape one gets
    /// [`COUNTDOWN_LANDSCAPE_TEMPLATE`], one line that reads on a small card.
    pub fn render_badge_push(
        &self,
        original: &[u8],
        values: &BTreeMap<&'static str, String>,
        input_hash: &str,
        shape: PushShape,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        let mut base = decode_artwork(original)?;
        self.draw_layer(&mut base, &self.badge_template(shape), values)?;
        encode_push(
            base,
            shape,
            format,
            Some(input_hash),
            scryer_application::overlays::MAX_PUSH_BYTES,
        )
    }
}

/// True when `values` carry a deletion countdown.
fn is_dated(values: &BTreeMap<&'static str, String>) -> bool {
    values
        .get("lifecycle_days_left")
        .is_some_and(|days| !days.is_empty())
}

/// True when the built-in countdown is drawn over `template_svg`: the title
/// is dated and the template shows none of the lifecycle fields itself.
fn dates_on_top(template_svg: &str, values: &BTreeMap<&'static str, String>) -> bool {
    is_dated(values) && !template::uses_lifecycle_fields(template_svg)
}

/// The largest size of `width` x `height`'s shape that fits `bounds`. A
/// template is placed by its viewBox, so it draws the same at any size of
/// one shape; this one is the push size of the largest image of it.
fn filling_bounds(width: u32, height: u32, bounds: (u32, u32)) -> (u32, u32) {
    let (width, height) = (u64::from(width.max(1)), u64::from(height.max(1)));
    let (max_width, max_height) = (u64::from(bounds.0), u64::from(bounds.1));
    let (out_width, out_height) = if max_width * height <= max_height * width {
        (max_width, (height * max_width / width).max(1))
    } else {
        ((width * max_height / height).max(1), max_height)
    };
    (
        u32::try_from(out_width).unwrap_or(bounds.0),
        u32::try_from(out_height).unwrap_or(bounds.1),
    )
}

/// The pixmap's premultiplied pixels as straight RGBA.
fn demultiplied(pixmap: &tiny_skia::Pixmap) -> RgbaImage {
    let width = pixmap.width();
    let pixels = pixmap.pixels();
    RgbaImage::from_fn(width, pixmap.height(), |x, y| {
        let color = pixels[(y * width + x) as usize].demultiply();
        image::Rgba([color.red(), color.green(), color.blue(), color.alpha()])
    })
}

/// A PNG made for serving on request, not for keeping: fast compression.
fn encode_png_fast(image: &RgbaImage) -> AppResult<Vec<u8>> {
    let mut out = Vec::new();
    PngEncoder::new_with_quality(&mut out, CompressionType::Fast, PngFilter::Adaptive)
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|error| AppError::Repository(format!("failed to encode countdown: {error}")))?;
    Ok(out)
}

/// `image` fitted within the portrait push bounds, never enlarged.
fn fitted_for_push(image: RgbaImage) -> AppResult<RgbaImage> {
    let (width, height) = fit_within(image.width(), image.height(), PushShape::Portrait.bounds());
    resized(image, width, height)
}

fn push_pixels(image: RgbaImage) -> PushPixels {
    PushPixels {
        width: image.width(),
        height: image.height(),
        rgba: Arc::new(image.into_raw()),
    }
}

fn wrong_size() -> AppError {
    AppError::Repository("a composed poster has the wrong size".into())
}

/// The pixels to draw on, copied only when someone else still holds them.
fn owned_image(pixels: PushPixels) -> AppResult<RgbaImage> {
    let rgba = Arc::try_unwrap(pixels.rgba).unwrap_or_else(|shared| shared.as_ref().clone());
    RgbaImage::from_raw(pixels.width, pixels.height, rgba).ok_or_else(wrong_size)
}

fn pixel_view(pixels: &PushPixels) -> AppResult<RgbaView<'_>> {
    RgbaView::from_raw(pixels.width, pixels.height, pixels.rgba.as_slice()).ok_or_else(wrong_size)
}

/// Width, height and RGBA pixels, so two composites hash alike only when
/// they are the same image. The render hashes them without this copy.
#[cfg(test)]
pub(super) fn pixel_identity(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 + image.as_raw().len());
    bytes.extend_from_slice(&image.width().to_le_bytes());
    bytes.extend_from_slice(&image.height().to_le_bytes());
    bytes.extend_from_slice(image.as_raw());
    bytes
}

/// Fit `image` within `shape`, encode it as `format`, and while the result is
/// over `max_bytes`, shrink each edge to [`PUSH_SIZE_STEP_PERCENT`] and encode
/// again, at most [`MAX_PUSH_SIZE_STEPS`] times. The format never changes.
pub(crate) fn encode_push<C: std::ops::Deref<Target = [u8]>>(
    image: ImageBuffer<Rgba<u8>, C>,
    shape: PushShape,
    format: PushImageFormat,
    marker: Option<&str>,
    max_bytes: usize,
) -> AppResult<Vec<u8>> {
    let (width, height) = fit_within(image.width(), image.height(), shape.bounds());
    let mut image = if image.dimensions() == (width, height) {
        PushImage::Source(image)
    } else {
        PushImage::Resized(resize_rgba_linear_box_owned(image, width, height)?)
    };
    let mut steps = 0;
    loop {
        let bytes = image.encode(format, marker)?;
        let (width, height) = image.dimensions();
        if bytes.len() <= max_bytes {
            return Ok(bytes);
        }
        if steps == MAX_PUSH_SIZE_STEPS {
            return Err(AppError::validation_refused(
                scryer_application::overlays::reasons::PUSH_IMAGE_TOO_LARGE,
                format!(
                    "the poster is {} bytes at {width}x{height}, over the {max_bytes} bytes a pushed poster may have",
                    bytes.len(),
                ),
            ));
        }
        steps += 1;
        let width = (width * PUSH_SIZE_STEP_PERCENT / 100).max(1);
        let height = (height * PUSH_SIZE_STEP_PERCENT / 100).max(1);
        image = PushImage::Resized(image.resized(width, height)?);
    }
}

/// A pushed copy's pixels: the ones given, until they are shrunk.
enum PushImage<C> {
    Source(ImageBuffer<Rgba<u8>, C>),
    Resized(RgbaImage),
}

impl<C: std::ops::Deref<Target = [u8]>> PushImage<C> {
    fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::Source(image) => image.dimensions(),
            Self::Resized(image) => image.dimensions(),
        }
    }

    fn encode(&self, format: PushImageFormat, marker: Option<&str>) -> AppResult<Vec<u8>> {
        match self {
            Self::Source(image) => encode_image(image, format, marker),
            Self::Resized(image) => encode_image(image, format, marker),
        }
    }

    /// At `width` x `height`, dropping these pixels before resizing.
    fn resized(self, width: u32, height: u32) -> AppResult<RgbaImage> {
        match self {
            Self::Source(image) => resize_rgba_linear_box_owned(image, width, height),
            Self::Resized(image) => resized(image, width, height),
        }
    }
}

/// `image` at `width` x `height` through the pipeline's linear light box
/// filter, or unchanged when already that size. `image` is dropped before
/// the resize, so it is not held alongside the resize's buffers.
fn resized(image: RgbaImage, width: u32, height: u32) -> AppResult<RgbaImage> {
    if image.dimensions() == (width, height) {
        Ok(image)
    } else {
        resize_rgba_linear_box_owned(image, width, height)
    }
}

/// Encode `image` as `format`, with the marker when given. WebP is always
/// lossless (VP8L); PNG is lossless at the encoder's high compression with
/// adaptive filtering. Both keep alpha; JPEG drops it.
pub(crate) fn encode_image<C: std::ops::Deref<Target = [u8]>>(
    image: &ImageBuffer<Rgba<u8>, C>,
    format: PushImageFormat,
    marker: Option<&str>,
) -> AppResult<Vec<u8>> {
    let exif = marker.map(marker_exif);
    let failed = |error: image::ImageError| {
        AppError::Repository(format!(
            "failed to encode poster as {}: {error}",
            format.as_str()
        ))
    };
    let unsupported = |error: image::error::UnsupportedError| {
        AppError::Repository(format!("failed to attach the poster marker: {error}"))
    };
    let mut out = Vec::new();
    match format {
        PushImageFormat::Avif => {
            return encode_artwork_avif(image, exif);
        }
        PushImageFormat::WebpLossless => {
            let mut encoder = WebPEncoder::new_lossless(&mut out);
            if let Some(exif) = exif {
                encoder.set_exif_metadata(exif).map_err(unsupported)?;
            }
            encoder
                .write_image(
                    image.as_raw(),
                    image.width(),
                    image.height(),
                    ExtendedColorType::Rgba8,
                )
                .map_err(failed)?;
        }
        PushImageFormat::Png => {
            let mut encoder =
                PngEncoder::new_with_quality(&mut out, CompressionType::Best, PngFilter::Adaptive);
            if let Some(exif) = exif {
                encoder.set_exif_metadata(exif).map_err(unsupported)?;
            }
            encoder
                .write_image(
                    image.as_raw(),
                    image.width(),
                    image.height(),
                    ExtendedColorType::Rgba8,
                )
                .map_err(failed)?;
        }
        PushImageFormat::Jpeg => {
            let rgb: RgbImage = image.convert();
            let mut encoder = JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
            if let Some(exif) = exif {
                encoder.set_exif_metadata(exif).map_err(unsupported)?;
            }
            encoder
                .write_image(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    ExtendedColorType::Rgb8,
                )
                .map_err(failed)?;
        }
    }
    Ok(out)
}

impl OverlayRenderer {
    /// Draw a template onto `base` in place, then the countdown template
    /// when the title has a deletion date and the template shows none of
    /// the lifecycle fields itself.
    fn draw(
        &self,
        base: &mut RgbaImage,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<()> {
        self.draw_layer(base, template_svg, values)?;
        if dates_on_top(template_svg, values) {
            self.draw_layer(base, &self.countdown_template(), values)?;
        }
        Ok(())
    }

    fn draw_layer(
        &self,
        base: &mut RgbaImage,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<()> {
        let (width, height) = base.dimensions();
        let mut pixmap = tiny_skia::Pixmap::new(width, height)
            .ok_or_else(|| AppError::Validation("poster has invalid dimensions".into()))?;
        self.render_layer(&mut pixmap, template_svg, values)?;
        composite(base, &pixmap);
        Ok(())
    }

    /// Draw one template over whatever `pixmap` already holds.
    fn render_layer(
        &self,
        pixmap: &mut tiny_skia::Pixmap,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<()> {
        let options = self.options();
        let resolved =
            template::preprocess_measured(template_svg, values, &FontMeasure::new(&options))?;
        let tree = usvg::Tree::from_str(&resolved, &options).map_err(|error| {
            AppError::validation_refused(
                scryer_application::overlays::reasons::TEMPLATE_INVALID,
                format!("overlay template: {error}"),
            )
        })?;
        let (width, height) = (pixmap.width(), pixmap.height());
        resvg::render(
            &tree,
            fit_transform(tree.size(), width, height),
            &mut pixmap.as_mut(),
        );
        Ok(())
    }

    /// The template alone at `PREVIEW_WIDTH` x `PREVIEW_HEIGHT`, as a PNG
    /// with a transparent background, for the editor to show over a poster
    /// image the browser already has. Carries no marker; never stored.
    pub fn render_preview_layer(
        &self,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Vec<u8>> {
        template::validate(template_svg)?;
        let mut pixmap = tiny_skia::Pixmap::new(PREVIEW_WIDTH, PREVIEW_HEIGHT)
            .ok_or_else(|| AppError::Validation("preview has invalid dimensions".into()))?;
        self.render_layer(&mut pixmap, template_svg, values)?;
        if dates_on_top(template_svg, values) {
            self.render_layer(&mut pixmap, &self.countdown_template(), values)?;
        }
        encode_image(&demultiplied(&pixmap), PushImageFormat::Png, None)
    }

    /// The countdown template for a badge of `shape`: the portrait one in
    /// use, or the built-in landscape one.
    fn badge_template(&self, shape: PushShape) -> Arc<str> {
        match shape {
            PushShape::Portrait => self.countdown_template(),
            PushShape::Landscape => Arc::from(COUNTDOWN_LANDSCAPE_TEMPLATE),
        }
    }

    /// The countdown a badge of `shape` gets, alone on a transparent PNG of
    /// the shape's push size for an image of `width` x `height`. Laid over
    /// that image scaled to the same box, it is the badge a server is sent.
    pub fn render_countdown_layer(
        &self,
        shape: PushShape,
        width: u32,
        height: u32,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Vec<u8>> {
        let (width, height) = filling_bounds(width, height, shape.bounds());
        let mut pixmap = tiny_skia::Pixmap::new(width, height)
            .ok_or_else(|| AppError::Validation("countdown has invalid dimensions".into()))?;
        self.render_layer(&mut pixmap, &self.badge_template(shape), values)?;
        encode_png_fast(&demultiplied(&pixmap))
    }

    /// Render a template for the editor at `PREVIEW_WIDTH` x
    /// `PREVIEW_HEIGHT`. The background is cropped to fill; an unreadable or
    /// absent one falls back to a neutral placeholder. The JPEG carries no
    /// marker because it is never stored.
    pub fn render_preview(
        &self,
        background: Option<&[u8]>,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Vec<u8>> {
        template::validate(template_svg)?;
        let mut base = background
            .and_then(|bytes| decode_artwork(bytes).ok())
            .map(|image| {
                DynamicImage::ImageRgba8(image)
                    .resize_to_fill(PREVIEW_WIDTH, PREVIEW_HEIGHT, FilterType::Triangle)
                    .to_rgba8()
            })
            .unwrap_or_else(placeholder_poster);
        self.draw(&mut base, template_svg, values)?;
        encode_image(&base, PushImageFormat::Jpeg, None)
    }
}

/// Collection posters are drawn at this size, the 2:3 shape of a poster.
pub const COLLECTION_POSTER_WIDTH: u32 = 1000;
pub const COLLECTION_POSTER_HEIGHT: u32 = 1500;

impl OverlayRenderer {
    /// A collection poster: `background` with a soft glow at its centre,
    /// the bundled `logo` in the upper half and `text` fitted into the
    /// lower third, encoded as `format`. It carries no marker: Plex's
    /// collection thumb tells whether it is still the one uploaded.
    pub fn render_collection_poster(
        &self,
        background: [u8; 3],
        logo: Option<&str>,
        custom_logo: Option<&[u8]>,
        text: &str,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        let mut base = glow_background(background);
        // An uploaded logo takes the place of the bundled one.
        let logo = if let Some(bytes) = custom_logo {
            place_custom_logo(&mut base, bytes)?;
            None
        } else {
            logo
        };
        let logo = logo
            .filter(|name| template::LOGOS.iter().any(|(logo, _)| logo == name))
            .map(|name| {
                format!(
                    r##"<use href="#{}{name}" x="150" y="330" width="700" height="460"/>"##,
                    template::LOGO_ID_PREFIX
                )
            })
            .unwrap_or_default();
        // Braces would read as placeholders; the label is plain text.
        let label = text.replace(['{', '}'], "");
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {COLLECTION_POSTER_WIDTH} {COLLECTION_POSTER_HEIGHT}" data-scryer-version="1">{logo}<text x="500" y="0" text-anchor="middle" font-weight="700" font-size="150" fill="#ffffff" data-scryer-fit="70 1020 860 300" data-scryer-fit-lines="2">{}</text></svg>"##,
            quick_xml::escape::escape(label.trim())
        );
        self.draw(&mut base, &svg, &BTreeMap::new())?;
        encode_push(
            base,
            PushShape::Portrait,
            format,
            None,
            scryer_application::overlays::MAX_PUSH_BYTES,
        )
    }
}

/// Where a collection poster's logo goes: `x y width height`.
const LOGO_BOX: (u32, u32, u32, u32) = (150, 330, 700, 460);
/// Uploaded logos are kept no larger than this on their long side.
pub const MAX_COLLECTION_LOGO_DIMENSION: u32 = 1400;

/// Scale an uploaded logo into the logo box, keeping its shape, and blend it
/// centred onto `base`.
fn place_custom_logo(base: &mut RgbaImage, bytes: &[u8]) -> AppResult<()> {
    let (x, y, width, height) = LOGO_BOX;
    let logo = DynamicImage::ImageRgba8(decode_artwork(bytes)?)
        .resize(width, height, FilterType::Lanczos3)
        .to_rgba8();
    let left = x + (width - logo.width()) / 2;
    let top = y + (height - logo.height()) / 2;
    image::imageops::overlay(base, &logo, i64::from(left), i64::from(top));
    Ok(())
}

/// An uploaded logo checked and stored as PNG: PNG, JPEG or WebP only,
/// decoded within the usual limits and shrunk to at most
/// `MAX_COLLECTION_LOGO_DIMENSION` on its long side.
pub fn normalize_collection_logo(bytes: &[u8]) -> AppResult<Vec<u8>> {
    let format = image::guess_format(bytes).map_err(|_| {
        AppError::validation_refused(
            scryer_application::overlays::reasons::COLLECTION_LOGO_UNSUPPORTED,
            "the logo is not an image Scryer can read",
        )
    })?;
    if !matches!(
        format,
        image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP
    ) {
        return Err(AppError::validation_refused(
            scryer_application::overlays::reasons::COLLECTION_LOGO_UNSUPPORTED,
            "logos may be PNG, JPEG or WebP images",
        ));
    }
    let mut image = DynamicImage::ImageRgba8(decode_artwork(bytes)?);
    if image.width().max(image.height()) > MAX_COLLECTION_LOGO_DIMENSION {
        image = image.resize(
            MAX_COLLECTION_LOGO_DIMENSION,
            MAX_COLLECTION_LOGO_DIMENSION,
            FilterType::Lanczos3,
        );
    }
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|error| AppError::Repository(format!("could not store the logo: {error}")))?;
    Ok(png)
}

/// `color` lit from just above the centre and darkening towards the edges.
fn glow_background(color: [u8; 3]) -> RgbaImage {
    let (width, height) = (COLLECTION_POSTER_WIDTH, COLLECTION_POSTER_HEIGHT);
    let (cx, cy) = (width as f32 / 2.0, height as f32 * 0.42);
    let reach = (cx * cx + cy.max(height as f32 - cy).powi(2)).sqrt();
    RgbaImage::from_fn(width, height, |x, y| {
        let distance = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / reach;
        // 1.25x brighter at the centre, 0.55x at the far corners.
        let light = 1.25 - 0.7 * distance.clamp(0.0, 1.0);
        let channel = |value: u8| (f32::from(value) * light).round().clamp(0.0, 255.0) as u8;
        image::Rgba([channel(color[0]), channel(color[1]), channel(color[2]), 255])
    })
}

/// Neutral slate gradient standing in for a poster.
/// Measures text with the embedded font, by laying it out the way the
/// renderer will. Each word is measured once per render.
struct FontMeasure<'a> {
    options: &'a usvg::Options<'static>,
    cache: std::cell::RefCell<std::collections::HashMap<String, f64>>,
}

impl<'a> FontMeasure<'a> {
    fn new(options: &'a usvg::Options<'static>) -> Self {
        Self {
            options,
            cache: std::cell::RefCell::new(std::collections::HashMap::new()),
        }
    }
}

impl template::TextMeasure for FontMeasure<'_> {
    fn width_at_100(&self, text: &str) -> f64 {
        if let Some(width) = self.cache.borrow().get(text) {
            return *width;
        }
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100000" height="400"><text x="0" y="200" font-family="{EMBEDDED_FONT_FAMILY}" font-weight="700" font-size="100">{}</text></svg>"#,
            quick_xml::escape::escape(text)
        );
        let width = usvg::Tree::from_str(&svg, self.options)
            .map(|tree| f64::from(tree.root().abs_bounding_box().width()))
            .unwrap_or_else(|_| template::ApproximateMeasure.width_at_100(text));
        self.cache.borrow_mut().insert(text.to_string(), width);
        width
    }
}

fn placeholder_poster() -> RgbaImage {
    const TOP: [f32; 3] = [58.0, 68.0, 92.0];
    const BOTTOM: [f32; 3] = [16.0, 19.0, 28.0];
    RgbaImage::from_fn(PREVIEW_WIDTH, PREVIEW_HEIGHT, |_, y| {
        let t = y as f32 / (PREVIEW_HEIGHT - 1) as f32;
        let channel = |index: usize| (TOP[index] + (BOTTOM[index] - TOP[index]) * t).round() as u8;
        image::Rgba([channel(0), channel(1), channel(2), 255])
    })
}

/// Uniform scale that fits the template's viewBox inside the poster,
/// centred (SVG `xMidYMid meet`).
fn fit_transform(size: usvg::Size, width: u32, height: u32) -> tiny_skia::Transform {
    let scale = (width as f32 / size.width()).min(height as f32 / size.height());
    let tx = (width as f32 - size.width() * scale) / 2.0;
    let ty = (height as f32 - size.height() * scale) / 2.0;
    tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, tx, ty)
}

/// Source-over blend of the rendered overlay onto the poster.
fn composite(base: &mut RgbaImage, overlay: &tiny_skia::Pixmap) {
    for (pixel, over) in base.pixels_mut().zip(overlay.pixels()) {
        let alpha = u32::from(over.alpha());
        if alpha == 0 {
            continue;
        }
        let inverse = 255 - alpha;
        // Overlay channels are premultiplied, so only the base is scaled.
        let blend = |under: u8, over: u8| -> u8 {
            ((u32::from(over) * 255 + u32::from(under) * inverse + 127) / 255).min(255) as u8
        };
        pixel.0[0] = blend(pixel.0[0], over.red());
        pixel.0[1] = blend(pixel.0[1], over.green());
        pixel.0[2] = blend(pixel.0[2], over.blue());
        pixel.0[3] = 255;
    }
}

/// A minimal little-endian TIFF block holding one tag, the image
/// description `scryer-overlay:v1:{input_hash}`. Every pushed format carries
/// it as its EXIF metadata.
fn marker_exif(input_hash: &str) -> Vec<u8> {
    let mut text = MARKER_PREFIX.to_vec();
    text.extend_from_slice(MARKER_VERSION.as_bytes());
    text.push(b':');
    text.extend_from_slice(input_hash.as_bytes());
    description_exif(&text)
}

/// A minimal little-endian TIFF block whose only tag is the image
/// description `text`.
pub(crate) fn description_exif(text: &[u8]) -> Vec<u8> {
    let mut text = text.to_vec();
    text.push(0);
    // Header (8) + entry count (2) + one entry (12) + next-IFD offset (4).
    const VALUE_OFFSET: u32 = 26;
    let mut tiff = Vec::with_capacity(VALUE_OFFSET as usize + text.len());
    tiff.extend_from_slice(b"II*\0");
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x010Eu16.to_le_bytes()); // ImageDescription
    tiff.extend_from_slice(&2u16.to_le_bytes()); // ASCII
    tiff.extend_from_slice(&(text.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&VALUE_OFFSET.to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    tiff.extend_from_slice(&text);
    tiff
}

/// The marker text in an image's EXIF image description, if it has one.
fn marker_text(bytes: &[u8]) -> Option<Vec<u8>> {
    let exif = exif::Reader::new()
        .read_from_container(&mut Cursor::new(bytes))
        .ok()?;
    let field = exif.get_field(exif::Tag::ImageDescription, exif::In::PRIMARY)?;
    let exif::Value::Ascii(parts) = &field.value else {
        return None;
    };
    parts
        .iter()
        .find(|part| part.starts_with(MARKER_PREFIX))
        .map(|part| part[MARKER_PREFIX.len()..].to_vec())
}

/// Write the marker into an image that has none, re-encoding it in the same
/// format. Tests use it to stand in for an overlaid poster.
pub fn add_marker(bytes: Vec<u8>, input_hash: &str) -> AppResult<Vec<u8>> {
    let format = match image::guess_format(&bytes) {
        Ok(image::ImageFormat::WebP) => PushImageFormat::WebpLossless,
        Ok(image::ImageFormat::Png) => PushImageFormat::Png,
        Ok(image::ImageFormat::Avif) => PushImageFormat::Avif,
        _ => PushImageFormat::Jpeg,
    };
    encode_image(&decode_artwork(&bytes)?, format, Some(input_hash))
}

/// True when `bytes` is an image carrying the overlay marker, in any format
/// that holds EXIF: JPEG, PNG, WebP or AVIF.
pub fn has_marker(bytes: &[u8]) -> bool {
    marker_text(bytes).is_some()
}

/// The input hash recorded in an image's marker, if any.
pub fn marker_input_hash(bytes: &[u8]) -> Option<String> {
    let rest = String::from_utf8(marker_text(bytes)?).ok()?;
    rest.strip_prefix(MARKER_VERSION)
        .and_then(|rest| rest.strip_prefix(':'))
        .map(str::to_string)
}
