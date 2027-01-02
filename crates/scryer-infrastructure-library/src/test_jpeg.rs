//! JPEG fixtures for tests, written and read with jpeg-turbo so that no test
//! needs a second JPEG codec. The files are baseline, without chroma
//! subsampling and with the standard Huffman tables.

use image::{DynamicImage, GrayImage, RgbImage};
use jpeg_turbo::{DecodeLimits, Effort, EncodeOptions, Layout};

/// The quality a fixture gets when the test names none.
pub(crate) const QUALITY: u8 = 75;

fn options(quality: u8) -> EncodeOptions<'static> {
    EncodeOptions::new(quality)
        .with_effort(Effort::Fastest)
        .with_subsampling(Layout::I444)
}

/// `image` as a colour JPEG.
pub(crate) fn rgb(image: &RgbImage, quality: u8) -> Vec<u8> {
    jpeg_turbo::encode_rgb8(
        image.as_raw(),
        image.width(),
        image.height(),
        &options(quality),
    )
    .expect("encode the JPEG fixture")
}

/// `image` as a colour JPEG that carries `exif`.
pub(crate) fn rgb_with_exif(image: &RgbImage, quality: u8, exif: &[u8]) -> Vec<u8> {
    jpeg_turbo::encode_rgb8(
        image.as_raw(),
        image.width(),
        image.height(),
        &options(quality).with_exif(exif),
    )
    .expect("encode the JPEG fixture")
}

/// `image` as a JPEG with one component.
pub(crate) fn gray(image: &GrayImage, quality: u8) -> Vec<u8> {
    let options = EncodeOptions::new(quality).with_effort(Effort::Fastest);
    jpeg_turbo::encode_gray8(image.as_raw(), image.width(), image.height(), &options)
        .expect("encode the JPEG fixture")
}

/// `image` as a JPEG: one component when it is grey, colour otherwise.
pub(crate) fn of(image: &DynamicImage) -> Vec<u8> {
    match image {
        DynamicImage::ImageLuma8(grey) => gray(grey, QUALITY),
        other => rgb(&other.to_rgb8(), QUALITY),
    }
}

fn is_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8])
}

/// The stored width and height of a JPEG.
pub(crate) fn dimensions(bytes: &[u8]) -> (u32, u32) {
    let still = jpeg_turbo::read(bytes, DecodeLimits::new(u64::MAX)).expect("read the JPEG");
    (still.width(), still.height())
}

/// Decodes a picture a test made or was handed: a JPEG with jpeg-turbo, as it
/// is stored and without its orientation applied, anything else with `image`.
pub(crate) fn load(bytes: &[u8]) -> image::ImageResult<DynamicImage> {
    if !is_jpeg(bytes) {
        return image::load_from_memory(bytes);
    }
    let still = jpeg_turbo::read(bytes, DecodeLimits::new(u64::MAX)).expect("read the JPEG");
    let pixels = still.to_rgb8().expect("decode the JPEG");
    Ok(DynamicImage::ImageRgb8(
        RgbImage::from_raw(still.width(), still.height(), pixels).expect("a whole picture"),
    ))
}
