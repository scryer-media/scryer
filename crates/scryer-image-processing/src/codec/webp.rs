//! WebP through zenwebp: lossy encoding from borrowed RGBA pixels, and
//! decoding into a buffer the caller owns.

use zenwebp::{
    CostModel, DecodeConfig, DecodeRequest, EncodeRequest, Limits, LossyConfig, PixelLayout,
    SharpYuvConfig, detect,
};

use crate::{ImageError, ImageResult, decode_failed};

/// The encoder's compression effort for lossy output: its default, the
/// balance between size and speed.
const LOSSY_METHOD: u8 = 4;

/// The largest edge a lossy WebP can have.
const MAX_DIMENSION: u32 = 16_383;

/// Floor for the memory one decoder allocation may take. A small lossless
/// picture can need more for its entropy tables than for its pixels.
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
/// fully opaque image is written without an alpha channel. The pixels are
/// borrowed; the encoder keeps only its own half-resolution-chroma planes
/// while it encodes.
pub fn encode_webp_lossy(
    rgba: &[u8],
    width: u32,
    height: u32,
    quality: f32,
    chroma: WebpChroma,
    exif: Option<&[u8]>,
) -> ImageResult<Vec<u8>> {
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
    let mut config = LossyConfig::new()
        .with_quality(quality)
        .with_method(LOSSY_METHOD);
    // Spend bits the way libwebp does, so a quality means the same picture
    // and size here as in any other WebP tool.
    config.cost_model = CostModel::StrictLibwebpParity;
    config.sharp_yuv = match chroma {
        WebpChroma::Standard => None,
        WebpChroma::Sharp => Some(SharpYuvConfig::default()),
    };
    let mut request = EncodeRequest::lossy(&config, rgba, PixelLayout::Rgba8, width, height);
    if let Some(exif) = exif {
        request = request.with_exif(exif);
    }
    request
        .encode()
        .map_err(|error| encode_failed(error.error()))
}

/// Width and height of a WebP image, from its header.
pub fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let header = read_header(bytes)?;
    Some((header.width, header.height))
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
    let (width, height) = (header.width, header.height);
    let pixels = u64::from(width) * u64::from(height);
    if pixels > max_pixels {
        return Err(ImageError::DimensionsTooLarge {
            width,
            height,
            max_pixels,
            pixels,
        });
    }
    if header.has_animation {
        return Err(decode_failed("animated WebP is not a still image"));
    }
    let len = pixels
        .checked_mul(4)
        .and_then(|len| usize::try_from(len).ok())
        .ok_or_else(|| decode_failed("WebP image is too large to decode"))?;
    // The decoder reads the header again: hold it to the size checked here.
    let config = DecodeConfig::default().limits(
        Limits::default()
            .max_dimensions(width, height)
            .max_total_pixels(pixels)
            .max_file_size(bytes.len() as u64)
            .max_memory((len as u64).max(MIN_DECODE_MEMORY)),
    );
    out.clear();
    out.resize(len, 0);
    match DecodeRequest::new(&config, bytes).decode_rgba_into(out) {
        Ok(decoded) if decoded == (width, height) => Ok(decoded),
        Ok(_) => {
            out.clear();
            Err(decode_failed("WebP image does not match its header"))
        }
        Err(error) => {
            out.clear();
            Err(decode_failed(error.error()))
        }
    }
}

/// What the container and bitstream headers declare, for a picture with
/// pixels in it.
fn read_header(bytes: &[u8]) -> Option<detect::WebPProbe> {
    detect::probe(bytes)
        .ok()
        .filter(|header| header.width > 0 && header.height > 0)
}

fn encode_failed(detail: impl std::fmt::Display) -> ImageError {
    ImageError::EncodeFailed(format!("WebP image: {detail}"))
}
