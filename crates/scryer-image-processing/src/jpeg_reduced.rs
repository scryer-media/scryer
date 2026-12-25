//! The size a JPEG is decoded at before it is resized. The decoder gives a
//! half or a quarter of the picture straight from its coefficients, by rows
//! as it gives the full size, and the resize takes it from there.

use image_resize_turbo::{OpaqueResize, PixelLayout, ResizeOptions, RowSink};
use jpeg_turbo::{Scale, Still};

use super::jpeg::{ProgressiveRows, feed_still_rows, open};
use super::limits::resize_memory;
use super::{ImageResult, Rgba8, orient::upright_size, pictures};

/// How many times as wide and as high as the largest size asked for a reduced
/// decode has to be; `None` decodes every JPEG at its full size.
///
/// The filter of the resize then still has three source pixels or more to
/// each of its own on both sides, which keeps the picture close to the one
/// from the full size: the difference is a small part of what the AVIF encode
/// takes from either.
pub(crate) const KEEP: Option<f32> = if cfg!(feature = "jpeg-reduced") {
    Some(3.0)
} else {
    None
};

/// The scale at which `still` is decoded for `sizes`: the smallest that
/// leaves every side `keep` times the largest of them, before the EXIF
/// `orientation` that turns the picture upright. One decode serves all of
/// `sizes`, so a small one takes what the largest allows.
///
/// Never an eighth, whatever `keep` is: that is the mean of each block alone,
/// without any detail the resize could filter.
pub(crate) fn scale(
    still: &Still<'_>,
    orientation: u16,
    keep: Option<f32>,
    sizes: impl Iterator<Item = (u32, u32)>,
) -> Scale {
    let Some(keep) = keep else {
        return Scale::Full;
    };
    let largest = sizes.fold((0, 0), |most, size| {
        (most.0.max(size.0), most.1.max(size.1))
    });
    // The orientations that swap the sides swap them back as well.
    let (width, height) = upright_size(largest, orientation);
    match still.scale_for(width, height, keep) {
        Scale::Eighth => Scale::Quarter,
        scale => scale,
    }
}

/// [`resize_jpeg_rows`](super::jpeg::resize_jpeg_rows) with a `keep` other
/// than [`KEEP`].
pub(crate) fn resize_jpeg_keeping(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
    keep: Option<f32>,
    sizes: &[(u32, u32)],
) -> ImageResult<Vec<Rgba8>> {
    let options = ResizeOptions::new().with_max_memory(resize_memory(max_pixels));
    resize_jpeg_with(
        bytes,
        max_pixels,
        progressive,
        orientation,
        keep,
        sizes,
        &options,
    )
}

/// [`resize_jpeg_keeping`] with the `options` of the resize.
pub(crate) fn resize_jpeg_with(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
    keep: Option<f32>,
    sizes: &[(u32, u32)],
    options: &ResizeOptions,
) -> ImageResult<Vec<Rgba8>> {
    let still = open(bytes, max_pixels)?;
    let scale = scale(&still, orientation, keep, sizes.iter().copied());
    let still = still.with_scale(scale);
    let resize = feed_still_rows(still, progressive, orientation, |upright| {
        let layout = PixelLayout::Rgb;
        Ok(OpaqueResize::new(layout, upright, sizes, options)?)
    })?;
    pictures(resize.finish())
}

/// [`resize_jpeg_keeping`] handing the rows of each size to its sink.
pub(crate) fn resize_jpeg_keeping_into(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    orientation: u16,
    keep: Option<f32>,
    targets: Vec<((u32, u32), &mut dyn RowSink)>,
) -> ImageResult<()> {
    let still = open(bytes, max_pixels)?;
    let options = ResizeOptions::new().with_max_memory(resize_memory(max_pixels));
    let scale = scale(&still, orientation, keep, targets.iter().map(|t| t.0));
    let still = still.with_scale(scale);
    feed_still_rows(still, progressive, orientation, |upright| {
        Ok(OpaqueResize::with_sinks(upright, targets, &options)?)
    })?
    .finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jpeg::resize_jpeg_rows;

    fn jpeg(width: u32, height: u32) -> Vec<u8> {
        let picture = image::RgbImage::from_fn(width, height, |x, y| {
            image::Rgb([
                (x * 255 / width) as u8,
                (y * 255 / height) as u8,
                ((x + y) / 2) as u8,
            ])
        });
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 95)
            .encode_image(&picture)
            .unwrap();
        out
    }

    /// In every orientation the picture stays as it is turned, and a decode
    /// that cannot be smaller gives the same pixels as ever.
    #[test]
    fn a_reduced_decode_resizes_to_nearly_the_same_picture() {
        let jpeg = jpeg(320, 208);
        for orientation in 1..=8 {
            let (width, height) = upright_size((320, 208), orientation);
            for (part, exact) in [(8, false), (2, true)] {
                let sizes = [(width / part, height / part)];
                let rows = ProgressiveRows::Banded;
                let resized = |keep| {
                    resize_jpeg_keeping(&jpeg, u64::MAX, rows, orientation, keep, &sizes).unwrap()
                };
                let (full, reduced) = (resized(None), resized(Some(3.0)));
                let most = full[0]
                    .as_bytes()
                    .iter()
                    .zip(reduced[0].as_bytes())
                    .map(|(a, b)| a.abs_diff(*b))
                    .max()
                    .unwrap();
                let allowed = if exact { 0 } else { 8 };
                assert!(most <= allowed, "{orientation} {part}: {most}");
            }
        }
    }

    /// The scale for the stored poster variants, 250 and 70 wide, from the
    /// widths posters come in, and for a 70 on its own.
    #[test]
    fn posters_are_decoded_no_smaller_than_three_times_the_largest_size() {
        for (width, both, small) in [
            (500, Scale::Full, Scale::Half),
            (1000, Scale::Full, Scale::Quarter),
            (1498, Scale::Full, Scale::Quarter),
            (1500, Scale::Half, Scale::Quarter),
            (2000, Scale::Half, Scale::Quarter),
            (3000, Scale::Quarter, Scale::Quarter),
            (6000, Scale::Quarter, Scale::Quarter),
        ] {
            let grey = image::GrayImage::new(width, width / 2 * 3);
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
                .encode_image(&grey)
                .unwrap();
            let still = open(&jpeg, u64::MAX).unwrap();
            let of = |keep, sizes: &[(u32, u32)]| scale(&still, 1, keep, sizes.iter().copied());
            assert_eq!(of(Some(3.0), &[(250, 375), (70, 105)]), both, "{width}");
            assert_eq!(of(Some(3.0), &[(70, 105)]), small, "{width}");
            assert_eq!(of(None, &[(70, 105)]), Scale::Full, "{width}");
        }
    }

    /// The path in use decodes as [`KEEP`] says, and a reduced decode in rows
    /// gives the same pixels however a progressive JPEG is held.
    #[test]
    fn the_path_in_use_is_the_one_keep_names() {
        let jpeg = jpeg(480, 320);
        let sizes = [(60, 40), (20, 13)];
        for rows in [ProgressiveRows::Banded, ProgressiveRows::WholePlanes] {
            let used = resize_jpeg_rows(&jpeg, u64::MAX, rows, 1, &sizes).unwrap();
            let named = |keep| resize_jpeg_keeping(&jpeg, u64::MAX, rows, 1, keep, &sizes).unwrap();
            assert!(used == named(KEEP));
            assert_eq!(used == named(None), KEEP.is_none());
        }
    }
}
