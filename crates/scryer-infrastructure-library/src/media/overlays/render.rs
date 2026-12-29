//! CPU side of poster overlays: SVG rendering, compositing, encoding and the
//! output metadata marker. Nothing here touches the filesystem or the async
//! runtime.
//!
//! A poster is drawn once, on a canvas holding its master at the master's
//! own pixel size: the master is decoded straight into the canvas and the
//! template is drawn over it in place. Every copy is then encoded from that
//! one buffer, the smaller ones shrunk out of it into small buffers by the
//! artwork resize, so an overlaid poster is no softer than a plain one.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex, PoisonError};

use resvg::{tiny_skia, usvg};
use scryer_application::host_tier::host_tier;
use scryer_application::overlays::{
    MAX_PUSH_SIZE_STEPS, OverlayTemplateShape, PUSH_SIZE_STEP_PERCENT, PosterOverlayRendered,
    PosterOverlayVariant, PushComposeSource, PushImageFormat, PushPixels, PushShape, fit_within,
    output_digest_of_pixels,
};
use scryer_application::{AppError, AppResult, TitleImageVariantSpec};

use super::template;
use crate::media::images::encode_policy::{
    COLLECTION_LOGO_PNG_COMPRESSION, OVERLAY_MASTER_AVIF_QUALITY, OVERLAY_MASTER_AVIF_SPEED,
    PUSHED_PNG_COMPRESSION, PUSHED_WEBP_CHROMA, PUSHED_WEBP_QUALITY, TEMPLATE_PREVIEW_WEBP_CHROMA,
    TEMPLATE_PREVIEW_WEBP_QUALITY, poster_avif,
};
use crate::media::images::pixels::{self, artwork_error, load_premultiplied};
use crate::media::images::raster::codec::webp;
use crate::media::images::raster::png::encode_png_with;
use crate::media::images::raster::{Rgba8, Rgba8View, alpha, artwork};
use crate::media::images::sniff::{ImageFormat, sniff};

/// Inter Bold, SIL Open Font License 1.1: `assets/overlays/Inter-OFL.txt`.
static EMBEDDED_FONT: &[u8] = include_bytes!("../../../assets/overlays/Inter-Bold.ttf");
pub const EMBEDDED_FONT_FAMILY: &str = "Inter";
/// The SVG the default poster template ships with, and is stored with the
/// first time overlays start.
pub static POSTER_SHIPPED_TEMPLATE: &str = include_str!("../../../assets/overlays/default.svg");
/// The default lifecycle countdown, a ribbon across the top-right corner,
/// drawn over a poster whose template places none and chooses this style.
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
/// The countdown styles for 16:9 episode title cards: the default one, a
/// band along the bottom, then the landscape forms of the other styles.
pub static COUNTDOWN_LANDSCAPE_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-landscape.svg");
pub static COUNTDOWN_LANDSCAPE_CORNER_LEFT_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-landscape-corner-left.svg");
pub static COUNTDOWN_LANDSCAPE_FLAG_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-landscape-flag.svg");
pub static COUNTDOWN_LANDSCAPE_BOOKMARK_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-landscape-bookmark.svg");
pub static COUNTDOWN_LANDSCAPE_BADGE_TEMPLATE: &str =
    include_str!("../../../assets/overlays/countdown-landscape-badge.svg");

/// Written as the EXIF image description of every pushed copy. Its presence
/// is how an overlaid poster is recognised and never treated as an original,
/// whatever format it is in.
pub const MARKER_PREFIX: &[u8] = b"scryer-overlay:";
const MARKER_VERSION: &str = "v1";

/// A title's poster master is kept no larger than this, shape kept, never
/// enlarged.
pub const MASTER_BOUNDS: (u32, u32) = (1000, 1500);
/// Editor previews: 2:3 like the template viewBox, so element positions in
/// the editor line up with the image exactly.
pub const PREVIEW_WIDTH: u32 = 500;
pub const PREVIEW_HEIGHT: u32 = 750;
/// Episode template previews: 16:9 like the episode template viewBox.
pub const EPISODE_PREVIEW_WIDTH: u32 = 640;
pub const EPISODE_PREVIEW_HEIGHT: u32 = 360;

#[derive(Clone)]
pub struct OverlayRenderer {
    /// Text widths in the embedded font, shared by every render and clone:
    /// a width depends only on the text, so each word is laid out once.
    widths: Arc<Mutex<HashMap<String, f64>>>,
}

impl Default for OverlayRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayRenderer {
    /// Text is drawn with the embedded font only; system fonts are never
    /// consulted.
    pub fn new() -> Self {
        Self {
            widths: Arc::default(),
        }
    }

