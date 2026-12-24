//! RGBA8 to AVIF through dav1fe.
//!
//! The colour is one AV1 still picture: 8-bit YCbCr 4:4:4, full range, with
//! the BT.601 matrix, BT.709 primaries and the sRGB transfer. Quality maps
//! to a fixed quantizer, and speed picks the encoder's preset with
//! still-picture adjustments. A translucent image also gets a monochrome
//! alpha item at the same quality, after the colour under transparent pixels
//! is smoothed toward its neighbours so it costs fewer bits; an opaque one
//! has no alpha item. An optional Exif item describes the colour item.
//!
//! The encoder's nested work runs on the calling Rayon pool, which only
//! decides how many tiles encode at once. The tile count comes from the
//! picture alone, so the bytes never depend on the pool or the host.

use std::borrow::Cow;

use dav1fe::{EncodeError, EncodeOptions};

/// The longest frame side the encoder accepts.
pub const MAX_DIMENSION: u32 = dav1fe::MAX_DIMENSION;
/// The largest source the artwork pipeline accepts.
pub const MAX_PIXELS: u64 = crate::limits::MAX_SOURCE_PIXELS;

// The encoder checks the area against its own limit, which has to be the
// pipeline's.
const _: () = assert!(dav1fe::MAX_PIXELS == MAX_PIXELS);

/// Why an image was not encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvifEncodeError {
    /// A side is zero or exceeds [`MAX_DIMENSION`], or the area exceeds
    /// [`MAX_PIXELS`].
    Dimensions { width: u32, height: u32 },
    /// The buffer is not `width * height * 4` bytes.
    BufferLength { expected: usize, actual: usize },
    /// The speed is outside 1 to 10.
    Speed(u8),
    /// The quality is outside 1 to 100.
    Quality(u8),
    /// The encoded file would not fit the container's 32-bit offsets.
    TooLarge,
    /// The encoder refused the configuration or failed to encode.
    Encoder(String),
}

impl std::fmt::Display for AvifEncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dimensions { width, height } => {
                write!(f, "AVIF dimensions {width}x{height} are out of range")
            }
            Self::BufferLength { expected, actual } => {
                write!(f, "RGBA buffer holds {actual} bytes, expected {expected}")
            }
            Self::Speed(speed) => write!(f, "AVIF speed {speed} is outside 1 to 10"),
            Self::Quality(quality) => write!(f, "AVIF quality {quality} is outside 1 to 100"),
            Self::TooLarge => f.write_str("encoded AVIF exceeds 4 GiB"),
            Self::Encoder(message) => write!(f, "AV1 encoder failed: {message}"),
        }
    }
}

impl std::error::Error for AvifEncodeError {}

impl From<EncodeError> for AvifEncodeError {
    fn from(error: EncodeError) -> Self {
        match error {
            EncodeError::Dimensions { width, height } => Self::Dimensions { width, height },
            EncodeError::BufferLength { expected, actual } => {
                Self::BufferLength { expected, actual }
            }
            EncodeError::Speed(speed) => Self::Speed(speed),
            EncodeError::Quality(quality) => Self::Quality(quality),
            EncodeError::TooLarge => Self::TooLarge,
            // Failures of the encoder itself. The others describe planes and
            // colour descriptions, which an RGBA8 encode does not take.
            error => Self::Encoder(error.to_string()),
        }
    }
}

/// Encode RGBA8 pixels (row-major, no padding) as AVIF, attaching
/// `exif` (a TIFF block, or an already framed HEIF Exif item) when given.
///
/// The encoder is asked for as many threads as the calling Rayon pool has,
/// and on a pool thread that pool does the work, so concurrent encodes on
/// one pool together use at most its threads; the tile count comes from the
/// picture alone. Called off any pool, the encoder starts its own threads
/// for the call, as many as the global pool has and no more than there are
/// tiles.
pub fn encode_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    encode(Cow::Borrowed(rgba), width, height, speed, quality, exif)
}

/// [`encode_rgba8`] of a buffer the caller gives up: it is freed once the
/// encoder's own planes are filled from it, before the encode runs, so it
/// is never held alongside the encoder's working memory. The bytes are
/// the same as [`encode_rgba8`] gives.
pub fn encode_rgba8_owned(
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    encode(Cow::Owned(rgba), width, height, speed, quality, exif)
}

fn encode(
    rgba: Cow<'_, [u8]>,
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    let threads = u16::try_from(rayon::current_num_threads()).unwrap_or(u16::MAX);
    let mut options = EncodeOptions::new(speed, quality).with_threads(threads);
    if let Some(exif) = exif {
        options = options.with_exif(exif);
    }
    Ok(dav1fe::encode_rgba8(rgba, width, height, &options)?)
}

#[cfg(test)]
#[path = "avif_tests.rs"]
mod tests;
