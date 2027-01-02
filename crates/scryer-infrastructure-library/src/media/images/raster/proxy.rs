//! Cached proxy JPEGs on [`Rgba8`]: the same decoder limits and orientation
//! as the `image` path in `processor`, downscaled as all artwork is. The caller checks the input size, the target width and that the
//! bytes are a JPEG.

use image_resize_turbo::ResizeOptions;

use super::artwork::{read_exif_orientation, scaled_height};
use super::jpeg_reduced::resize_jpeg_with;
use super::{ImageError, ImageResult, Rgba8, decode_failed, orient};

/// Longest side a cached JPEG may have.
const MAX_SIDE: u32 = 16_384;
/// Most bytes the decoded JPEG may take at its own channel count.
const MAX_DECODED_BYTES: u64 = 128 * 1024 * 1024;
/// Most bytes its resize may hold, with the picture it makes: the widest proxy
/// of the tallest JPEG takes two thirds of it.
const MAX_RESIZE_BYTES: usize = 128 * 1024 * 1024;

/// The upright picture of a JPEG, downscaled to `width` when it is wider.
///
/// The rows go from the decoder into the resize as
/// [`resize_jpeg_rows`](super::jpeg::resize_jpeg_rows) takes them, always
/// from the full size. `progressive` chooses how they are decoded from a progressive JPEG.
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
    let sizes = [size];
    let options = ResizeOptions::new().with_max_memory(MAX_RESIZE_BYTES);
    resize_jpeg_with(
        bytes,
        max_pixels,
        progressive,
        orientation,
        None,
        &sizes,
        &options,
    )?
    .pop()
    .ok_or(ImageError::NoPixels)
}

/// The header's dimensions, after the side and decoded-size limits.
pub(crate) fn within_limits(bytes: &[u8]) -> Result<(u32, u32), String> {
    let still = jpeg_turbo::read(bytes, super::jpeg::limits(u64::MAX))
        .map_err(|error| error.to_string())?;
    let (width, height) = (still.width(), still.height());
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(format!(
            "image is {width}x{height}, a side above {MAX_SIDE}"
        ));
    }
    let channels = if still.is_monochrome() { 1 } else { 3 };
    if u64::from(width) * u64::from(height) * channels > MAX_DECODED_BYTES {
        return Err(format!(
            "image is {width}x{height}, more than its decode may use"
        ));
    }
    Ok((width, height))
}
