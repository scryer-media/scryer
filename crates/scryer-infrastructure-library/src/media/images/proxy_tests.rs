//! The `Rgba8` proxy re-encode against the `image` one behind
//! `HttpTitleImageProcessor::encode_cached_jpeg`, over synthetic JPEGs. A
//! downscale is the crate's one resize rather than `image`'s Lanczos3.

use image::{DynamicImage, RgbaImage};
use scryer_application::TitleImageProcessor;
use scryer_image_processing::Rgba8;
use scryer_image_processing::artwork::{encode_avif, resize, scaled_height};
use scryer_image_processing::proxy::lanczos3;
use scryer_image_processing::sample::{Filter, resample};

use super::pixels::{encode_proxy_avif, proxy_picture};
use crate::media::images::processor::{self, HttpTitleImageProcessor};

fn pattern(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([
            (x * 37 + y * 11) as u8,
            (x * 5 + y * 71) as u8,
            (x * y + 3) as u8,
            255,
        ])
    })
}

fn jpeg(image: &DynamicImage) -> Vec<u8> {
    let mut out = Vec::new();
    image
        .write_to(
            &mut std::io::Cursor::new(&mut out),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    out
}

/// `jpeg` with an Exif APP1 segment stating `orientation`.
fn with_orientation(jpeg: &[u8], orientation: u16) -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    tiff.extend_from_slice(&orientation.to_le_bytes());
    tiff.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend_from_slice(&((tiff.len() + 8) as u16).to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(&tiff);
    out.extend_from_slice(&jpeg[2..]);
    out
}

fn claiming(mut bytes: Vec<u8>, width: u16, height: u16) -> Vec<u8> {
    let sof = bytes.windows(2).position(|m| m == [0xFF, 0xC0]).unwrap();
    bytes[sof + 5..sof + 7].copy_from_slice(&height.to_be_bytes());
    bytes[sof + 7..sof + 9].copy_from_slice(&width.to_be_bytes());
    bytes
}

fn on_artwork_pool<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .thread_name(|index| format!("scry-aw-{index}"))
        .build()
        .unwrap()
        .install(work)
}

async fn old_processor() -> HttpTitleImageProcessor {
    let processor = HttpTitleImageProcessor::new_for_tests(true);
    processor.configure_encoding_workers(2).await.unwrap();
    processor
}

/// The `image` downscale of an upright picture, as the old path makes it.
fn image_lanczos3(picture: &Rgba8, width: u32, height: u32) -> Rgba8 {
    let source = RgbaImage::from_raw(
        picture.width(),
        picture.height(),
        picture.as_bytes().to_vec(),
    )
    .unwrap();
    let resized = image::imageops::resize(
        &source,
        width,
        height,
        image::imageops::FilterType::Lanczos3,
    );
    Rgba8::from_vec(width, height, resized.into_raw()).unwrap()
}

fn sources() -> Vec<(&'static str, Vec<u8>)> {
    let wide = DynamicImage::ImageRgba8(pattern(211, 317));
    let base = jpeg(&DynamicImage::ImageRgb8(wide.to_rgb8()));
    let mut sources = vec![
        ("rgb", base.clone()),
        ("grey", jpeg(&DynamicImage::ImageLuma8(wide.to_luma8()))),
    ];
    for orientation in 2..=8 {
        sources.push(("oriented", with_orientation(&base, orientation)));
    }
    sources
}

/// The proxy AVIF the crate's one resize gives: the upright cached JPEG,
/// resized by `artwork::resize` when `width` is narrower, at the proxy's
/// speed and quality.
fn one_resize_avif(bytes: &[u8], width: u32) -> Vec<u8> {
    let upright = proxy_picture(bytes, 1280).unwrap();
    on_artwork_pool(|| {
        if width >= upright.width() {
            encode_avif(upright.view(), 10, 60)
        } else {
            let height = scaled_height(upright.width(), upright.height(), width);
            encode_avif(
                resize(upright.view(), width, height).unwrap().view(),
                10,
                60,
            )
        }
    })
    .unwrap()
}

