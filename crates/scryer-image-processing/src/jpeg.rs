//! JPEG decoding through zune-jpeg.

use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

use super::{ImageResult, Rgba8, decode_failed};

/// RGBA output written by the decoder itself, and no side limit of the decoder's own: the caller's pixel
/// limit decides, and a JPEG side cannot pass 65,535 anyway.
fn options() -> DecoderOptions {
    DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(usize::from(u16::MAX))
        .set_max_height(usize::from(u16::MAX))
}

/// Decodes a JPEG to packed RGB8 with its width and height, after the same
/// refusals as [`decode_jpeg`]: three bytes a pixel, a quarter less than
/// RGBA, for a caller that resizes the rows and never needs alpha.
pub fn decode_jpeg_rgb(bytes: &[u8], max_pixels: u64) -> ImageResult<(u32, u32, Vec<u8>)> {
    let options = options().jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().map_err(decode_failed)?;
    let (width, height) = decoder
        .dimensions()
        .ok_or_else(|| decode_failed("no frame header"))?;
    let (width, height) = (width as u32, height as u32);
    let len = super::checked_len(width, height, max_pixels)? / 4 * 3;
    if decoder.output_buffer_size() != Some(len) {
        return Err(decode_failed("unexpected output size"));
    }
    let mut data = vec![0; len];
    decoder.decode_into(&mut data).map_err(decode_failed)?;
    Ok((width, height, data))
}

/// Decodes a JPEG to RGBA8, refusing it on its header's dimensions, before
/// any pixel buffer exists, when it has more than `max_pixels`. Grey and
/// CMYK JPEGs come out as RGB; alpha is opaque.
///
/// The decoder writes the alpha byte as it converts colour, which is
/// byte-identical to decoding RGB and spreading it in place, and 3.5 to 8 ms
/// faster on a 6 to 8 megapixel picture.
pub fn decode_jpeg(bytes: &[u8], max_pixels: u64) -> ImageResult<Rgba8> {
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options());
    decoder.decode_headers().map_err(decode_failed)?;
    let (width, height) = decoder
        .dimensions()
        .ok_or_else(|| decode_failed("no frame header"))?;
    let mut picture = Rgba8::new(width as u32, height as u32, max_pixels)?;
    if decoder.output_buffer_size() != Some(picture.as_bytes().len()) {
        return Err(decode_failed("unexpected output size"));
    }
    decoder
        .decode_into(picture.as_bytes_mut())
        .map_err(decode_failed)?;
    Ok(picture.known_opaque())
}