    fn options(&self) -> usvg::Options {
        usvg::Options {
            resources_dir: None,
            font_family: EMBEDDED_FONT_FAMILY.to_string(),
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
        let resolved =
            template::preprocess_measured(svg, &values, &FontMeasure::new(&options, &self.widths))?;
        parse_tree(&resolved, &options)
            .map(|_| ())
            .map_err(|error| {
                AppError::validation_refused(
                    scryer_application::overlays::reasons::OverlayReason::TemplateInvalid,
                    format!("overlay template: {error}"),
                )
            })
    }

    /// The overlay drawn onto the original at the original's own size, as
    /// straight RGBA, with `countdown_svg` on top when the values carry a
    /// date the template does not show itself. The original is decoded the
    /// way the artwork pipeline decodes it, straight into the canvas the
    /// template is drawn on; that canvas becomes the result without a copy.
    pub fn compose(
        &self,
        original: &[u8],
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Rgba8> {
        let mut canvas = Canvas::decode(original)?;
        self.draw(&mut canvas.pixmap, template_svg, countdown_svg, values)?;
        canvas.into_image()
    }

    /// The copies the UI serves: AVIF at the poster pipeline's speed and
    /// quality, at full size and at the title poster's variant widths. The
    /// output hash identifies the composite's pixels, countdown included.
    /// With `keep_push_base`, the composite is also returned fitted for
    /// pushing: the pushed copy is the same image.
    ///
    /// The composite is the only full-size buffer: each smaller copy is
    /// encoded from a small buffer shrunk out of it, then the full-size copy
    /// from it as it is; the push base takes it over, and without one the
    /// full-size encode frees it once read.
    pub fn render(
        &self,
        original: &[u8],
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
        keep_push_base: bool,
    ) -> AppResult<PosterOverlayRendered> {
        let composed = self.compose(original, template_svg, countdown_svg, values)?;
        let output_hash =
            output_digest_of_pixels(composed.width(), composed.height(), composed.as_bytes());
        let encode_variants = |composed: Cow<'_, Rgba8>| -> AppResult<_> {
            let specs: Vec<TitleImageVariantSpec> = PosterOverlayVariant::ALL
                .into_iter()
                .map(|variant| TitleImageVariantSpec {
                    variant_key: variant.file_stem().to_string(),
                    width: variant.width().unwrap_or(composed.width()),
                })
                .collect();
            let (speed, quality) = poster_avif(host_tier());
            let records = pixels::build_width_variants(composed, &specs, speed, quality)?;
            Ok(PosterOverlayVariant::ALL
                .into_iter()
                .zip(records)
                .map(|(variant, record)| (variant, record.bytes))
                .collect())
        };
        // Without a push base the full-size encode takes the composite over
        // and frees it once read.
        let (variants, push_base) = if keep_push_base {
            let variants = encode_variants(Cow::Borrowed(&composed))?;
            (variants, Some(push_pixels(fitted_for_push(composed)?)))
        } else {
            (encode_variants(Cow::Owned(composed))?, None)
        };
        Ok(PosterOverlayRendered {
            variants,
            output_hash,
            push_base,
        })
    }

    /// A title poster to push, fitted within the portrait push bounds
    /// without enlarging it. From the original, it is drawn as
    /// [`Self::compose`] draws the overlay Scryer serves, countdown
    /// included, then fitted; that overlay, already fitted, is pushed as it
    /// is. Either way the pushed copy is the image Scryer shows.
    pub fn compose_push(
        &self,
        source: PushComposeSource,
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<PushPixels> {
        match source {
            PushComposeSource::Original(original) => Ok(push_pixels(fitted_for_push(
                self.compose(&original, template_svg, countdown_svg, values)?,
            )?)),
            // The overlay is the copy: nothing to draw, nothing to copy.
            PushComposeSource::Overlay(pixels) => Ok(pixels),
        }
    }

    /// A title's master as the plain poster a server gets back: fitted
    /// within the portrait push bounds and encoded as `format`, with no
    /// marker, made smaller while too large to send.
    pub fn encode_original(&self, master: &[u8], format: PushImageFormat) -> AppResult<Vec<u8>> {
        encode_push(
            PushImage::Owned(pixels::load(master)?.1),
            PushShape::Portrait,
            format,
            None,
            scryer_application::overlays::MAX_PUSH_BYTES,
        )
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
            PushImage::Borrowed(pixel_view(pixels)?),
            PushShape::Portrait,
            format,
            Some(change_key),
            scryer_application::overlays::MAX_PUSH_BYTES,
        )
    }

    /// A countdown badge, drawn over a season poster or an episode title
    /// card at its own size, then fitted and encoded as
    /// [`Self::encode_push`] does. With `template`, that template is drawn
    /// first and the countdown only where it shows no lifecycle field
    /// itself, so an episode master gets its overlay and countdown in one
    /// pass and one encode. `countdown_svg` is the countdown drawn: the
    /// poster template's one on a portrait image, the landscape form of
    /// the episode template's one on a landscape one. Dated values without it are refused.
    #[allow(clippy::too_many_arguments)]
    pub fn render_badge_push(
        &self,
        original: &[u8],
        template: Option<&str>,
        countdown_svg: Option<&str>,
        values: &BTreeMap<&'static str, String>,
        input_hash: Option<&str>,
        shape: PushShape,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        let mut canvas = Canvas::decode(original)?;
        let countdown = match template {
            Some(template_svg) => {
                self.render_layer(&mut canvas.pixmap, template_svg, values)?;
                dates_on_top(template_svg, values)
            }
            None => is_dated(values),
        };
        // Undated, the image is only fitted and encoded with the marker.
        if countdown {
            let countdown_svg = countdown_svg.ok_or_else(|| {
                AppError::Repository("a dated badge has no countdown template".into())
            })?;
            self.render_layer(&mut canvas.pixmap, countdown_svg, values)?;
        }
        encode_push(
            PushImage::Owned(canvas.into_image()?),
            shape,
            format,
            input_hash,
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

/// The pixmap's premultiplied pixels as straight RGBA.
fn demultiplied(pixmap: &tiny_skia::Pixmap) -> AppResult<Rgba8> {
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    Rgba8::from_vec(pixmap.width(), pixmap.height(), rgba).ok_or_else(wrong_size)
}

/// `image` fitted within the portrait push bounds, never enlarged.
fn fitted_for_push(image: Rgba8) -> AppResult<Rgba8> {
    let (width, height) = fit_within(image.width(), image.height(), PushShape::Portrait.bounds());
    resized(image, width, height)
}

fn push_pixels(image: Rgba8) -> PushPixels {
    PushPixels {
        width: image.width(),
        height: image.height(),
        rgba: Arc::new(image.into_vec()),
    }
}

fn wrong_size() -> AppError {
    AppError::Repository("a composed poster has the wrong size".into())
}

/// Premultiplied pixels a template is drawn on, and whether any is not
/// opaque. Drawing keeps an opaque canvas opaque, so its bytes are straight
/// RGBA as they are.
struct Canvas {
    pixmap: tiny_skia::Pixmap,
    has_alpha: bool,
}

impl Canvas {
    /// Artwork decoded straight into a canvas.
    fn decode(bytes: &[u8]) -> AppResult<Self> {
        let artwork = load_premultiplied(bytes)?;
        Self::from_premultiplied(
            artwork.width,
            artwork.height,
            artwork.rgba,
            artwork.has_alpha,
        )
    }

    /// Straight RGBA taken over as a canvas, multiplied in place when it is
    /// not opaque.
    fn from_image(image: Rgba8) -> AppResult<Self> {
        let (width, height) = (image.width(), image.height());
        let has_alpha = !image.is_opaque();
        let mut rgba = image.into_vec();
        if has_alpha {
            alpha::premultiply(&mut rgba);
        }
        Self::from_premultiplied(width, height, rgba, has_alpha)
    }

    fn from_premultiplied(
        width: u32,
        height: u32,
        rgba: Vec<u8>,
        has_alpha: bool,
    ) -> AppResult<Self> {
        let pixmap = tiny_skia::IntSize::from_wh(width, height)
            .and_then(|size| tiny_skia::Pixmap::from_vec(rgba, size))
            .ok_or_else(|| AppError::Validation("poster has invalid dimensions".into()))?;
        Ok(Self { pixmap, has_alpha })
    }

    /// The drawn canvas as straight RGBA, in the canvas's own buffer.
    fn into_image(self) -> AppResult<Rgba8> {
        let (width, height) = (self.pixmap.width(), self.pixmap.height());
        let mut rgba = self.pixmap.take();
        if self.has_alpha {
            alpha::demultiply(&mut rgba);
        }
        Rgba8::from_vec(width, height, rgba).ok_or_else(wrong_size)
    }
}

/// A poster master: `source` decoded as the artwork pipeline decodes it,
/// fitted within [`MASTER_BOUNDS`] without enlarging it, and encoded as
/// AVIF at the master's speed and the poster quality, with no metadata. Runs
/// on an artwork worker. An owned `source` is freed before the encode.
pub fn encode_master(source: impl AsRef<[u8]>) -> AppResult<Vec<u8>> {
    pixels::encode_fitted_avif(
        source,
        |(width, height)| fit_within(width, height, MASTER_BOUNDS),
        OVERLAY_MASTER_AVIF_SPEED,
        OVERLAY_MASTER_AVIF_QUALITY,
    )
}

fn pixel_view(pixels: &PushPixels) -> AppResult<Rgba8View<'_>> {
    Rgba8View::new(pixels.width, pixels.height, pixels.rgba.as_slice()).ok_or_else(wrong_size)
}

/// Width, height and RGBA pixels, so two composites hash alike only when
/// they are the same image. The render hashes them without this copy.
#[cfg(test)]
pub(super) fn pixel_identity(image: &Rgba8) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 + image.as_bytes().len());
    bytes.extend_from_slice(&image.width().to_le_bytes());
    bytes.extend_from_slice(&image.height().to_le_bytes());
    bytes.extend_from_slice(image.as_bytes());
    bytes
}

/// Fit `image` within `shape`, encode it as `format`, and while the result is
/// over `max_bytes`, shrink each edge to [`PUSH_SIZE_STEP_PERCENT`] and encode
/// again, at most [`MAX_PUSH_SIZE_STEPS`] times. The format never changes.
pub(crate) fn encode_push(
    image: PushImage<'_>,
    shape: PushShape,
    format: PushImageFormat,
    marker: Option<&str>,
    max_bytes: usize,
) -> AppResult<Vec<u8>> {
    let source = image.view();
    let (width, height) = fit_within(source.width(), source.height(), shape.bounds());
    let mut image = if (source.width(), source.height()) == (width, height) {
        image
    } else {
        PushImage::Owned(image.resized(width, height)?)
    };
    let mut steps = 0;
    loop {
        let bytes = encode_image(image.view(), format, marker)?;
        let view = image.view();
        let (width, height) = (view.width(), view.height());
        if bytes.len() <= max_bytes {
            return Ok(bytes);
        }
        if steps == MAX_PUSH_SIZE_STEPS {
            return Err(AppError::validation_refused(
                scryer_application::overlays::reasons::OverlayReason::PushImageTooLarge,
                format!(
                    "the poster is {} bytes at {width}x{height}, over the {max_bytes} bytes a pushed poster may have",
                    bytes.len(),
                ),
            ));
        }
        steps += 1;
        let width = (width * PUSH_SIZE_STEP_PERCENT / 100).max(1);
        let height = (height * PUSH_SIZE_STEP_PERCENT / 100).max(1);
        image = PushImage::Owned(image.resized(width, height)?);
    }
}

/// A pushed copy's pixels: borrowed from a buffer someone else keeps, or
/// owned, as given and once shrunk.
pub(crate) enum PushImage<'a> {
    Borrowed(Rgba8View<'a>),
    Owned(Rgba8),
}

impl PushImage<'_> {
    fn view(&self) -> Rgba8View<'_> {
        match self {
            Self::Borrowed(view) => *view,
            Self::Owned(image) => image.view(),
        }
    }

    /// At `width` x `height`; owned pixels are dropped once resized.
    fn resized(self, width: u32, height: u32) -> AppResult<Rgba8> {
        artwork::resize(self.view(), width, height).map_err(artwork_error)
    }
}

