//! RGBA8 to AVIF through avif-turbo.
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

use avif_turbo::{EncodeError, EncodeOptions, RowEncoder};

use image_resize_turbo::{RowSink, SinkError};

use crate::media::images::raster::ImageError;

/// The longest frame side the encoder accepts.
#[cfg(test)]
pub const MAX_DIMENSION: u32 = avif_turbo::MAX_DIMENSION;
/// The largest source the artwork pipeline accepts.
pub const MAX_PIXELS: u64 = crate::media::images::raster::limits::MAX_SOURCE_PIXELS;

// The encoder checks the area against its own limit, which has to be the
// pipeline's.
const _: () = assert!(avif_turbo::MAX_PIXELS == MAX_PIXELS);

/// Why an image was not encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvifEncodeError {
    /// A side is zero or longer than the encoder accepts, or the area exceeds
    /// [`MAX_PIXELS`].
    Dimensions { width: u32, height: u32 },
    /// The pixels are not `width * height * 4` bytes of RGBA.
    BufferLength { expected: usize, actual: usize },
    /// The bytes given to [`AvifRows`] are not whole rows of RGB.
    RowLength { expected: usize, actual: usize },
    /// [`AvifRows`] was given more rows than its picture has, or was
    /// finished before it had them all.
    RowCount { expected: u32, actual: u64 },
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
            Self::RowLength { expected, actual } => {
                write!(f, "{actual} bytes are not whole rows of {expected} bytes")
            }
            Self::RowCount { expected, actual } => {
                write!(f, "{actual} rows for a picture of {expected} rows")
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
            EncodeError::RowLength { expected, actual } => Self::RowLength { expected, actual },
            EncodeError::RowCount { expected, actual } => Self::RowCount { expected, actual },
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
#[cfg(test)]
pub fn encode_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    let options = options(speed, quality, exif, pool_threads());
    Ok(avif_turbo::encode_rgba8(rgba, width, height, &options)?)
}

/// [`encode_rgba8`] of a buffer the caller gives up: it is freed once the
/// encoder's own planes are filled from it, before the encode runs, so it
/// is never held alongside the encoder's working memory. The bytes are
/// the same as [`encode_rgba8`] gives.
#[cfg(test)]
pub fn encode_rgba8_owned(
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    let options = options(speed, quality, exif, pool_threads());
    Ok(avif_turbo::encode_rgba8(rgba, width, height, &options)?)
}

/// Encode RGBA8 pixels (row-major, no padding) as AVIF, without Exif, on up
/// to `threads` threads: with 1 the calling thread does all of the work, on
/// a pool or off it. The bytes do not depend on it. An owned buffer is freed
/// once the encoder's own planes are filled from it, before the encode runs.
pub(crate) fn encode_on(
    rgba: Cow<'_, [u8]>,
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    threads: u16,
) -> Result<Vec<u8>, AvifEncodeError> {
    let options = options(speed, quality, None, threads);
    Ok(avif_turbo::encode_rgba8(rgba, width, height, &options)?)
}

/// As many threads as the calling Rayon pool has.
pub fn pool_threads() -> u16 {
    u16::try_from(rayon::current_num_threads()).unwrap_or(u16::MAX)
}

fn options(speed: u8, quality: u8, exif: Option<&[u8]>, threads: u16) -> EncodeOptions<'_> {
    let options = EncodeOptions::new(speed, quality).with_threads(threads);
    match exif {
        Some(exif) => options.with_exif(exif),
        None => options,
    }
}

/// An opaque picture's AVIF made from its rows as they come, so that no
/// picture is held beside the encoder's planes, three bytes a pixel. The file
/// is the one [`encode_rgba8`] gives of the same pixels.
pub struct AvifRows {
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    threads: fn() -> u16,
    /// Made with the first row: until then a source is still being read, and
    /// its buffers are not held beside the planes.
    encoder: Option<RowEncoder<'static>>,
}

impl AvifRows {
    /// For `width` by `height` pixels at `speed` and `quality`, encoded on as
    /// many threads as `threads` says when the first row comes.
    pub fn new(width: u32, height: u32, speed: u8, quality: u8, threads: fn() -> u16) -> Self {
        Self {
            width,
            height,
            speed,
            quality,
            threads,
            encoder: None,
        }
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// This encoder as what a resize hands its rows to, at the size it takes.
    pub fn target(&mut self) -> ((u32, u32), &mut dyn RowSink) {
        (self.size(), self)
    }

    fn make(&self) -> Result<RowEncoder<'static>, AvifEncodeError> {
        let options = options(self.speed, self.quality, None, (self.threads)());
        Ok(RowEncoder::rgb8(self.width, self.height, &options)?)
    }

    /// Encodes the picture once all of its rows have come. This is where
    /// nearly all of the time goes.
    pub fn finish(mut self) -> Result<Vec<u8>, AvifEncodeError> {
        let encoder = match self.encoder.take() {
            Some(encoder) => encoder,
            None => self.make()?,
        };
        Ok(encoder.finish()?)
    }
}

impl RowSink for AvifRows {
    /// Refuses a row with an [`ImageError`].
    fn push_row(&mut self, rgb: &[u8]) -> Result<(), SinkError> {
        if self.encoder.is_none() {
            self.encoder = Some(self.make().map_err(ImageError::from)?);
        }
        if let Some(encoder) = &mut self.encoder {
            let pushed = encoder.push_rows(rgb).map_err(AvifEncodeError::from);
            pushed.map_err(ImageError::from)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "avif_tests.rs"]
mod tests;
