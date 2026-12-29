//! WebP through webp-turbo: lossy encoding from borrowed or owned RGBA
//! pixels, and decoding into a buffer the caller owns.

use std::borrow::Cow;
use std::error::Error;

use webp_turbo::{
    AlphaOutput, DecodeLimits, EncodeOptions, Image, Lossy, MAX_DIMENSION, encode_rgba8, read,
};

use crate::media::images::raster::{ImageError, ImageResult, decode_failed};

/// The encoder's compression effort for lossy output: its default, the
/// balance between size and speed.
const LOSSY_METHOD: u8 = 4;

/// Floor for the memory a decode may take beside the pixels it writes. A small
/// lossless picture can need more for its entropy tables than for its pixels.
const MIN_DECODE_MEMORY: u64 = 256 * 1024 * 1024;

/// How lossy WebP turns RGB into its half-resolution chroma.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebpChroma {
    /// The plain conversion.
    Standard,
    /// The sharp conversion, which keeps saturated colour edges crisper at
    /// the cost of encode time.
    Sharp,
}

/// Encode `rgba` (straight alpha, `width * 4` bytes a row) as lossy WebP at
/// `quality` (0 to 100) with `chroma`, with `exif` attached when given. A
/// fully opaque image is written without an alpha channel. The pixels
/// may be borrowed or owned: the encoder converts them to its own
/// half-resolution-chroma planes first, and an owned buffer is freed then,
/// before the encode takes most of its memory. The file is the same either
/// way.
pub fn encode_webp_lossy<'a>(
    rgba: impl Into<Cow<'a, [u8]>>,
    width: u32,
    height: u32,
    quality: f32,
    chroma: WebpChroma,
    exif: Option<&[u8]>,
) -> ImageResult<Vec<u8>> {
    let rgba = rgba.into();
    if !(1..=MAX_DIMENSION).contains(&width) || !(1..=MAX_DIMENSION).contains(&height) {
        return Err(encode_failed(format!(
            "{width}x{height} is not a WebP size"
        )));
    }
    if rgba.len() as u64 != u64::from(width) * u64::from(height) * 4 {
        return Err(encode_failed("pixel buffer does not match the image size"));
    }
    if !(0.0..=100.0).contains(&quality) {
        return Err(encode_failed(format!("{quality} is not a WebP quality")));
    }
    // The encoder spends bits the way libwebp does, so a quality means the
    // same picture and size here as in any other WebP tool.
    let lossy = Lossy::new(quality)
        .with_method(LOSSY_METHOD)
        .with_sharp_yuv(chroma == WebpChroma::Sharp);
    let mut options = EncodeOptions::new(lossy);
    if let Some(exif) = exif {
        options = options.with_exif(exif);
    }
    encode_rgba8(rgba, width, height, &options).map_err(encode_failed)
}

/// Width and height of a WebP image, from its header.
#[cfg(test)]
pub fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let header = read_header(bytes)?;
    Some((header.width(), header.height()))
}

/// Decode a WebP still into `out` as straight-alpha RGBA8, rows packed,
/// reusing `out`'s allocation. Refused before decoding when the header
/// declares more than `max_pixels`. An animation is not a still and is
/// refused.
pub fn decode_webp_into(
    bytes: &[u8],
    max_pixels: u64,
    out: &mut Vec<u8>,
) -> ImageResult<(u32, u32)> {
    let header = read_header(bytes).ok_or_else(|| decode_failed("failed to read WebP header"))?;
    let (width, height) = (header.width(), header.height());
    let pixels = u64::from(width) * u64::from(height);
    if pixels > max_pixels {
        return Err(ImageError::DimensionsTooLarge {
            width,
            height,
            max_pixels,
            pixels,
        });
    }
    if header.is_animated() {
        return Err(decode_failed("animated WebP is not a still image"));
    }
    let len = pixels
        .checked_mul(4)
        .and_then(|len| usize::try_from(len).ok())
        .ok_or_else(|| decode_failed("WebP image is too large to decode"))?;
    // The memory limit follows from the size, so the headers are read again
    // under it. What a lossless picture takes is counted as it is decoded.
    let limits = DecodeLimits::new(pixels).with_max_memory((len as u64).max(MIN_DECODE_MEMORY));
    let image = read(bytes, limits).map_err(refused)?;
    out.clear();
    out.resize(len, 0);
    if let Err(error) = image.write_rgba8(out, AlphaOutput::Straight) {
        out.clear();
        return Err(refused(error));
    }
    Ok((width, height))
}

/// What the container and bitstream headers declare, whatever the size. One
/// without pixels is refused. Nothing is decoded or allocated for the picture.
fn read_header(bytes: &[u8]) -> Option<Image<'_>> {
    read(bytes, DecodeLimits::new(u64::MAX)).ok()
}

/// The decoder's error, with the rule the file breaks when it names one.
fn refused(error: webp_turbo::DecodeError) -> ImageError {
    match error.source() {
        Some(cause) => decode_failed(format_args!("{error}: {cause}")),
        None => decode_failed(error),
    }
}

fn encode_failed(detail: impl std::fmt::Display) -> ImageError {
    ImageError::EncodeFailed(format!("WebP image: {detail}"))
}
