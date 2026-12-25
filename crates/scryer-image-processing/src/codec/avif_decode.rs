//! AVIF decoding through avif-turbo: the picture is converted a few rows at a
//! time, as they are decoded, into a buffer the caller owns. That buffer is
//! the only full-size copy.

use avif_turbo::{DecodeError, Transform};

use crate::{ImageError, ImageResult, Rgba8, decode_failed};

/// How alpha lands in the output: straight, as `image` and the encoders
/// expect, or multiplied into the colour, as tiny-skia's canvas holds it.
pub use avif_turbo::AlphaOutput;
/// The most pixels and the most memory a still may take; a bare `u64` is the
/// pixels alone.
pub use avif_turbo::DecodeLimits;

/// An AVIF still whose container is read and checked, not yet decoded.
pub struct AvifStill<'a>(avif_turbo::Still<'a>);

impl AvifStill<'_> {
    pub fn width(&self) -> u32 {
        self.0.width()
    }

    pub fn height(&self) -> u32 {
        self.0.height()
    }

    /// Bytes [`Self::write_rgba`] fills.
    pub fn rgba_len(&self) -> usize {
        self.0.rgba_len()
    }

    /// True when the image carries an alpha plane.
    pub fn has_alpha(&self) -> bool {
        self.0.has_alpha()
    }

    /// True when the container rotates or mirrors the picture. The size and
    /// the pixels already have that applied, so an EXIF orientation in the
    /// same file, which says the same thing again, must not be.
    pub fn is_turned(&self) -> bool {
        self.0.transforms().iter().any(|transform| match transform {
            Transform::Rotate(_) | Transform::FlipVertical | Transform::FlipHorizontal => true,
            Transform::Crop { .. } => false,
            // The list can grow; a kind this code does not know is not a turn.
            _ => false,
        })
    }

    /// Decode the picture into `out` as RGBA8, `rgba_len` bytes, rows
    /// packed. Without an alpha plane every pixel is opaque, so both
    /// [`AlphaOutput`]s write the same bytes. Damage in the picture data is
    /// refused here, and `out` is then not a picture. The caller's thread
    /// does all the work: it is already one of the artwork pool's parallel
    /// workers.
    pub fn write_rgba(&self, out: &mut [u8], alpha: AlphaOutput) -> ImageResult<()> {
        self.0.write_rgba8(out, alpha).map_err(image_error)
    }

    /// Decode the picture into a buffer of its own, as [`Self::write_rgba`]
    /// does. Without an alpha plane the picture is marked opaque, so
    /// nothing has to read its pixels to find that out.
    pub fn to_rgba(&self, alpha: AlphaOutput) -> ImageResult<Rgba8> {
        let mut rgba = vec![0; self.rgba_len()];
        self.write_rgba(&mut rgba, alpha)?;
        let picture = Rgba8::from_vec(self.width(), self.height(), rgba)
            .ok_or(ImageError::DimensionsEmpty)?;
        Ok(if self.has_alpha() {
            picture
        } else {
            picture.known_opaque()
        })
    }
}

/// Read the container and the headers of an AVIF still, refusing it when
/// they declare more than `limits` allow. Nothing is decoded until
/// [`AvifStill::write_rgba`].
pub fn read_avif(bytes: &[u8], limits: impl Into<DecodeLimits>) -> ImageResult<AvifStill<'_>> {
    avif_turbo::read(bytes, limits)
        .map(AvifStill)
        .map_err(image_error)
}

/// A decoder's refusal as this crate reports it: a picture over the limit,
/// a failure of the decoder rather than of the file, or a file it refused.
fn image_error(error: DecodeError) -> ImageError {
    match error {
        DecodeError::TooLarge {
            width,
            height,
            limits,
        } => ImageError::DimensionsTooLarge {
            width,
            height,
            max_pixels: limits.max_pixels(),
            pixels: u64::from(width) * u64::from(height),
        },
        DecodeError::TooMuchMemory { estimate, limits } => ImageError::DecodeTooMuchMemory {
            estimate,
            max_memory: limits.max_memory(),
        },
        DecodeError::OutOfMemory | DecodeError::BufferLength { .. } => {
            ImageError::Decoder(error.to_string())
        }
        error => match std::error::Error::source(&error) {
            Some(cause) => decode_failed(format_args!("{error}: {cause}")),
            None => decode_failed(error),
        },
    }
}
