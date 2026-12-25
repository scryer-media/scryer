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
use super::{
    ImageError, ImageResult, Kernel, Lanes, OpaqueResize, Rgba8, RowSink, decode_failed, orient,
};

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
#[allow(clippy::type_complexity)]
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
/// RGBA. The whole decode the streamed rows are held to.
#[cfg(test)]
pub(crate) fn decode_jpeg_rgb(bytes: &[u8], max_pixels: u64) -> ImageResult<(u32, u32, Vec<u8>)> {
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

/// The stored width and height of a JPEG, after every refusal of
/// [`decode_jpeg`] that needs no pixel: the sampling guard, its headers and
/// `max_pixels`. Reads no scan data.
pub fn jpeg_dimensions(bytes: &[u8], max_pixels: u64) -> ImageResult<(u32, u32)> {
    let (_, width, height) = row_decoder(bytes, max_pixels)?;
    Ok((width, height))
}

/// How a progressive JPEG is decoded into rows. A baseline JPEG is decoded
/// one MCU row at a time either way, and the pixels are the same either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressiveRows {
    /// Band by band: two passes over the scans, holding a small map of the
    /// coefficients and one MCU row of them. A fraction of the memory of
    /// [`WholePlanes`](Self::WholePlanes), and about twice its decode time.
    /// The decoder still takes its whole planes when the image is too small
    /// for bands to hold less.
    Banded,
    /// With the whole image's coefficient planes held until the last scan:
    /// the faster decode, and the more memory.
    WholePlanes,
}

/// A decoder for RGB8 rows, refused past `max_pixels` before any pixel.
#[allow(clippy::type_complexity)]
fn row_decoder(
    bytes: &[u8],
    max_pixels: u64,
) -> ImageResult<(JpegDecoder<ZCursor<&[u8]>>, u32, u32)> {
    let (decoder, width, height) =
        decoder(bytes, options().jpeg_set_out_colorspace(ColorSpace::RGB))?;
    super::checked_len(width, height, max_pixels)?;
    Ok((decoder, width, height))
}

/// Decodes a JPEG to packed RGB8 rows, top to bottom, handing each to
/// `push` as the decoder produces it, after the same refusals as
/// [`decode_jpeg`]; returns the stored width and height. No whole-image
/// output buffer exists: a baseline JPEG is held one MCU row at a time, a
/// progressive one only as the decoder's coefficients. Stops handing rows
/// over at the first error `push` returns, and returns that error. A JPEG
/// whose data ends early may have handed over its complete first rows
/// before it is refused; the caller discards them with the refusal.
/// `progressive` chooses how a progressive JPEG's coefficients are held.
#[cfg(test)]
pub(crate) fn decode_jpeg_rows(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    push: impl FnMut(&[u8]) -> ImageResult<()>,
) -> ImageResult<(u32, u32)> {
    let (decoder, width, height) = row_decoder(bytes, max_pixels)?;
    push_rows(decoder, progressive, push)?;
    Ok((width, height))
}

/// An upright JPEG resized to each of `sizes` by the crate's one resize, a
/// size equal to the picture's leaving its pixels as they are: the same
/// pixels as [`decode_jpeg`] turned upright for EXIF `orientation`, through
/// [`resize_many`](crate::artwork::resize_many). Refused as
/// [`jpeg_dimensions`] refuses, before anything is held.
///
/// Upright rows are the stored rows, mirrored for orientation 2: they go
/// from the decoder straight into the resize, and no whole source exists.
/// Orientations 3 to 8 need the last stored row first, so those are held as
/// RGB, without an upright copy; the resize is made after that decode, so
/// its buffers are never beside the decoder's.
pub fn resize_jpeg_rows(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
    sizes: &[(u32, u32)],
) -> ImageResult<Vec<Rgba8>> {
    feed_jpeg_rows(bytes, max_pixels, progressive, orientation, |upright| {
        OpaqueResize::new(Kernel::dispatched(), Lanes::Rgb, upright, sizes)
    })?
    .finish()
}

/// [`resize_jpeg_rows`] handing the rows of each size to its sink as they
/// are made, so that no resized picture is held either.
pub fn resize_jpeg_rows_into(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
    targets: Vec<((u32, u32), &mut dyn RowSink)>,
) -> ImageResult<()> {
    feed_jpeg_rows(bytes, max_pixels, progressive, orientation, |upright| {
        OpaqueResize::into_sinks(Kernel::dispatched(), upright, targets)
    })?
    .finish()
    .map(drop)
}

/// The resize that `resize` makes for the upright size, fed every upright
/// row.
fn feed_jpeg_rows<'s>(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
    resize: impl FnOnce((u32, u32)) -> ImageResult<OpaqueResize<'s>>,
) -> ImageResult<OpaqueResize<'s>> {
    let (decoder, width, height) = row_decoder(bytes, max_pixels)?;
    let stored = (width as usize, height as usize);
    let upright = orient::upright_size((width, height), orientation);
    if (3..=8).contains(&orientation) {
        let mut rgb = Vec::with_capacity(stored.0 * stored.1 * 3);
        push_rows(decoder, progressive, |row| {
            rgb.extend_from_slice(row);
            Ok(())
        })?;
        let mut resize = resize(upright)?;
        orient::for_each_upright_row(&rgb, stored, 3, orientation, |row| resize.push(row))?;
        return Ok(resize);
    }
    let mut resize = resize(upright)?;
    let mut flipped = Vec::new();
    push_rows(decoder, progressive, |row| {
        if orientation != 2 {
            return resize.push(row);
        }
        flipped.clear();
        flipped.extend(row.as_chunks::<3>().0.iter().rev().flatten());
        resize.push(&flipped)
    })?;
    Ok(resize)
}

/// Hands every row `decoder` produces to `push`, stopping at the first
/// error `push` returns and returning it.
fn push_rows(
    mut decoder: JpegDecoder<ZCursor<&[u8]>>,
    progressive: ProgressiveRows,
    mut push: impl FnMut(&[u8]) -> ImageResult<()>,
) -> ImageResult<()> {
    decoder.set_progressive_bands(progressive == ProgressiveRows::Banded);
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
        None => Ok(()),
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
