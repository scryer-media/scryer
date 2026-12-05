//! Cached proxy JPEGs on [`Rgba8`]: the same decoder limits, orientation
//! and Lanczos3 downscale as the `image` path in `processor`. The caller
//! checks the input size, the target width and that the bytes are a JPEG.

use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

use super::artwork::{read_exif_orientation, scaled_height};
use super::sample::{Filter, resample};
use super::{ImageError, ImageResult, Rgba8, decode_failed, orient};

/// Longest side a cached JPEG may have.
const MAX_SIDE: u32 = 16_384;
/// Most bytes the decoded JPEG may take at its own channel count.
const MAX_DECODED_BYTES: u64 = 128 * 1024 * 1024;

/// The upright picture of a JPEG, downscaled to `width` when it is wider.
pub(crate) fn upright_jpeg(bytes: &[u8], width: u32) -> ImageResult<Rgba8> {
    let (source_width, source_height) = within_limits(bytes).map_err(decode_failed)?;
    let picture =
        super::jpeg::decode_jpeg(bytes, u64::from(source_width) * u64::from(source_height))?;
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

/// Lanczos3 on the stored sRGB values with alpha as a plain channel, byte
/// for byte as `image::imageops::resize` makes it.
pub(crate) fn lanczos3(picture: &Rgba8, width: u32, height: u32) -> ImageResult<Rgba8> {
    resample(picture, width, height, Filter::Lanczos3).ok_or(ImageError::NoPixels)
}