#[test]
fn downscales_are_the_one_resize_of_the_upright_picture() {
    for (name, bytes) in sources() {
        let upright = proxy_picture(&bytes, 1280).unwrap();
        assert_eq!(
            upright.as_bytes(),
            processor::decode_artwork(&bytes)
                .unwrap()
                .as_raw()
                .as_slice(),
            "{name}"
        );
        for width in [70, 150, 210] {
            let new = proxy_picture(&bytes, width).unwrap();
            assert_eq!(new.width(), width.min(upright.width()), "{name}");
            let expected = resize(upright.view(), new.width(), new.height()).unwrap();
            assert_eq!(new.as_bytes(), expected.as_bytes(), "{name} w{width}");
            // The `image` Lanczos3 the old path used agrees to within a
            // few levels on this smooth pattern.
            let old = image_lanczos3(&upright, new.width(), new.height());
            let worst = old
                .as_bytes()
                .iter()
                .zip(new.as_bytes())
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .unwrap();
            assert!(worst <= 8, "{name} w{width}: {worst}");
        }
    }
    // A translucent picture goes through the premultiplied resize.
    let translucent = Rgba8::from_vec(
        64,
        48,
        (0..64 * 48 * 4).map(|i| (i * 7 % 251) as u8).collect(),
    )
    .unwrap();
    assert_eq!(
        lanczos3(&translucent, 21, 16).unwrap().as_bytes(),
        resize(translucent.view(), 21, 16).unwrap().as_bytes()
    );
}

/// No wider than the source, the AVIF is the old path's byte for byte;
/// narrower, it is the one resize at the proxy's encoder settings.
#[tokio::test]
async fn avif_matches_the_image_path_and_the_one_resize() {
    let processor = old_processor().await;
    for (name, bytes) in sources() {
        let upright_width = proxy_picture(&bytes, 1280).unwrap().width();
        for width in [70, 211, 317, 1280] {
            let new = on_artwork_pool(|| encode_proxy_avif(&bytes, width)).unwrap();
            if width >= upright_width {
                let old = processor
                    .encode_cached_jpeg(bytes.clone(), width)
                    .await
                    .unwrap();
                assert_eq!(new, old, "{name} w{width}");
            } else {
                assert_eq!(new, one_resize_avif(&bytes, width), "{name} w{width}");
            }
        }
    }
}

#[test]
fn resampling_matches_image_for_both_filters_and_directions() {
    let source = Rgba8::from_vec(
        53,
        37,
        (0..53 * 37 * 4).map(|i| (i * 13 % 253) as u8).collect(),
    )
    .unwrap();
    let image_source = RgbaImage::from_raw(53, 37, source.as_bytes().to_vec()).unwrap();
    for (filter, old_filter) in [
        (Filter::Triangle, image::imageops::FilterType::Triangle),
        (Filter::Lanczos3, image::imageops::FilterType::Lanczos3),
    ] {
        for (w, h) in [(17, 11), (53, 12), (20, 37), (90, 64), (1, 1), (53, 37)] {
            let old = image::imageops::resize(&image_source, w, h, old_filter);
            let new = resample(&source, w, h, filter).unwrap();
            assert_eq!(
                new.as_bytes(),
                old.as_raw().as_slice(),
                "{filter:?} {w}x{h}"
            );
        }
    }
}

#[tokio::test]
async fn refusals_and_damaged_jpegs_end_the_same_way() {
    let processor = old_processor().await;
    let small = jpeg(&DynamicImage::ImageRgba8(pattern(16, 16)).to_rgb8().into());
    let grey = jpeg(&DynamicImage::ImageLuma8(
        DynamicImage::ImageRgba8(pattern(16, 16)).to_luma8(),
    ));
    let cases: Vec<(&str, Vec<u8>, u32, bool)> = vec![
        ("zero width", small.clone(), 0, true),
        ("wide target", small.clone(), 1281, true),
        ("oversized", vec![0xFF; 20 * 1024 * 1024 + 1], 300, true),
        ("png", b"\x89PNG\r\n\x1a\n".to_vec(), 300, true),
        ("empty", Vec::new(), 300, true),
        ("truncated", small[..small.len() / 2].to_vec(), 300, true),
        ("long side", claiming(small.clone(), 16_385, 8), 300, true),
        // 8000x6000 RGB passes the 128 MiB decode allowance; grey does not.
        (
            "too many bytes",
            claiming(small.clone(), 8_000, 6_000),
            300,
            true,
        ),
        (
            "short colour data",
            claiming(small.clone(), 640, 480),
            300,
            false,
        ),
        ("short grey data", claiming(grey, 640, 480), 300, false),
    ];
    for (name, bytes, width, refused) in cases {
        let old = processor.encode_cached_jpeg(bytes.clone(), width).await;
        let new = on_artwork_pool(|| encode_proxy_avif(&bytes, width));
        match (old, new) {
            // Both decode what data there is; the downscale is the one resize.
            (Ok(_), Ok(new)) if !refused => {
                assert_eq!(new, one_resize_avif(&bytes, width), "{name}");
            }
            (Err(old), Err(new)) if refused => {
                assert_eq!(old.validation_reason(), new.validation_reason(), "{name}");
            }
            (old, new) => panic!(
                "{name}: old {:?}, new {:?}",
                old.map(|b| b.len()),
                new.map(|b| b.len())
            ),
        }
    }
}
