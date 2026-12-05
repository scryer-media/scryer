//! The boundary between the application and the pixel code in
//! [`scryer_image_processing`]:
//! the format sniff, artwork and proxy input policy, title image variant
//! records, and the one mapping of each [`ImageError`] to the application's
//! reason codes.

use scryer_application::{
    AppError, AppResult, RefusalFact, TitleImageVariantRecord, TitleImageVariantSpec,
};

use scryer_image_processing::artwork::{
    encode_avif, read_exif_orientation, resize_many, scaled_height,
};
use scryer_image_processing::codec::avif::AvifEncodeError;
use scryer_image_processing::codec::avif_decode::{self, AlphaOutput};
use scryer_image_processing::codec::webp;
use scryer_image_processing::{ImageError, Rgba8, alpha, jpeg, orient, png, proxy};

use super::sniff::{ImageFormat, sniff};
use super::title_image_blob_digest;
use crate::error_reasons;

/// Largest cached JPEG the proxy re-encodes.
const PROXY_MAX_SOURCE_BYTES: usize = 20 * 1024 * 1024;
/// Widest proxy AVIF.
const PROXY_MAX_TARGET_WIDTH: u32 = 1280;
pub(crate) const PROXY_SPEED: u8 = 10;
pub(crate) const PROXY_QUALITY: u8 = 60;

/// An artwork refusal or failure as the application reports it.
pub(crate) fn artwork_error(error: ImageError) -> AppError {
    match error {
        ImageError::DimensionsEmpty => AppError::validation_refused(
            error_reasons::MEDIA_IMAGE_DIMENSIONS_EMPTY,
            error.to_string(),
        ),
        ImageError::DimensionsTooLarge {
            max_pixels, pixels, ..
        } => AppError::validation_refused_with_facts(
            error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE,
            error.to_string(),
            vec![
                RefusalFact::new("maxPixels", max_pixels.to_string()),
                RefusalFact::new("pixels", pixels.to_string()),
            ],
        ),
        ImageError::DecodeFailed(_) => AppError::validation_refused(
            error_reasons::MEDIA_IMAGE_DECODE_FAILED,
            error.to_string(),
        ),
        ImageError::JpegSamplingUnsupported => AppError::validation_refused(
            error_reasons::MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED,
            error.to_string(),
        ),
        ImageError::Avif(AvifEncodeError::NotArtworkWorker) => {
            AppError::Repository("AVIF encoding requires an artwork worker".into())
        }
        ImageError::Decoder(_)
        | ImageError::EncodeFailed(_)
        | ImageError::TargetEmpty
        | ImageError::NoPixels
        | ImageError::RowLength { .. }
        | ImageError::RowCount { .. }
        | ImageError::Avif(_) => AppError::Repository(error.to_string()),
    }
}

/// A cached-JPEG proxy refusal or failure as the application reports it:
/// anything the decode refuses is a failed cached JPEG.
pub(crate) fn proxy_error(error: ImageError) -> AppError {
    match error {
        ImageError::DimensionsEmpty
        | ImageError::DimensionsTooLarge { .. }
        | ImageError::DecodeFailed(_) => AppError::validation_refused(
            error_reasons::MEDIA_CACHED_JPEG_DECODE_FAILED,
            format!("failed to decode cached JPEG: {error}"),
        ),
        error => artwork_error(error),
    }
}

/// Decodes source artwork to upright RGBA8. Each decoder reads its own
/// header and refuses more than `max_pixels` before any pixel buffer
/// exists.
pub(crate) fn load(bytes: &[u8], max_pixels: u64) -> AppResult<(ImageFormat, Rgba8)> {
    let Some(format) = sniff(bytes) else {
        return Err(if other_image_format(bytes) {
            AppError::validation_refused(
                error_reasons::MEDIA_IMAGE_FORMAT_UNSUPPORTED,
                "unsupported image format".to_string(),
            )
        } else {
            AppError::validation_refused(
                error_reasons::MEDIA_IMAGE_FORMAT_DETECTION_FAILED,
                "failed to detect image format".to_string(),
            )
        });
    };
    let picture = match format {
        ImageFormat::Jpeg => jpeg::decode_jpeg(bytes, max_pixels),
        ImageFormat::Png => png::decode_png(bytes, max_pixels),
        ImageFormat::Webp => decode_webp(bytes, max_pixels),
        ImageFormat::Avif => decode_avif(bytes, max_pixels, AlphaOutput::Straight),
    }
    .map_err(artwork_error)?;
    let picture = orient::orient(picture, read_exif_orientation(bytes).unwrap_or(1));
    Ok((format, picture))
}

/// A WebP through libwebp, as straight-alpha RGBA.
fn decode_webp(bytes: &[u8], max_pixels: u64) -> Result<Rgba8, ImageError> {
    let mut rgba = Vec::new();
    let (width, height) = webp::decode_webp_into(bytes, max_pixels, &mut rgba)?;
    Rgba8::from_vec(width, height, rgba).ok_or(ImageError::DimensionsEmpty)
}

