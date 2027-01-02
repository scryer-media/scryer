//! JPEG decoding through jpeg-turbo. Every decode starts in [`open`], which
//! refuses the one sampling layout still refused ahead of the decoder before
//! it reads the stream, and has the decoder refuse a JPEG whose data ends
//! before its last pixel instead of filling the rest.

use image_resize_turbo::{OpaqueResize, RowSink};
use jpeg_turbo::{DecodeError, DecodeLimits, Still};

use super::jpeg_reduced::{KEEP, resize_jpeg_keeping, resize_jpeg_keeping_into};
use super::jpeg_sampling::refuse_unsupported_jpeg_sampling;
use super::{ImageError, ImageResult, Rgba8, decode_failed, orient};

/// `max_pixels` alone: a JPEG side cannot pass 65,535 and the caller bounds
/// the file, so neither a side nor the metadata has a limit of its own. The
/// decoder keeps its own limit on the scans of a progressive JPEG.
pub(crate) fn limits(max_pixels: u64) -> DecodeLimits {
    DecodeLimits::new(max_pixels).with_max_metadata_bytes(u64::MAX)
}

/// A decoder's refusal or failure: data that ends before the last pixel is
/// [`ImageError::JpegTruncated`], a picture past the caller's limit
/// [`ImageError::DimensionsTooLarge`], and anything else about the file a
/// failed decode.
impl From<DecodeError> for ImageError {
    fn from(error: DecodeError) -> Self {
        match error {
            DecodeError::Truncated => Self::JpegTruncated,
            DecodeError::TooLarge {
                width,
                height,
                limits,
            } => Self::DimensionsTooLarge {
                width,
                height,
                max_pixels: limits.max_pixels(),
                pixels: u64::from(width) * u64::from(height),
            },
            DecodeError::TooMuchMemory { estimate, limits } => Self::DecodeTooMuchMemory {
                estimate,
                max_memory: limits.max_memory(),
            },
            DecodeError::OutOfMemory => Self::Decoder(error.to_string()),
            DecodeError::Malformed(what) => decode_failed(format_args!("{error}: {what}")),
            DecodeError::Unsupported(what) => decode_failed(format_args!("{error}: {what}")),
            error => decode_failed(error),
        }
    }
}

/// `bytes` with its headers read, within `max_pixels`, once the sampling
/// guard has let the stream through.
pub(crate) fn open(bytes: &[u8], max_pixels: u64) -> ImageResult<Still<'_>> {
    refuse_unsupported_jpeg_sampling(bytes)?;
    Ok(jpeg_turbo::read(bytes, limits(max_pixels))?)
}

/// Decodes a JPEG to packed RGB8 with its width and height, after the same
/// refusals as [`decode_jpeg`]: three bytes a pixel, a quarter less than
/// RGBA. The whole decode the streamed rows are held to.
#[cfg(test)]
pub(crate) fn decode_jpeg_rgb(bytes: &[u8], max_pixels: u64) -> ImageResult<(u32, u32, Vec<u8>)> {
    let still = open(bytes, max_pixels)?;
    Ok((still.width(), still.height(), still.to_rgb8()?))
}

/// The stored width and height of a JPEG, after every refusal of
/// [`decode_jpeg`] that needs no pixel: the sampling guard, its headers and
/// `max_pixels`. The scans are walked for their markers, not decoded.
pub fn jpeg_dimensions(bytes: &[u8], max_pixels: u64) -> ImageResult<(u32, u32)> {
    let still = open(bytes, max_pixels)?;
    Ok((still.width(), still.height()))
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
    /// the faster decode, and the more memory. Only tests ask for it.
    #[cfg(test)]
    WholePlanes,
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
    let still = open(bytes, max_pixels)?;
    let size = (still.width(), still.height());
    push_rows(still, progressive, push)?;
    Ok(size)
}

/// An upright JPEG resized to each of `sizes`, a size equal to the picture's
/// leaving its pixels as they are. Refused as [`jpeg_dimensions`] refuses,
/// before anything is held.
///
/// A picture at least six times as large as the largest of `sizes` is decoded
/// at a half or a quarter of its size, three times that size or more, and the
/// resize starts from there. From any other the pixels are those of
/// [`decode_jpeg`] turned upright for EXIF `orientation`, through
/// [`resize_many`](crate::media::images::raster::artwork::resize_many).
///
/// For orientations 1 and 2 the rows go from the decoder straight into the
/// resize, and no whole source exists. Orientations 3 to 8 need the last
/// stored row first, so those are held as RGB, without an upright copy.
pub fn resize_jpeg_rows(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
    sizes: &[(u32, u32)],
) -> ImageResult<Vec<Rgba8>> {
    resize_jpeg_keeping(bytes, max_pixels, progressive, orientation, KEEP, sizes)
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
    resize_jpeg_keeping_into(bytes, max_pixels, progressive, orientation, KEEP, targets)
}

