//! PNG decoding and encoding through the `png` crate.

use std::io::Cursor;

use png::{BitDepth, ColorType, Decoder, Encoder, Limits, Transformations};
use scryer_application::{AppError, AppResult};

use super::{Rgba8, Rgba8View, decode_failed};

/// Bytes the decoder may allocate for its own state, per pixel allowed:
/// the most a 16-bit RGBA row buffer needs.
const DECODER_BYTES_PER_PIXEL: u64 = 8;

/// Decodes a PNG to RGBA8, refusing it on its `IHDR` dimensions, before any
/// pixel buffer exists, when it has more than `max_pixels`. Palette, grey
/// and 16-bit images come out as 8-bit RGBA; `tRNS` becomes alpha. An
/// animated PNG gives its default image.
pub(crate) fn decode_png(bytes: &[u8], max_pixels: u64) -> AppResult<Rgba8> {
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

/// Encodes 8-bit RGBA, lossless, at the crate's default compression.
pub(crate) fn encode_png(picture: Rgba8View<'_>) -> AppResult<Vec<u8>> {
    let packed;
    let data = match picture.as_packed() {
        Some(data) => data,
        None => {
            packed = picture.to_owned();
            packed.as_bytes()
        }
    };
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, picture.width(), picture.height());
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(encode_failed)?;
    writer.write_image_data(data).map_err(encode_failed)?;
    writer.finish().map_err(encode_failed)?;
    Ok(out)
}

fn encode_failed(error: png::EncodingError) -> AppError {
    AppError::Repository(format!("failed to encode PNG image: {error}"))
}
