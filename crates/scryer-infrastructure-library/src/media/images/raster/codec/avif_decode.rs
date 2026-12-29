//! AVIF decoding through avif-turbo: the picture is converted a few rows at a
//! time, as they are decoded, into a buffer the caller owns or straight into a
//! resize. That buffer is the only full-size copy, and a resize needs none.

use avif_turbo::{DecodeError, Transform};

use image_resize_turbo::{OpaqueResize, PixelLayout, ResizeOptions, RowSink, TranslucentResize};

use crate::media::images::raster::limits::resize_memory;
use crate::media::images::raster::{
    ImageError, ImageResult, Rgba8, decode_failed, orient, pictures,
};

/// How alpha lands in the output: straight, as `image` and the encoders
/// expect, or multiplied into the colour, as tiny-skia's canvas holds it.
pub use avif_turbo::AlphaOutput;
/// The most pixels and the most memory a still may take; a bare `u64` is the
/// pixels alone.
pub use avif_turbo::DecodeLimits;

/// An AVIF still whose container is read and checked, not yet decoded.
pub struct AvifStill<'a> {
    still: avif_turbo::Still<'a>,
    /// The most pixels it was allowed, which its resizes go by.
    max_pixels: u64,
}

impl AvifStill<'_> {
    pub fn width(&self) -> u32 {
        self.still.width()
    }

    pub fn height(&self) -> u32 {
        self.still.height()
    }

    /// Bytes [`Self::write_rgba`] fills.
    pub fn rgba_len(&self) -> usize {
        self.still.rgba_len()
    }

    /// True when the image carries an alpha plane.
    pub fn has_alpha(&self) -> bool {
        self.still.has_alpha()
    }

    /// True when the container rotates or mirrors the picture. The size and
    /// the pixels already have that applied, so an EXIF orientation in the
    /// same file, which says the same thing again, must not be.
    pub fn is_turned(&self) -> bool {
        self.still
            .transforms()
            .iter()
            .any(|transform| match transform {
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
        self.still.write_rgba8(out, alpha).map_err(ImageError::from)
    }

    /// Decode the picture and hand each row to `push`, top first, as packed
    /// straight RGBA8: the rows of [`Self::to_rgba`]. Stops at the first error
    /// `push` returns, and returns it. Damage in the picture data may show
    /// only after rows were handed over; the caller discards them with the
    /// refusal.
    ///
    /// Only a few rows are held, and one byte a pixel of alpha when there is
    /// any. A container that turns the picture over needs its last row first:
    /// that one is decoded whole, into a buffer the memory limit does not
    /// count, as [`Self::to_rgba`]'s is not.
    fn for_each_row(&self, mut push: impl FnMut(&[u8]) -> ImageResult<()>) -> ImageResult<()> {
        let stride = self.width() as usize * 4;
        let last_row_first =
            self.still.transforms().iter().any(|transform| {
                matches!(transform, Transform::Rotate(_) | Transform::FlipVertical)
            });
        if last_row_first {
            let picture = self.to_rgba(AlphaOutput::Straight)?;
            return picture.as_bytes().chunks_exact(stride).try_for_each(push);
        }
        self.still.decode_pixel_rows(AlphaOutput::Straight, |rows| {
            rows.pixels().chunks_exact(stride).try_for_each(&mut push)
        })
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

/// `still` turned upright for EXIF `orientation` and resized to each of
/// `sizes`: the same pixels as [`AvifStill::to_rgba`] turned upright, through
/// [`resize_many`](crate::media::images::raster::artwork::resize_many).
///
/// The rows go from the decoder straight into the resize, and no whole source
/// exists. Orientations 3 to 8 need the last stored row first, so for those
/// it is held, as RGB when it has no alpha.
pub fn resize_avif_rows(
    still: &AvifStill<'_>,
    orientation: u16,
    sizes: &[(u32, u32)],
) -> ImageResult<Vec<Rgba8>> {
    let max_memory = resize_memory(still.max_pixels);
    if !still.has_alpha() {
        let options = ResizeOptions::new().with_max_memory(max_memory);
        let resize = feed_opaque_rows(still, orientation, |layout, upright| {
            Ok(OpaqueResize::new(layout, upright, sizes, &options)?)
        })?;
        return pictures(resize.finish());
    }
    orient::feed_upright_rows(
        (still.width(), still.height()),
        4,
        orientation,
        |push| still.for_each_row(push),
        |upright| AlphaResize::new(upright, sizes, max_memory),
        AlphaResize::push,
    )?
    .finish()
}

/// [`resize_avif_rows`] of a `still` without an alpha plane, handing the rows
/// of each size to its sink as they are made, so that no resized picture is
/// held either. Refused when the still has an alpha plane, which a sink's
/// rows cannot carry.
pub fn resize_avif_rows_into(
    still: &AvifStill<'_>,
    orientation: u16,
    targets: Vec<((u32, u32), &mut dyn RowSink)>,
) -> ImageResult<()> {
    if still.has_alpha() {
        return Err(ImageError::Decoder(
            "an AVIF with alpha has no opaque rows".to_string(),
        ));
    }
    let options = ResizeOptions::new().with_max_memory(resize_memory(still.max_pixels));
    feed_opaque_rows(still, orientation, |layout, upright| {
        Ok(OpaqueResize::with_sinks_for(
            layout, upright, targets, &options,
        )?)
    })?
    .finish()?;
    Ok(())
}

/// The resize that `resize` makes for a row layout and the upright size, fed
/// every upright row of a `still` without alpha.
///
/// Orientations 1 and 2 hold no row, so the decoder's RGBA rows go to the
/// resize as they are, with no copy. The others hold the stored picture
/// until its last row, and hold it as RGB, a quarter smaller.
fn feed_opaque_rows<'s>(
    still: &AvifStill<'_>,
    orientation: u16,
    resize: impl FnOnce(PixelLayout, (u32, u32)) -> ImageResult<OpaqueResize<'s>>,
) -> ImageResult<OpaqueResize<'s>> {
    if !(3..=8).contains(&orientation) {
        return orient::feed_upright_rows(
            (still.width(), still.height()),
            4,
            orientation,
            |push| still.for_each_row(push),
            |upright| resize(PixelLayout::Rgba, upright),
            |resize, row| Ok(resize.push(row)?),
        );
    }
    orient::feed_upright_rows(
        (still.width(), still.height()),
        3,
        orientation,
        |push| {
            let mut rgb = vec![0; still.width() as usize * 3];
            still.for_each_row(|rgba| {
                let to = rgb.as_chunks_mut::<3>().0.iter_mut();
                for (to, &[r, g, b, _]) in to.zip(rgba.as_chunks::<4>().0) {
                    *to = [r, g, b];
                }
                push(&rgb)
            })
        },
        |upright| resize(PixelLayout::Rgb, upright),
        |resize, row| Ok(resize.push(row)?),
    )
}

/// The resize of a picture whose alpha plane is still being read. It is
/// filtered premultiplied, unless every alpha turns out to be 255: such a
/// picture is filtered as it is. So both are fed until a pixel shows which.
struct AlphaResize {
    /// Gone from the first row that is not opaque.
    opaque: Option<OpaqueResize<'static>>,
    translucent: TranslucentResize,
}

impl AlphaResize {
    /// Both resizes together hold no more than `max_memory`.
    fn new(source: (u32, u32), sizes: &[(u32, u32)], max_memory: usize) -> ImageResult<Self> {
        let options = ResizeOptions::new().with_max_memory(max_memory / 2);
        let opaque = OpaqueResize::new(PixelLayout::Rgba, source, sizes, &options)?;
        Ok(Self {
            opaque: Some(opaque),
            translucent: TranslucentResize::new(source, sizes, &options)?,
        })
    }

    fn push(&mut self, row: &[u8]) -> ImageResult<()> {
        if row.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 255) {
            self.opaque = None;
        }
        if let Some(opaque) = &mut self.opaque {
            opaque.push(row)?;
        }
        Ok(self.translucent.push(row)?)
    }

    fn finish(self) -> ImageResult<Vec<Rgba8>> {
        match self.opaque {
            Some(opaque) => pictures(opaque.finish()),
            None => pictures(self.translucent.finish()),
        }
    }
}

/// Read the container and the headers of an AVIF still, refusing it when
/// they declare more than `limits` allow. Nothing is decoded until
/// [`AvifStill::write_rgba`].
pub fn read_avif(bytes: &[u8], limits: impl Into<DecodeLimits>) -> ImageResult<AvifStill<'_>> {
    let limits = limits.into();
    let max_pixels = limits.max_pixels();
    let still = avif_turbo::read(bytes, limits)?;
    Ok(AvifStill { still, max_pixels })
}

/// A decoder's refusal as this crate reports it: a picture over the limit,
/// a failure of the decoder rather than of the file, or a file it refused.
impl From<DecodeError> for ImageError {
    fn from(error: DecodeError) -> Self {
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
}