/// The resize that `resize` makes for the upright size, fed every upright
/// row of `still` at the size it is to be decoded at.
pub(crate) fn feed_still_rows<'s>(
    still: Still<'_>,
    progressive: ProgressiveRows,
    orientation: u16,
    resize: impl FnOnce((u32, u32)) -> ImageResult<OpaqueResize<'s>>,
) -> ImageResult<OpaqueResize<'s>> {
    orient::feed_upright_rows(
        (still.scaled_width(), still.scaled_height()),
        3,
        orientation,
        |push| push_rows(still, progressive, push),
        resize,
        |resize, row| Ok(resize.push(row)?),
    )
}

/// Hands every row of `still` to `push`, stopping at the first error `push`
/// returns and returning it.
fn push_rows(
    still: Still<'_>,
    progressive: ProgressiveRows,
    mut push: impl FnMut(&[u8]) -> ImageResult<()>,
) -> ImageResult<()> {
    still
        .with_progressive_bands(progressive == ProgressiveRows::Banded)
        .decode_rgb_rows(|row| push(row.pixels()))
}

/// Decodes a JPEG to RGBA8 turned upright for EXIF `orientation`, with the
/// pixels of [`decode_jpeg`] and its refusals. The decoder's rows are written
/// straight to where they belong in the upright picture, which is the only
/// whole picture there is: a turned one has no second copy, and `progressive`
/// chooses what a progressive JPEG's coefficients take beside it.
pub fn decode_jpeg_upright(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
) -> ImageResult<Rgba8> {
    let still = open(bytes, max_pixels)?;
    let (w, h) = (still.width() as usize, still.height() as usize);
    let (width, height) = orient::upright_size((still.width(), still.height()), orientation);
    let mut picture = Rgba8::new(width, height, max_pixels)?;
    let out = picture.as_bytes_mut().as_chunks_mut::<4>().0;
    let mut sy = 0;
    push_rows(still, progressive, |row| {
        let row = row.as_chunks::<3>().0;
        if row.len() != w {
            return Err(ImageError::RowLength {
                expected: w * 3,
                actual: row.len() * 3,
            });
        }
        if sy == h {
            return Err(ImageError::RowCount {
                expected: h as u32,
                pushed: h as u32 + 1,
            });
        }
        let rgba = |&[r, g, b]: &[u8; 3]| [r, g, b, 255];
        match orientation {
            // Turned: a stored row is a column of the upright picture, read
            // down or up, from the left or from the right.
            5..=8 => {
                let x = if matches!(orientation, 6 | 7) {
                    h - 1 - sy
                } else {
                    sy
                };
                let up = matches!(orientation, 7 | 8);
                for (sx, pixel) in row.iter().enumerate() {
                    let y = if up { w - 1 - sx } else { sx };
                    out[y * h + x] = rgba(pixel);
                }
            }
            _ => {
                let y = if matches!(orientation, 3 | 4) {
                    h - 1 - sy
                } else {
                    sy
                };
                let to = &mut out[y * w..][..w];
                if matches!(orientation, 2 | 3) {
                    to.iter_mut()
                        .rev()
                        .zip(row)
                        .for_each(|(to, pixel)| *to = rgba(pixel));
                } else {
                    to.iter_mut()
                        .zip(row)
                        .for_each(|(to, pixel)| *to = rgba(pixel));
                }
            }
        }
        sy += 1;
        Ok(())
    })?;
    if sy != h {
        return Err(ImageError::RowCount {
            expected: h as u32,
            pushed: sy as u32,
        });
    }
    Ok(picture.known_opaque())
}

/// Decodes a JPEG to RGBA8, refusing it on its header's dimensions, before
/// any pixel buffer exists, when it has more than `max_pixels`. Grey and
/// CMYK JPEGs come out as RGB; alpha is opaque.
#[cfg(test)]
pub fn decode_jpeg(bytes: &[u8], max_pixels: u64) -> ImageResult<Rgba8> {
    let still = open(bytes, max_pixels)?;
    let mut picture = Rgba8::new(still.width(), still.height(), max_pixels)?;
    still.write_rgba8(picture.as_bytes_mut())?;
    Ok(picture.known_opaque())
}
