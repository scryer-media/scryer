//! PNG decoding and encoding through the `png` crate.

use std::borrow::Cow;
use std::io::Cursor;

use png::{
    BitDepth, ColorType, Compression, Decoder, Encoder, Filter, Info, Limits, Transformations,
};

use super::{ImageError, ImageResult, Rgba8, Rgba8View, decode_failed};

/// Bytes the decoder may allocate for its own state, per pixel allowed:
/// the most a 16-bit RGBA row buffer needs.
const DECODER_BYTES_PER_PIXEL: u64 = 8;

/// Decodes a PNG to RGBA8, refusing it on its `IHDR` dimensions, before any
/// pixel buffer exists, when it has more than `max_pixels`. Palette, grey
/// and 16-bit images come out as 8-bit RGBA; `tRNS` becomes alpha. An
/// animated PNG gives its default image.
pub fn decode_png(bytes: &[u8], max_pixels: u64) -> ImageResult<Rgba8> {
    let limit = max_pixels.saturating_mul(DECODER_BYTES_PER_PIXEL);
    let limits = Limits {
        bytes: usize::try_from(limit).unwrap_or(usize::MAX),
    };
    let mut decoder = Decoder::new_with_limits(Cursor::new(bytes), limits);
    decoder.set_transformations(Transformations::normalize_to_color8());
    decoder.set_ignore_text_chunk(true);
    let mut reader = decoder.read_info().map_err(decode_failed)?;
    let (width, height) = (reader.info().width, reader.info().height);
    let mut picture = Rgba8::new(width, height, max_pixels)?;
    let (color, depth) = reader.output_color_type();
    let channels = color.samples();
    let len = reader
        .output_buffer_size()
        .filter(|len| depth == BitDepth::Eight && *len == picture.as_bytes().len() / 4 * channels)
        .ok_or_else(|| decode_failed("unexpected PNG output layout"))?;
    reader
        .next_frame(&mut picture.as_bytes_mut()[..len])
        .map_err(decode_failed)?;
    super::expand_to_rgba(picture.as_bytes_mut(), channels);
    // Grey and RGB output has no alpha: `tRNS` would have added one.
    Ok(if channels % 2 == 1 {
        picture.known_opaque()
    } else {
        picture
    })
}

/// How hard [`encode_png_with`] compresses. Every level picks each row's
/// filter adaptively; the levels are the `png` crate's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PngCompression {
    /// Quick, for a PNG made on request and not kept.
    Fast,
    /// The `png` crate's default.
    Balanced,
    /// Smallest and slowest, for a PNG that is kept or sent.
    High,
}

/// Encodes 8-bit RGBA, lossless, at the `png` crate's default compression.
pub fn encode_png(picture: Rgba8View<'_>) -> ImageResult<Vec<u8>> {
    encode_png_with(picture, PngCompression::Balanced, None)
}

/// Encodes 8-bit RGBA, lossless, at `compression`, with `exif` (a TIFF
/// block) as an `eXIf` chunk when it is given and not empty.
pub fn encode_png_with(
    picture: Rgba8View<'_>,
    compression: PngCompression,
    exif: Option<&[u8]>,
) -> ImageResult<Vec<u8>> {
    let packed;
    let data = match picture.as_packed() {
        Some(data) => data,
        None => {
            packed = picture.to_owned();
            packed.as_bytes()
        }
    };
    let mut info = Info::with_size(picture.width(), picture.height());
    info.exif_metadata = exif.filter(|exif| !exif.is_empty()).map(Cow::Borrowed);
    let mut out = Vec::new();
    let mut encoder = Encoder::with_info(&mut out, info).map_err(encode_failed)?;
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_compression(match compression {
        PngCompression::Fast => Compression::Fast,
        PngCompression::Balanced => Compression::Balanced,
        PngCompression::High => Compression::High,
    });
    encoder.set_filter(Filter::Adaptive);
    let mut writer = encoder.write_header().map_err(encode_failed)?;
    writer.write_image_data(data).map_err(encode_failed)?;
    writer.finish().map_err(encode_failed)?;
    Ok(out)
}

fn encode_failed(error: png::EncodingError) -> ImageError {
    ImageError::EncodeFailed(format!("PNG image: {error}"))
}
