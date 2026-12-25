use super::*;
use crate::artwork::encode_avif_owned;
use crate::codec::avif_decode::{AlphaOutput, read_avif};
use crate::jpeg::resize_jpeg_rows;

const ROWS: ProgressiveRows = ProgressiveRows::Banded;

/// Smooth, with a colour of its own in every corner, so that swapped,
/// shifted or wrongly ranged planes show.
fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(width, height, |x, y| {
        image::Rgb([
            (x * 255 / width) as u8,
            (255 - y * 255 / height) as u8,
            ((x * y) * 255 / (width * height)) as u8,
        ])
    });
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 95)
        .encode_image(&picture)
        .unwrap();
    out
}

/// The AVIF of the planes shows the picture that the AVIF of the RGB does, and
/// is one file however the planes reach the encoder.
#[test]
fn planes_encode_to_nearly_the_same_picture_as_rgb() {
    let jpeg = jpeg(330, 211);
    let size = (165, 105);
    let rgb = resize_jpeg_rows(&jpeg, u64::MAX, ROWS, 1, &[size])
        .unwrap()
        .remove(0);
    let decode = |avif: &[u8]| {
        let still = read_avif(avif, u64::MAX).unwrap();
        still.to_rgba(AlphaOutput::Straight).unwrap()
    };
    let expected = decode(&encode_avif_owned(rgb, 6, 90, 1).unwrap());
    for chroma in [Chroma::Full, Chroma::Quarter] {
        let [rows, lent] = [Handover::Rows, Handover::Lent].map(|handover| {
            resize_jpeg_planes(&jpeg, u64::MAX, ROWS, chroma, handover, &[size])
                .unwrap()
                .unwrap()
                .remove(0)
                .encode(6, 90, 1)
                .unwrap()
        });
        assert!(rows == lent, "{chroma:?}");
        let shown = decode(&rows);
        let off: u64 = shown
            .as_bytes()
            .iter()
            .zip(expected.as_bytes())
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum();
        let mean = off as f64 / (size.0 * size.1 * 3) as f64;
        assert!(mean < 2.0, "{chroma:?}: {mean}");
    }
}

/// Greyscale has no chroma planes to hand on.
#[test]
fn a_jpeg_without_chroma_goes_through_rgb() {
    let grey = image::GrayImage::from_pixel(32, 32, image::Luma([90]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode_image(&grey)
        .unwrap();
    let planes = resize_jpeg_planes(
        &jpeg,
        u64::MAX,
        ROWS,
        Chroma::Full,
        Handover::Rows,
        &[(8, 8)],
    );
    assert!(planes.unwrap().is_none());
}