/// `image` at `width` x `height` through the artwork pipeline's resize, or
/// unchanged when already that size.
fn resized(image: Rgba8, width: u32, height: u32) -> AppResult<Rgba8> {
    if (image.width(), image.height()) == (width, height) {
        Ok(image)
    } else {
        artwork::resize(image.view(), width, height).map_err(artwork_error)
    }
}

/// Encode `image` as `format`, with the marker when given. WebP is lossy at
/// [`PUSHED_WEBP_QUALITY`] through webp-turbo; PNG is lossless at the encoder's
/// high compression. Both keep alpha.
pub(crate) fn encode_image(
    image: Rgba8View<'_>,
    format: PushImageFormat,
    marker: Option<&str>,
) -> AppResult<Vec<u8>> {
    let exif = marker.map(marker_exif);
    match format {
        PushImageFormat::Png => {
            encode_png_with(image, PUSHED_PNG_COMPRESSION, exif.as_deref()).map_err(artwork_error)
        }
        PushImageFormat::Webp => {
            let packed;
            let data = match image.as_packed() {
                Some(data) => data,
                None => {
                    packed = image.to_owned();
                    packed.as_bytes()
                }
            };
            webp::encode_webp_lossy(
                data,
                image.width(),
                image.height(),
                PUSHED_WEBP_QUALITY,
                PUSHED_WEBP_CHROMA,
                exif.as_deref(),
            )
            .map_err(artwork_error)
        }
    }
}

