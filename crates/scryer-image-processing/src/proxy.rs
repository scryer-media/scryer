//! Cached proxy JPEGs on [`Rgba8`]: the same decoder limits and orientation
//! as the `image` path in `processor`, downscaled by the crate's one
//! resize. The caller checks the input size, the target width and that the
//! bytes are a JPEG.

use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

use super::artwork::{read_exif_orientation, scaled_height};
use super::{ImageError, ImageResult, Kernel, Lanes, OpaqueResize, Rgba8, decode_failed, orient};

/// Longest side a cached JPEG may have.
const MAX_SIDE: u32 = 16_384;
/// Most bytes the decoded JPEG may take at its own channel count.
const MAX_DECODED_BYTES: u64 = 128 * 1024 * 1024;

/// The upright picture of a JPEG, downscaled to `width` when it is wider.
///
/// A downscale decodes to RGB and pushes the upright rows straight into
/// the resize, so neither an RGBA copy nor an upright copy of the source
/// is made.
pub fn upright_jpeg(bytes: &[u8], width: u32) -> ImageResult<Rgba8> {
    // Refused on its frame header alone, before any other header is read.
    super::jpeg_sampling::refuse_unsupported_jpeg_sampling(bytes)?;
    let (source_width, source_height) = within_limits(bytes).map_err(decode_failed)?;
    let max_pixels = u64::from(source_width) * u64::from(source_height);
    let orientation = read_exif_orientation(bytes).unwrap_or(1);
    let upright = if (5..=8).contains(&orientation) {
        (source_height, source_width)
    } else {
        (source_width, source_height)
    };
    let width = width.min(upright.0);
    if width == upright.0 {
        let picture = super::jpeg::decode_jpeg(bytes, max_pixels)?;
        return Ok(orient::orient(picture, orientation));
    }
    let size = (width, scaled_height(upright.0, upright.1, width));
    let resize = || OpaqueResize::new(Kernel::dispatched(), Lanes::Rgb, upright, &[size]);
    if !(3..=8).contains(&orientation) {
        let mut resize = resize()?;
        // Upright rows are the stored rows, mirrored for 2: they go into
        // the resize as the decoder hands them over, so no whole-image
        // buffer is made.
        let mut mirrored = Vec::new();
        super::jpeg::decode_jpeg_rows(bytes, max_pixels, |row| {
            if orientation != 2 {
                return resize.push(row);
            }
            mirrored.clear();
            mirrored.extend(row.chunks_exact(3).rev().flatten());
            resize.push(&mirrored)
        })?;
        return resize.finish()?.pop().ok_or(ImageError::NoPixels);
    }
    // The resize is built after the decode, so its buffers never sit beside
    // a progressive decoder's coefficients.
    let (stored_width, stored_height, rgb) = super::jpeg::decode_jpeg_rgb(bytes, max_pixels)?;
    let mut resize = resize()?;
    orient::for_each_upright_row(
        &rgb,
        (stored_width as usize, stored_height as usize),
        3,
        orientation,
        |row| resize.push(row),
    )?;
    drop(rgb);
    resize.finish()?.pop().ok_or(ImageError::NoPixels)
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

/// `picture` resized to `width` by `height` by the crate's one resize:
/// Lanczos3 in sRGB gamma, premultiplied when it has alpha; see
/// [`artwork::resize`](super::artwork::resize).
pub fn lanczos3(picture: &Rgba8, width: u32, height: u32) -> ImageResult<Rgba8> {
    super::artwork::resize(picture.view(), width, height)
}
