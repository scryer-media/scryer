//! JPEG decoding through Scryer's zune-jpeg fork. Every decode starts in
//! [`decoder`], which refuses the one sampling layout still refused ahead
//! of the decoder before it reads the stream, and has the decoder refuse a
//! JPEG whose data ends before its last pixel instead of filling the rest.

use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;
use zune_jpeg::errors::DecodeErrors;

use super::jpeg_sampling::refuse_unsupported_jpeg_sampling;
use super::{ImageError, ImageResult, Rgba8, decode_failed};

/// RGBA output written by the decoder itself, and no side limit of the decoder's own: the caller's pixel
/// limit decides, and a JPEG side cannot pass 65,535 anyway.
fn options() -> DecoderOptions {
    DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(usize::from(u16::MAX))
        .set_max_height(usize::from(u16::MAX))
}

/// A decoder's refusal or failure: data that ends before the last pixel is
/// [`ImageError::JpegTruncated`], anything else a failed decode.
fn decode_error(error: DecodeErrors) -> ImageError {
    match error {
        DecodeErrors::Truncated => ImageError::JpegTruncated,
        error => decode_failed(error),
    }
}

/// A decoder over `bytes` with its headers read and its dimensions, once
/// the sampling guard has let the stream through. The decoder refuses data
/// that ends before the last pixel.
fn decoder(
    bytes: &[u8],
    options: DecoderOptions,
) -> ImageResult<(JpegDecoder<ZCursor<&[u8]>>, u32, u32)> {
    refuse_unsupported_jpeg_sampling(bytes)?;
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.set_refuse_truncated(true);
    decoder.decode_headers().map_err(decode_error)?;
    let (width, height) = decoder
        .dimensions()
        .ok_or_else(|| decode_failed("no frame header"))?;
    Ok((decoder, width as u32, height as u32))
}

/// Decodes a JPEG to packed RGB8 with its width and height, after the same
/// refusals as [`decode_jpeg`]: three bytes a pixel, a quarter less than
/// RGBA, for a caller that resizes the rows and never needs alpha.
pub fn decode_jpeg_rgb(bytes: &[u8], max_pixels: u64) -> ImageResult<(u32, u32, Vec<u8>)> {
    let (mut decoder, width, height) =
        decoder(bytes, options().jpeg_set_out_colorspace(ColorSpace::RGB))?;
    let len = super::checked_len(width, height, max_pixels)? / 4 * 3;
    if decoder.output_buffer_size() != Some(len) {
        return Err(decode_failed("unexpected output size"));
    }
    let mut data = vec![0; len];
    decoder.decode_into(&mut data).map_err(decode_error)?;
    Ok((width, height, data))
}

/// Decodes a JPEG to packed RGB8 rows, top to bottom, handing each to
/// `push` as the decoder produces it, after the same refusals as
/// [`decode_jpeg`]; returns the stored width and height. No whole-image
/// output buffer exists: a baseline JPEG is held one MCU row at a time, a
/// progressive one only as the decoder's coefficients. Stops handing rows
/// over at the first error `push` returns, and returns that error. A JPEG
/// whose data ends early may have handed over its complete first rows
/// before it is refused; the caller discards them with the refusal.
pub fn decode_jpeg_rows(
    bytes: &[u8],
    max_pixels: u64,
    mut push: impl FnMut(&[u8]) -> ImageResult<()>,
) -> ImageResult<(u32, u32)> {
    let (mut decoder, width, height) =
        decoder(bytes, options().jpeg_set_out_colorspace(ColorSpace::RGB))?;
    super::checked_len(width, height, max_pixels)?;
    let mut refused = None;
    decoder
        .decode_rows(&mut |row| {
            if refused.is_none()
                && let Err(error) = push(row)
            {
                refused = Some(error);
            }
        })
        .map_err(decode_error)?;
    match refused {
        Some(error) => Err(error),
        None => Ok((width, height)),
    }
}

/// Decodes a JPEG to RGBA8, refusing it on its header's dimensions, before
/// any pixel buffer exists, when it has more than `max_pixels`. Grey and
/// CMYK JPEGs come out as RGB; alpha is opaque.
///
/// The decoder writes the alpha byte as it converts colour, which is
/// byte-identical to decoding RGB and spreading it in place, and 3.5 to 8 ms
/// faster on a 6 to 8 megapixel picture.
pub fn decode_jpeg(bytes: &[u8], max_pixels: u64) -> ImageResult<Rgba8> {
    let (mut decoder, width, height) = decoder(bytes, options())?;
    let mut picture = Rgba8::new(width, height, max_pixels)?;
    if decoder.output_buffer_size() != Some(picture.as_bytes().len()) {
        return Err(decode_failed("unexpected output size"));
    }
    decoder
        .decode_into(picture.as_bytes_mut())
        .map_err(decode_error)?;
    Ok(picture.known_opaque())
}
