//! Cached proxy JPEGs re-encoded as AVIF on [`Rgba8`]: the same refusals,
//! decoder limits, orientation, Lanczos3 downscale and fast AVIF preset as
//! the `image` path in `processor`.

use scryer_application::{AppError, AppResult};
use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

use super::artwork::{encode_avif, read_exif_orientation, scaled_height};
use super::sample::{Filter, resample};
use super::sniff::{ImageFormat, sniff};
use super::{Rgba8, orient};

const MAX_SOURCE_BYTES: usize = 20 * 1024 * 1024;
const MAX_TARGET_WIDTH: u32 = 1280;
/// Longest side a cached JPEG may have.
const MAX_SIDE: u32 = 16_384;
/// Most bytes the decoded JPEG may take at its own channel count.
const MAX_DECODED_BYTES: u64 = 128 * 1024 * 1024;
const SPEED: u8 = 10;
const QUALITY: u8 = 60;

/// A cached JPEG as AVIF no wider than `width`. Runs on an artwork worker.
pub(crate) fn encode_proxy_avif(bytes: &[u8], width: u32) -> AppResult<Vec<u8>> {
    let picture = proxy_picture(bytes, width)?;
    encode_avif(picture.view(), SPEED, QUALITY)
}

/// The upright picture, downscaled to `width` when it is wider.
pub(super) fn proxy_picture(bytes: &[u8], width: u32) -> AppResult<Rgba8> {
    if bytes.len() > MAX_SOURCE_BYTES || width == 0 || width > MAX_TARGET_WIDTH {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_CACHED_JPEG_DIMENSIONS_INVALID,
            "invalid cached JPEG size or target width",
        ));
    }
    if sniff(bytes) != Some(ImageFormat::Jpeg) {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_CACHED_IMAGE_NOT_JPEG,
            "cached image is not a JPEG",
        ));
    }
    let (source_width, source_height) = within_limits(bytes).map_err(decode_failed)?;
    let picture =
        super::jpeg::decode_jpeg(bytes, u64::from(source_width) * u64::from(source_height))
            .map_err(decode_failed)?;
    let picture = orient::orient(picture, read_exif_orientation(bytes).unwrap_or(1));
    let width = width.min(picture.width());
    if width == picture.width() {
        return Ok(picture);
    }
    lanczos3(
        &picture,
        width,
        scaled_height(picture.width(), picture.height(), width),
    )
}

/// The header's dimensions, after the side and decoded-size limits.
fn within_limits(bytes: &[u8]) -> Result<(u32, u32), String> {
    let options = DecoderOptions::default()
        .set_max_width(usize::MAX)
        .set_max_height(usize::MAX);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder
        .decode_headers()
        .map_err(|error| error.to_string())?;
    let (width, height) = decoder.dimensions().ok_or("no frame header")?;
    let (width, height) = (width as u32, height as u32);
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(format!(
            "image is {width}x{height}, a side above {MAX_SIDE}"
        ));
    }
    let channels = match decoder.input_colorspace() {
        Some(ColorSpace::Luma) => 1,
        Some(ColorSpace::LumaA) => 2,
        Some(ColorSpace::RGBA) => 4,
        _ => 3,
    };
    if u64::from(width) * u64::from(height) * channels > MAX_DECODED_BYTES {
        return Err(format!(
            "image is {width}x{height}, more than its decode may use"
        ));
    }
    Ok((width, height))
}

fn decode_failed(error: impl std::fmt::Display) -> AppError {
    AppError::validation_refused(
        crate::error_reasons::MEDIA_CACHED_JPEG_DECODE_FAILED,
        format!("failed to decode cached JPEG: {error}"),
    )
}

/// Lanczos3 on the stored sRGB values with alpha as a plain channel, byte
/// for byte as `image::imageops::resize` makes it.
pub(super) fn lanczos3(picture: &Rgba8, width: u32, height: u32) -> AppResult<Rgba8> {
    resample(picture, width, height, Filter::Lanczos3)
        .ok_or_else(|| AppError::Repository("resize produced no pixels".into()))
}
