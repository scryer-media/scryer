//! Why a picture was not decoded, resized or encoded. Callers tell these
//! apart by variant; the sentences are for people.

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
    /// The decoder refused the file or failed partway.
    DecodeFailed(String),
    /// The encoder failed: what it was encoding, and why.
    EncodeFailed(String),
    /// A resize was asked for a target with a zero side.
    TargetEmpty,
    /// A resize returned fewer pictures than it was asked for.
    NoPixels,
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
            Self::DecodeFailed(detail) => write!(f, "failed to decode image: {detail}"),
            Self::EncodeFailed(what) => write!(f, "failed to encode {what}"),
            Self::TargetEmpty => f.write_str("failed to resize image: a target size is empty"),
            Self::NoPixels => f.write_str("resize produced no pixels"),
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

pub type ImageResult<T> = Result<T, ImageError>;

#[cfg(feature = "codecs")]
pub(crate) fn decode_failed(detail: impl std::fmt::Display) -> ImageError {
    ImageError::DecodeFailed(detail.to_string())
}