/// An editor preview as lossy WebP at [`TEMPLATE_PREVIEW_WEBP_QUALITY`], alpha kept,
/// with no marker.
fn encode_preview(image: Rgba8View<'_>) -> AppResult<Vec<u8>> {
    let packed;
    let data = match image.as_packed() {
        Some(data) => data,
        None => {
            packed = image.to_owned();
            packed.as_bytes()
        }
    };
    webp::encode_webp_lossy(
        data,
        image.width(),
        image.height(),
        TEMPLATE_PREVIEW_WEBP_QUALITY,
        TEMPLATE_PREVIEW_WEBP_CHROMA,
        None,
    )
    .map_err(artwork_error)
}

impl OverlayRenderer {
    /// Draw a template onto `pixmap` in place, then `countdown_svg` when the
    /// title has a deletion date and the template shows none of the
    /// lifecycle fields itself.
    fn draw(
        &self,
        pixmap: &mut tiny_skia::Pixmap,
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<()> {
        self.render_layer(pixmap, template_svg, values)?;
        if dates_on_top(template_svg, values) {
            self.render_layer(pixmap, countdown_svg, values)?;
        }
        Ok(())
    }

    /// Draw one template over whatever `pixmap` already holds, blending
    /// source-over onto its premultiplied pixels.
    fn render_layer(
        &self,
        pixmap: &mut tiny_skia::Pixmap,
        template_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<()> {
        let options = self.options();
        let resolved = template::preprocess_measured(
            template_svg,
            values,
            &FontMeasure::new(&options, &self.widths),
        )?;
        let tree = parse_tree(&resolved, &options).map_err(|error| {
            AppError::validation_refused(
                scryer_application::overlays::reasons::OverlayReason::TemplateInvalid,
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

    /// The template alone at `PREVIEW_WIDTH` x `PREVIEW_HEIGHT`, as a lossy
    /// WebP with a transparent background, for the editor to show over a poster
    /// image the browser already has. Carries no marker; never stored.
    pub fn render_preview_layer(
        &self,
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Vec<u8>> {
        template::validate(template_svg)?;
        let mut pixmap = tiny_skia::Pixmap::new(PREVIEW_WIDTH, PREVIEW_HEIGHT)
            .ok_or_else(|| AppError::Validation("preview has invalid dimensions".into()))?;
        self.draw(&mut pixmap, template_svg, countdown_svg, values)?;
        encode_preview(demultiplied(&pixmap)?.view())
    }

    /// An episode template alone at `EPISODE_PREVIEW_WIDTH` x
    /// `EPISODE_PREVIEW_HEIGHT`, as a lossy WebP with a transparent
    /// background, for the editor to show over an episode still the browser
    /// already has. A dated sample gets the landscape countdown, as a dated
    /// episode's pushed image does. Carries no marker; never stored.
    pub fn render_episode_preview_layer(
        &self,
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Vec<u8>> {
        template::validate(template_svg)?;
        let mut pixmap = tiny_skia::Pixmap::new(EPISODE_PREVIEW_WIDTH, EPISODE_PREVIEW_HEIGHT)
            .ok_or_else(|| AppError::Validation("preview has invalid dimensions".into()))?;
        self.draw(&mut pixmap, template_svg, countdown_svg, values)?;
        encode_preview(demultiplied(&pixmap)?.view())
    }

    /// An episode template drawn for the editor on a neutral landscape
    /// placeholder, as a lossy WebP at [`TEMPLATE_PREVIEW_WEBP_QUALITY`] with no
    /// marker; never stored.
    pub fn render_episode_preview(
        &self,
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Vec<u8>> {
        template::validate(template_svg)?;
        let mut canvas =
            Canvas::from_image(placeholder(EPISODE_PREVIEW_WIDTH, EPISODE_PREVIEW_HEIGHT)?)?;
        self.draw(&mut canvas.pixmap, template_svg, countdown_svg, values)?;
        encode_preview(canvas.into_image()?.view())
    }

    /// A stored episode image cropped to fill the episode preview, as a lossy
    /// WebP at [`TEMPLATE_PREVIEW_WEBP_QUALITY`], for the browser to show under the
    /// template layer. Never stored.
    pub fn render_episode_preview_still(&self, still: &[u8]) -> AppResult<Vec<u8>> {
        let (_, image) = pixels::load(still)?;
        let image = filled(&image, EPISODE_PREVIEW_WIDTH, EPISODE_PREVIEW_HEIGHT)?;
        encode_preview(image.view())
    }

    /// Render a template for the editor at `PREVIEW_WIDTH` x
    /// `PREVIEW_HEIGHT`. The background is cropped to fill; an unreadable or
    /// absent one falls back to a neutral placeholder. The lossy WebP, at
    /// [`TEMPLATE_PREVIEW_WEBP_QUALITY`], carries no marker because it is never stored.
    pub fn render_preview(
        &self,
        background: Option<&[u8]>,
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
    ) -> AppResult<Vec<u8>> {
        template::validate(template_svg)?;
        let base = background
            .and_then(|bytes| pixels::load(bytes).ok())
            .and_then(|(_, image)| filled(&image, PREVIEW_WIDTH, PREVIEW_HEIGHT).ok());
        let base = match base {
            Some(base) => base,
            None => placeholder_poster()?,
        };
        let mut canvas = Canvas::from_image(base)?;
        self.draw(&mut canvas.pixmap, template_svg, countdown_svg, values)?;
        encode_preview(canvas.into_image()?.view())
    }
}

/// List thumbnails are drawn at the size the list enlarges them to on
/// hover; the row shows them scaled down.
pub const POSTER_THUMBNAIL_WIDTH: u32 = 240;
pub const POSTER_THUMBNAIL_HEIGHT: u32 = 360;
pub const EPISODE_THUMBNAIL_WIDTH: u32 = 384;
pub const EPISODE_THUMBNAIL_HEIGHT: u32 = 216;

impl OverlayRenderer {
    /// A saved template drawn small on the neutral placeholder for the
    /// template lists, as a lossy WebP with no marker; never stored.
    pub fn render_thumbnail(
        &self,
        template_svg: &str,
        countdown_svg: &str,
        values: &BTreeMap<&'static str, String>,
        shape: OverlayTemplateShape,
    ) -> AppResult<Vec<u8>> {
        template::validate(template_svg)?;
        let (width, height) = match shape {
            OverlayTemplateShape::Poster => (POSTER_THUMBNAIL_WIDTH, POSTER_THUMBNAIL_HEIGHT),
            OverlayTemplateShape::Episode => (EPISODE_THUMBNAIL_WIDTH, EPISODE_THUMBNAIL_HEIGHT),
        };
        let mut canvas = Canvas::from_image(placeholder(width, height)?)?;
        self.draw(&mut canvas.pixmap, template_svg, countdown_svg, values)?;
        encode_preview(canvas.into_image()?.view())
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
        let mut base = glow_background(background)?;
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
        let mut canvas = Canvas::from_image(base)?;
        self.render_layer(&mut canvas.pixmap, &svg, &BTreeMap::new())?;
        encode_push(
            PushImage::Owned(canvas.into_image()?),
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

/// `image` cropped about its centre to `width` x `height`'s shape and
/// resized to exactly that size.
fn filled(image: &Rgba8, width: u32, height: u32) -> AppResult<Rgba8> {
    let (source_width, source_height) = (image.width(), image.height());
    let (crop_width, crop_height) = if u64::from(source_width) * u64::from(height)
        > u64::from(source_height) * u64::from(width)
    {
        let crop = u64::from(source_height) * u64::from(width) / u64::from(height);
        (
            u32::try_from(crop.max(1)).unwrap_or(source_width),
            source_height,
        )
    } else {
        let crop = u64::from(source_width) * u64::from(height) / u64::from(width);
        (
            source_width,
            u32::try_from(crop.max(1)).unwrap_or(source_height),
        )
    };
    let view = image
        .view()
        .crop(
            (source_width - crop_width) / 2,
            (source_height - crop_height) / 2,
            crop_width,
            crop_height,
        )
        .ok_or_else(wrong_size)?;
    artwork::resize(view, width, height).map_err(artwork_error)
}

/// The largest size of `width` x `height`'s shape within `max_width` x
/// `max_height`, rounded and at least one pixel; it may be larger.
fn scaled_within(width: u32, height: u32, max_width: u32, max_height: u32) -> (u32, u32) {
    let ratio =
        (f64::from(max_width) / f64::from(width)).min(f64::from(max_height) / f64::from(height));
    let scale = |side: u32| ((f64::from(side) * ratio).round() as u32).max(1);
    (scale(width), scale(height))
}

/// Scale an uploaded logo into the logo box, keeping its shape, and blend it
/// centred onto `base`.
fn place_custom_logo(base: &mut Rgba8, bytes: &[u8]) -> AppResult<()> {
    let (x, y, width, height) = LOGO_BOX;
    let (_, logo) = pixels::load(bytes)?;
    let (logo_width, logo_height) = scaled_within(logo.width(), logo.height(), width, height);
    let logo = resized(logo, logo_width, logo_height)?;
    let left = (x + (width - logo_width) / 2) as usize;
    let top = (y + (height - logo_height) / 2) as usize;
    let base_width = base.width() as usize;
    let base_rgba = base.as_bytes_mut();
    for (row, source) in logo
        .as_bytes()
        .chunks_exact(logo_width as usize * 4)
        .enumerate()
    {
        let start = ((top + row) * base_width + left) * 4;
        let target = &mut base_rgba[start..start + source.len()];
        for (over, under) in source
            .as_chunks::<4>()
            .0
            .iter()
            .zip(target.as_chunks_mut::<4>().0)
        {
            *under = blend_over(*over, *under);
        }
    }
    Ok(())
}

/// Straight-alpha `over` composited onto straight-alpha `under`.
fn blend_over(over: [u8; 4], under: [u8; 4]) -> [u8; 4] {
    let over_alpha = f32::from(over[3]) / 255.0;
    let under_alpha = f32::from(under[3]) / 255.0 * (1.0 - over_alpha);
    let alpha = over_alpha + under_alpha;
    if alpha <= 0.0 {
        return [0; 4];
    }
    let channel = |index: usize| {
        ((f32::from(over[index]) * over_alpha + f32::from(under[index]) * under_alpha) / alpha)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        channel(0),
        channel(1),
        channel(2),
        (alpha * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// An uploaded logo checked and stored as PNG: PNG, JPEG or WebP only,
/// decoded within the usual limits and shrunk to at most
/// `MAX_COLLECTION_LOGO_DIMENSION` on its long side.
pub fn normalize_collection_logo(bytes: &[u8]) -> AppResult<Vec<u8>> {
    let Some(format) = sniff(bytes) else {
        return Err(AppError::validation_refused(
            scryer_application::overlays::reasons::OverlayReason::CollectionLogoUnsupported,
            "the logo is not an image Scryer can read",
        ));
    };
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Webp
    ) {
        return Err(AppError::validation_refused(
            scryer_application::overlays::reasons::OverlayReason::CollectionLogoUnsupported,
            "logos may be PNG, JPEG or WebP images",
        ));
    }
    let (_, mut image) = pixels::load(bytes)?;
    if image.width().max(image.height()) > MAX_COLLECTION_LOGO_DIMENSION {
        let (width, height) = scaled_within(
            image.width(),
            image.height(),
            MAX_COLLECTION_LOGO_DIMENSION,
            MAX_COLLECTION_LOGO_DIMENSION,
        );
        image = resized(image, width, height)?;
    }
    encode_png_with(image.view(), COLLECTION_LOGO_PNG_COMPRESSION, None)
        .map_err(|error| AppError::Repository(format!("could not store the logo: {error}")))
}

/// `color` lit from just above the centre and darkening towards the edges.
fn glow_background(color: [u8; 3]) -> AppResult<Rgba8> {
    let (width, height) = (COLLECTION_POSTER_WIDTH, COLLECTION_POSTER_HEIGHT);
    let (cx, cy) = (width as f32 / 2.0, height as f32 * 0.42);
    let reach = (cx * cx + cy.max(height as f32 - cy).powi(2)).sqrt();
    let rgba = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let distance = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / reach;
            // 1.25x brighter at the centre, 0.55x at the far corners.
            let light = 1.25 - 0.7 * distance.clamp(0.0, 1.0);
            let channel = |value: u8| (f32::from(value) * light).round().clamp(0.0, 255.0) as u8;
            [channel(color[0]), channel(color[1]), channel(color[2]), 255]
        })
        .collect();
    Rgba8::from_vec(width, height, rgba).ok_or_else(wrong_size)
}

/// Serves the embedded font for every family, weight and style a template
/// names, so no other font can be selected.
struct EmbeddedFont;

const EMBEDDED_FONT_KEY: usvg::FontKey = usvg::FontKey(0);

impl usvg::FontResolver for EmbeddedFont {
    fn select_font(&self, _font: &usvg::Font) -> Option<usvg::FontKey> {
        Some(EMBEDDED_FONT_KEY)
    }

    fn select_fallback(
        &self,
        _c: char,
        _font: &usvg::Font,
        _used: &[usvg::FontKey],
    ) -> Option<usvg::FontKey> {
        None
    }

    fn load(&self, key: usvg::FontKey) -> Option<usvg::FontData> {
        (key == EMBEDDED_FONT_KEY).then(|| usvg::FontData::new(EMBEDDED_FONT, 0))
    }
}

/// Parses a template into a render tree with the embedded font.
fn parse_tree(svg: &str, options: &usvg::Options) -> Result<usvg::Tree, usvg::Error> {
    let resolvers = usvg::Resolvers {
        // Templates may not reference images; refuse any that slip past
        // validation instead of resolving them.
        image_href: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        },
        font: &EmbeddedFont,
    };
    usvg::Tree::from_str(svg, options, &resolvers)
}

/// Neutral slate gradient standing in for a poster.
/// Measures text with the embedded font, by laying it out the way the
/// renderer will. Each word is measured once per render.
struct FontMeasure<'a> {
    options: &'a usvg::Options,
    widths: &'a Mutex<HashMap<String, f64>>,
}

/// Distinct texts whose widths are kept. Templates draw a small vocabulary
/// of labels; past this the cache starts over rather than grow.
const MAX_MEASURED_TEXTS: usize = 4096;

impl<'a> FontMeasure<'a> {
    fn new(options: &'a usvg::Options, widths: &'a Mutex<HashMap<String, f64>>) -> Self {
        Self { options, widths }
    }
}

impl template::TextMeasure for FontMeasure<'_> {
    fn width_at_100(&self, text: &str) -> f64 {
        if let Some(width) = self
            .widths
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(text)
        {
            return *width;
        }
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100000" height="400"><text x="0" y="200" font-family="{EMBEDDED_FONT_FAMILY}" font-weight="700" font-size="100">{}</text></svg>"#,
            quick_xml::escape::escape(text)
        );
        let width = parse_tree(&svg, self.options)
            .map(|tree| {
                // Text that draws nothing has no box.
                tree.root()
                    .abs_bounding_box()
                    .map_or(0.0, |bounds| f64::from(bounds.width()))
            })
            .unwrap_or_else(|_| template::ApproximateMeasure.width_at_100(text));
        let mut widths = self.widths.lock().unwrap_or_else(PoisonError::into_inner);
        if widths.len() >= MAX_MEASURED_TEXTS {
            widths.clear();
        }
        widths.insert(text.to_string(), width);
        width
    }
}

fn placeholder_poster() -> AppResult<Rgba8> {
    placeholder(PREVIEW_WIDTH, PREVIEW_HEIGHT)
}

/// A neutral vertical gradient of `width` x `height` to preview a template
/// on when no image from the library is available.
fn placeholder(width: u32, height: u32) -> AppResult<Rgba8> {
    const TOP: [f32; 3] = [58.0, 68.0, 92.0];
    const BOTTOM: [f32; 3] = [16.0, 19.0, 28.0];
    let rgba = (0..height)
        .flat_map(|y| {
            let t = y as f32 / (height.max(2) - 1) as f32;
            let channel =
                |index: usize| (TOP[index] + (BOTTOM[index] - TOP[index]) * t).round() as u8;
            std::iter::repeat_n([channel(0), channel(1), channel(2), 255], width as usize)
        })
        .flatten()
        .collect();
    Rgba8::from_vec(width, height, rgba).ok_or_else(wrong_size)
}

/// Uniform scale that fits the template's viewBox inside the poster,
/// centred (SVG `xMidYMid meet`).
fn fit_transform(size: usvg::Size, width: u32, height: u32) -> tiny_skia::Transform {
    let scale = (width as f32 / size.width()).min(height as f32 / size.height());
    let tx = (width as f32 - size.width() * scale) / 2.0;
    let ty = (height as f32 - size.height() * scale) / 2.0;
    tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, tx, ty)
}

/// A minimal little-endian TIFF block holding one tag, the image
/// description `scryer-overlay:v1:{input_hash}`. Every pushed format carries
/// it as its EXIF metadata.
pub fn marker_exif(input_hash: &str) -> Vec<u8> {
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

/// Write the marker into a WebP or PNG image that has none, re-encoding it
/// in the same format: the formats a copy is pushed in. Tests use it to
/// stand in for an overlaid poster; nothing pushed or served goes through
/// it. A JPEG stand-in is built by the tests themselves from
/// [`marker_exif`], since nothing in Scryer writes JPEG. Any other image,
/// AVIF included, is refused.
pub fn add_marker(bytes: Vec<u8>, input_hash: &str) -> AppResult<Vec<u8>> {
    let format = match sniff(&bytes) {
        Some(ImageFormat::Webp) => PushImageFormat::Webp,
        Some(ImageFormat::Png) => PushImageFormat::Png,
        _ => {
            return Err(AppError::Repository(
                "only WebP and PNG images can be marked".into(),
            ));
        }
    };
    let (_, image) = pixels::load(&bytes)?;
    encode_image(image.view(), format, Some(input_hash))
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

#[cfg(test)]
mod stage_measure {
    //! Each stage of one opaque poster compose timed and measured alone, not
    //! cumulatively. Run with `--cargo-profile release-thin --run-ignored
    //! only --no-capture`. `SCRYER_MEASURE_POSTER` names a poster file to
    //! read in place as the source; without it a seeded-noise poster is used.

    use super::*;
    use crate::media::images::raster::codec::avif_decode::{AlphaOutput, read_avif};
    use crate::media::images::raster::png::PngCompression;
    const PIXEL_LIMIT: u64 = crate::media::images::raster::limits::MAX_SOURCE_PIXELS;

    const RUNS: usize = 15;

    /// Peak heap beyond what was live, of the first run, and the median of
    /// `RUNS` runs in milliseconds. `setup` builds each run's input outside
    /// the clock and outside the peak.
    fn stage<I, T>(mut setup: impl FnMut() -> I, mut work: impl FnMut(I) -> T) -> (usize, f64) {
        let input = setup();
        let before = crate::test_alloc::reset_peak();
        let first = work(input);
        let peak = crate::test_alloc::peak() - before;
        drop(first);
        let mut samples = (0..RUNS)
            .map(|_| {
                let input = setup();
                let clock = std::time::Instant::now();
                let out = std::hint::black_box(work(input));
                let elapsed = clock.elapsed().as_secs_f64() * 1000.0;
                drop(out);
                elapsed
            })
            .collect::<Vec<_>>();
        samples.sort_by(f64::total_cmp);
        (peak, samples[samples.len() / 2])
    }

    fn source() -> (String, Vec<u8>) {
        if let Ok(path) = std::env::var("SCRYER_MEASURE_POSTER") {
            return (path.clone(), std::fs::read(&path).expect("poster readable"));
        }
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let rgba = (0..1000 * 1500)
            .flat_map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let [r, g, b, ..] = state.to_le_bytes();
                [r, g, b, 255]
            })
            .collect();
        let image = Rgba8::from_vec(1000, 1500, rgba).unwrap();
        let png = encode_png_with(image.view(), PngCompression::Fast, None).unwrap();
        ("seeded noise 1000x1500".into(), png)
    }

    fn fields() -> BTreeMap<&'static str, String> {
        scryer_application::overlays::OverlayFields::aggregate(&[
            scryer_application::overlays::OverlayMediaFacts {
                video_width: Some(3840),
                video_height: Some(2160),
                video_hdr_format: Some("Dolby Vision".into()),
                audio_codec: Some("eac3".into()),
                audio_profile: Some("Dolby Digital Plus + Dolby Atmos".into()),
                audio_channels: Some(6),
                ..Default::default()
            },
        ])
        .template_values()
    }

    #[test]
    #[ignore = "measurement"]
    fn measure_compose_stages() {
        // One artwork worker, as the master encode requires; every stage
        // runs on it, single threaded.
        crate::media::images::processor::artwork_pool(1)
            .unwrap()
            .install(measure_on_worker);
    }

    /// `avif` as a canvas holds it, the way every render reads its master.
    fn decode(avif: &[u8]) -> Vec<u8> {
        let picture = read_avif(avif, PIXEL_LIMIT).unwrap();
        let mut out = vec![0_u8; picture.rgba_len()];
        picture
            .write_rgba(&mut out, AlphaOutput::Premultiplied)
            .unwrap();
        out
    }

    fn measure_on_worker() {
        let (label, original) = source();
        let master = encode_master(&original).unwrap();
        let renderer = OverlayRenderer::new();
        let values = fields();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("master.avif");
        std::fs::write(&path, &master).unwrap();

        // Optional: hold the decoder in a loop so a sampler can see which
        // of the AV1 decoder's kernels run.
        if let Ok(secs) = std::env::var("SCRYER_MEASURE_LOOP_DECODE_SECS") {
            let until =
                std::time::Instant::now() + std::time::Duration::from_secs(secs.parse().unwrap());
            eprintln!("looping decode, pid {}", std::process::id());
            while std::time::Instant::now() < until {
                std::hint::black_box(decode(&master));
            }
        }

        let (width, height) = {
            let picture = read_avif(&master, PIXEL_LIMIT).unwrap();
            (picture.width(), picture.height())
        };
        let to_rgba = || decode(&master);
        let len = to_rgba().len();
        let mut rows = Vec::new();
        let mut row = |name: &str, (peak, ms): (usize, f64)| {
            rows.push((name.to_string(), peak, ms));
        };

        row(
            "master file read",
            stage(|| (), |()| std::fs::read(&path).unwrap()),
        );
        row(
            "container read (read_avif)",
            stage(|| (), |()| read_avif(&master, PIXEL_LIMIT).unwrap()),
        );
        row(
            "read + decode into a new canvas",
            stage(|| (), |()| decode(&master)),
        );
        // A 16x24 picture: what a decode costs before any pixel, the
        // decoder's start-up and teardown.
        let tiny_pixels = [90, 60, 30, 255].repeat(16 * 24);
        let tiny = artwork::encode_avif(
            Rgba8View::new(16, 24, &tiny_pixels).unwrap(),
            crate::media::images::encode_policy::POSTER_AVIF_SPEED,
            crate::media::images::encode_policy::POSTER_AVIF_QUALITY,
            1,
        )
        .unwrap();
        row(
            "AV1 decoder fixed cost (16x24 picture)",
            stage(|| (), |()| decode(&tiny)),
        );
        row(
            "canvas allocation (zeroed Vec)",
            stage(|| (), |()| vec![0_u8; len]),
        );
        row(
            "opacity scan (is_opaque)",
            stage(
                || Rgba8::from_vec(width, height, to_rgba()).unwrap(),
                |rgba| rgba.is_opaque(),
            ),
        );
        let decoded = to_rgba();
        row(
            "Pixmap::from_vec (takes the buffer)",
            stage(
                || decoded.clone(),
                |rgba| {
                    tiny_skia::Pixmap::from_vec(
                        rgba,
                        tiny_skia::IntSize::from_wh(width, height).unwrap(),
                    )
                    .unwrap()
                },
            ),
        );
        row("usvg::Options build", stage(|| (), |()| renderer.options()));
        let options = renderer.options();
        row(
            "SVG build, approximate widths (preprocess)",
            stage(
                || (),
                |()| {
                    template::preprocess_measured(
                        POSTER_SHIPPED_TEMPLATE,
                        &values,
                        &template::ApproximateMeasure,
                    )
                    .unwrap()
                },
            ),
        );
        row(
            "SVG build + cold per-render width cache",
            stage(
                || (),
                |()| {
                    template::preprocess_measured(
                        POSTER_SHIPPED_TEMPLATE,
                        &values,
                        &FontMeasure::new(&options, &Mutex::default()),
                    )
                    .unwrap()
                },
            ),
        );
        row(
            "SVG build + shared warm width cache",
            stage(
                || (),
                |()| {
                    template::preprocess_measured(
                        POSTER_SHIPPED_TEMPLATE,
                        &values,
                        &FontMeasure::new(&options, &renderer.widths),
                    )
                    .unwrap()
                },
            ),
        );
        let resolved = template::preprocess_measured(
            POSTER_SHIPPED_TEMPLATE,
            &values,
            &FontMeasure::new(&options, &renderer.widths),
        )
        .unwrap();
        row(
            "SVG parse + text shaping (usvg::Tree::from_str)",
            stage(|| (), |()| parse_tree(&resolved, &options).unwrap()),
        );
        let tree = parse_tree(&resolved, &options).unwrap();
        let transform = fit_transform(tree.size(), width, height);
        let blank = tiny_skia::Pixmap::new(width, height).unwrap();
        let poster = tiny_skia::Pixmap::from_vec(
            decoded.clone(),
            tiny_skia::IntSize::from_wh(width, height).unwrap(),
        )
        .unwrap();
        row(
            "rasterise + blend onto poster (resvg::render)",
            stage(
                || poster.clone(),
                |mut pixmap| {
                    resvg::render(&tree, transform, &mut pixmap.as_mut());
                    pixmap
                },
            ),
        );
        row(
            "rasterise onto transparent (resvg::render)",
            stage(
                || blank.clone(),
                |mut pixmap| {
                    resvg::render(&tree, transform, &mut pixmap.as_mut());
                    pixmap
                },
            ),
        );
        row(
            "into_image (take, opaque: no demultiply)",
            stage(
                || Canvas {
                    pixmap: poster.clone(),
                    has_alpha: false,
                },
                |canvas| canvas.into_image().unwrap(),
            ),
        );
        let composed = renderer
            .compose(
                &master,
                POSTER_SHIPPED_TEMPLATE,
                COUNTDOWN_TEMPLATE,
                &values,
            )
            .unwrap();
        row(
            "output digest of pixels (BLAKE3)",
            stage(
                || (),
                |()| output_digest_of_pixels(width, height, composed.as_bytes()),
            ),
        );
        row(
            "compose end to end",
            stage(
                || (),
                |()| {
                    renderer
                        .compose(
                            &master,
                            POSTER_SHIPPED_TEMPLATE,
                            COUNTDOWN_TEMPLATE,
                            &values,
                        )
                        .unwrap()
                },
            ),
        );

        eprintln!(
            "source {label}; master {width}x{height}, {} bytes; {RUNS} runs, single thread",
            master.len()
        );
        for (name, peak, ms) in rows {
            eprintln!(
                "  {name:<52} {ms:>8.3} ms  peak {peak:>10} B  per 200,000: {:>8.1} min",
                ms * 200_000.0 / 60_000.0
            );
        }
    }
}