/// An AVIF through rav1d, with its alpha as `alpha` asks.
fn decode_avif(bytes: &[u8], max_pixels: u64, alpha: AlphaOutput) -> Result<Rgba8, ImageError> {
    let picture = avif_decode::decode_avif(bytes, max_pixels)?;
    if picture.width() == 0 || picture.height() == 0 {
        return Err(ImageError::DimensionsEmpty);
    }
    let mut rgba = vec![0; picture.rgba_len()];
    picture.write_rgba(&mut rgba, alpha)?;
    Rgba8::from_vec(picture.width(), picture.height(), rgba).ok_or(ImageError::DimensionsEmpty)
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

/// [`load`] into premultiplied RGBA. An AVIF without an EXIF rotation,
/// which is what a poster master is, goes from rav1d's planes straight into
/// the buffer; anything else is loaded upright and multiplied in place.
pub(crate) fn load_premultiplied(bytes: &[u8], max_pixels: u64) -> AppResult<PremultipliedArtwork> {
    let plain_avif = sniff(bytes) == Some(ImageFormat::Avif)
        && read_exif_orientation(bytes).is_none_or(|orientation| orientation == 1);
    let (picture, premultiplied) = if plain_avif {
        let picture =
            decode_avif(bytes, max_pixels, AlphaOutput::Premultiplied).map_err(artwork_error)?;
        (picture, true)
    } else {
        (load(bytes, max_pixels)?.1, false)
    };
    let has_alpha = !picture.is_opaque();
    let (width, height) = (picture.width(), picture.height());
    let mut rgba = picture.into_vec();
    if has_alpha && !premultiplied {
        alpha::premultiply(&mut rgba);
    }
    Ok(PremultipliedArtwork {
        width,
        height,
        rgba,
        has_alpha,
    })
}

/// Image formats artwork is never accepted in, so they are refused as
/// unsupported rather than unrecognised.
fn other_image_format(bytes: &[u8]) -> bool {
    const SIGNATURES: [&[u8]; 18] = [
        b"GIF89a",
        b"GIF87a",
        b"MM\x00*",
        b"II*\x00",
        b"DDS ",
        b"BM",
        &[0, 0, 1, 0],
        b"#?RADIANCE",
        &[0x76, 0x2f, 0x31, 0x01],
        b"qoif",
        b"P1",
        b"P2",
        b"P3",
        b"P4",
        b"P5",
        b"P6",
        b"P7",
        b"farbfeld",
    ];
    SIGNATURES
        .iter()
        .any(|signature| bytes.starts_with(signature))
}

/// One AVIF variant per spec, each no wider than the source, at `speed`
/// and `quality`. Runs on an artwork worker only. Every narrower variant
/// comes out of one pass over the source rows.
pub(crate) fn build_width_variants(
    picture: &Rgba8,
    specs: &[TitleImageVariantSpec],
    speed: u8,
    quality: u8,
) -> AppResult<Vec<TitleImageVariantRecord>> {
    let sizes: Vec<(u32, u32)> = specs
        .iter()
        .map(|spec| {
            let width = picture.width().min(spec.width);
            (
                width,
                scaled_height(picture.width(), picture.height(), width),
            )
        })
        .collect();
    let narrower: Vec<(u32, u32)> = sizes
        .iter()
        .copied()
        .filter(|(width, _)| *width < picture.width())
        .collect();
    let mut resized = resize_many(picture.view(), &narrower)
        .map_err(artwork_error)?
        .into_iter();
    let mut variants = Vec::with_capacity(specs.len());
    for (spec, (width, height)) in specs.iter().zip(sizes) {
        let bytes = if width == picture.width() {
            encode_avif(picture.view(), speed, quality)
        } else {
            resized
                .next()
                .ok_or(ImageError::NoPixels)
                .and_then(|variant| encode_avif(variant.view(), speed, quality))
        }
        .map_err(artwork_error)?;
        variants.push(TitleImageVariantRecord {
            variant_key: spec.variant_key.clone(),
            format: ImageFormat::Avif.as_str().to_string(),
            width: width as i32,
            height: height as i32,
            digest: title_image_blob_digest(&bytes),
            bytes,
        });
    }
    Ok(variants)
}

/// A cached JPEG as AVIF no wider than `width`. Runs on an artwork worker.
pub(crate) fn encode_proxy_avif(bytes: &[u8], width: u32) -> AppResult<Vec<u8>> {
    let picture = proxy_picture(bytes, width)?;
    encode_avif(picture.view(), PROXY_SPEED, PROXY_QUALITY).map_err(proxy_error)
}

/// The upright cached JPEG, downscaled to `width` when it is wider.
pub(crate) fn proxy_picture(bytes: &[u8], width: u32) -> AppResult<Rgba8> {
    if bytes.len() > PROXY_MAX_SOURCE_BYTES || width == 0 || width > PROXY_MAX_TARGET_WIDTH {
        return Err(AppError::validation_refused(
            error_reasons::MEDIA_CACHED_JPEG_DIMENSIONS_INVALID,
            "invalid cached JPEG size or target width",
        ));
    }
    if sniff(bytes) != Some(ImageFormat::Jpeg) {
        return Err(AppError::validation_refused(
            error_reasons::MEDIA_CACHED_IMAGE_NOT_JPEG,
            "cached image is not a JPEG",
        ));
    }
    proxy::upright_jpeg(bytes, width).map_err(proxy_error)
}
