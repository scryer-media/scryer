//! Cached proxy JPEGs on [`Rgba8`]: the same decoder limits and orientation
//! as the `image` path in `processor`, downscaled by the crate's one
//! resize. The caller checks the input size, the target width and that the
//! bytes are a JPEG.

use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

use super::artwork::{read_exif_orientation, scaled_height};
use super::{ImageError, ImageResult, Rgba8, decode_failed, orient};

/// Longest side a cached JPEG may have.
const MAX_SIDE: u32 = 16_384;
/// Most bytes the decoded JPEG may take at its own channel count.
const MAX_DECODED_BYTES: u64 = 128 * 1024 * 1024;

/// The upright picture of a JPEG, downscaled to `width` when it is wider.
///
/// The rows go from the decoder into the resize as
/// [`resize_jpeg_rows`](super::jpeg::resize_jpeg_rows) takes them.
/// `progressive` chooses how they are decoded from a progressive JPEG.
pub fn upright_jpeg(
    bytes: &[u8],
    width: u32,
    progressive: super::jpeg::ProgressiveRows,
) -> ImageResult<Rgba8> {
    // Refused on its frame header alone, before any other header is read.
    super::jpeg_sampling::refuse_unsupported_jpeg_sampling(bytes)?;
    let source = within_limits(bytes).map_err(decode_failed)?;
    let max_pixels = u64::from(source.0) * u64::from(source.1);
    let orientation = read_exif_orientation(bytes).unwrap_or(1);
    let upright = orient::upright_size(source, orientation);
    let width = width.min(upright.0);
    let size = (width, scaled_height(upright.0, upright.1, width));
    super::jpeg::resize_jpeg_rows(bytes, max_pixels, progressive, orientation, &[size])?
        .pop()
        .ok_or(ImageError::NoPixels)
}

/// The header's dimensions, after the side and decoded-size limits.
pub(crate) fn within_limits(bytes: &[u8]) -> Result<(u32, u32), String> {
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
