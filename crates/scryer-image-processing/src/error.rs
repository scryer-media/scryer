//! Why a picture was not decoded, resized or encoded. Callers tell these
//! apart by variant; the sentences are for people.

use image_resize_turbo::ResizeError;

#[cfg(feature = "codecs")]
use crate::codec::avif::AvifEncodeError;

/// A refusal or failure from the pixel code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// A side of the picture is zero.
    DimensionsEmpty,
    /// The picture has more than `max_pixels`, refused on its header before
    /// any pixel buffer exists.
    DimensionsTooLarge {
        width: u32,
        height: u32,
        max_pixels: u64,
        pixels: u64,
    },
    /// Decoding the picture may take more memory than it may have, by its
    /// headers: refused before anything is decoded.
    DecodeTooMuchMemory { estimate: u64, max_memory: u64 },
    /// The decoder refused the file or failed partway.
    DecodeFailed(String),
    /// A progressive JPEG with a later channel sampled three across, more
    /// finely than its first: refused before decoding.
    JpegSamplingUnsupported,
    /// A JPEG whose data ends before its last pixel: cut short in transfer
    /// or on disk. Refused rather than decoded with the missing part filled.
    JpegTruncated,
    /// The decoder itself failed (it ran out of memory, or could not start),
    /// not the file.
    Decoder(String),
    /// The encoder failed: what it was encoding, and why.
    EncodeFailed(String),
    /// A resize was asked for a target with a zero side.
    TargetEmpty,
    /// A resize returned fewer pictures than it was asked for.
    NoPixels,
    /// A source row pushed into a resize had the wrong number of bytes.
    RowLength { expected: usize, actual: usize },
    /// A resize was given more source rows than the picture has, or
    /// finished before all of them.
    RowCount { expected: u32, pushed: u32 },
    /// A size is too small for the picture to be resized to, or the resize may
    /// hold more memory than it may have: refused before anything is allocated
    /// for it.
    ResizeRefused(String),
    /// The resize itself failed, not for the picture or the sizes.
    ResizeFailed(String),
    /// The AVIF encoder refused or failed.
    #[cfg(feature = "codecs")]
    Avif(AvifEncodeError),
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DimensionsEmpty => f.write_str("image dimensions must be non-zero"),
            Self::DimensionsTooLarge {
                width,
                height,
                max_pixels,
                ..
            } => write!(
                f,
                "image is {width}x{height}, more than the {max_pixels} pixels artwork may have"
            ),
            Self::DecodeTooMuchMemory {
                estimate,
                max_memory,
            } => write!(
                f,
                "decoding the image may take {estimate} bytes, more than the {max_memory} it may use"
            ),
            Self::DecodeFailed(detail) => write!(f, "failed to decode image: {detail}"),
            Self::JpegSamplingUnsupported => f.write_str(
                "progressive JPEG samples a colour channel more finely across than its first \
                 channel",
            ),
            Self::JpegTruncated => f.write_str("JPEG data ends before the last pixel"),
            Self::Decoder(detail) => write!(f, "image decoder failed: {detail}"),
            Self::EncodeFailed(what) => write!(f, "failed to encode {what}"),
            Self::TargetEmpty => f.write_str("failed to resize image: a target size is empty"),
            Self::NoPixels => f.write_str("resize produced no pixels"),
            Self::RowLength { expected, actual } => write!(
                f,
                "failed to resize image: a source row has {actual} bytes, not {expected}"
            ),
            Self::RowCount { expected, pushed } => write!(
                f,
                "failed to resize image: {pushed} source rows for a picture of {expected}"
            ),
            Self::ResizeRefused(detail) => write!(f, "image cannot be resized: {detail}"),
            Self::ResizeFailed(detail) => write!(f, "failed to resize image: {detail}"),
            #[cfg(feature = "codecs")]
            Self::Avif(error) => write!(f, "failed to encode AVIF image: {error}"),
        }
    }
}

impl std::error::Error for ImageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            #[cfg(feature = "codecs")]
            Self::Avif(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(feature = "codecs")]
impl From<AvifEncodeError> for ImageError {
    fn from(error: AvifEncodeError) -> Self {
        Self::Avif(error)
    }
}

/// A resize's refusal or failure. A sink of this crate refuses a row with an
/// [`ImageError`], which comes back as it was.
impl From<ResizeError> for ImageError {
    fn from(error: ResizeError) -> Self {
        match error {
            ResizeError::SourceEmpty => Self::DimensionsEmpty,
            ResizeError::TargetEmpty => Self::TargetEmpty,
            ResizeError::RowLength { expected, actual } => Self::RowLength { expected, actual },
            ResizeError::RowCount { expected, pushed } => Self::RowCount { expected, pushed },
            ResizeError::ReductionTooLarge { .. }
            | ResizeError::MemoryLimit { .. }
            | ResizeError::TooLarge => Self::ResizeRefused(error.to_string()),
            ResizeError::Sink(error) => match error.downcast::<Self>() {
                Ok(error) => *error,
                Err(error) => Self::ResizeFailed(error.to_string()),
            },
            error => Self::ResizeFailed(error.to_string()),
        }
    }
}

pub type ImageResult<T> = Result<T, ImageError>;

#[cfg(feature = "codecs")]
pub(crate) fn decode_failed(detail: impl std::fmt::Display) -> ImageError {
    ImageError::DecodeFailed(detail.to_string())
}
