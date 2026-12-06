//! The `Rgba8` proxy re-encode against the `image` one behind
//! `HttpTitleImageProcessor::encode_cached_jpeg`, over synthetic JPEGs. A
//! downscale is the crate's one resize rather than `image`'s Lanczos3.

use image::{DynamicImage, RgbaImage};
use scryer_application::TitleImageProcessor;
use scryer_image_processing::Rgba8;
use scryer_image_processing::artwork::{resize, scaled_height};
use scryer_image_processing::codec::webp::encode_webp_lossy;
use scryer_image_processing::proxy::lanczos3;

use super::pixels::{PROXY_WEBP_CHROMA, PROXY_WEBP_QUALITY, encode_proxy_webp, proxy_picture};
use crate::media::images::processor::{HttpTitleImageProcessor, progressive_rows};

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
    HttpTitleImageProcessor::new_for_tests(true)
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

/// The proxy WebP the crate's one resize gives: the upright cached JPEG,
/// resized by `artwork::resize` when `width` is narrower, at the proxy's
/// quality and chroma.
fn one_resize_webp(bytes: &[u8], width: u32) -> Vec<u8> {
    let upright = proxy_picture(bytes, 1280, progressive_rows()).unwrap();
    let picture = if width >= upright.width() {
        upright
    } else {
        let height = scaled_height(upright.width(), upright.height(), width);
        resize(upright.view(), width, height).unwrap()
    };
    encode_webp_lossy(
        picture.as_bytes(),
        picture.width(),
        picture.height(),
        PROXY_WEBP_QUALITY,
        PROXY_WEBP_CHROMA,
        None,
    )
    .unwrap()
}

#[test]
fn downscales_are_the_one_resize_of_the_upright_picture() {
    for (name, bytes) in sources() {
        let upright = proxy_picture(&bytes, 1280, progressive_rows()).unwrap();
        assert_eq!(
            upright.as_bytes(),
            super::pixels::load(&bytes, u64::MAX).unwrap().1.as_bytes(),
            "{name}"
        );
        for width in [70, 150, 210] {
            let new = proxy_picture(&bytes, width, progressive_rows()).unwrap();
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

/// The processor's WebP is the pixel path's byte for byte, and both are the
/// one resize at the proxy's quality and chroma.
#[tokio::test]
async fn webp_matches_the_processor_and_the_one_resize() {
    let processor = old_processor().await;
    for (name, bytes) in sources() {
        let upright_width = proxy_picture(&bytes, 1280, progressive_rows())
            .unwrap()
            .width();
        for width in [70, 211, 317, 1280] {
            let new =
                on_artwork_pool(|| encode_proxy_webp(&bytes, width, progressive_rows())).unwrap();
            let old = processor
                .encode_cached_jpeg(bytes.clone(), width)
                .await
                .unwrap();
            assert_eq!(new, old, "{name} w{width}");
            assert_eq!(new, one_resize_webp(&bytes, width), "{name} w{width}");
            let decoded = image::load_from_memory(&new).unwrap();
            assert_eq!(decoded.width(), width.min(upright_width), "{name} w{width}");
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
        (
            "oversized",
            vec![0xFF; super::MAX_SOURCE_BYTES + 1],
            300,
            true,
        ),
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
        // A header larger than its data is a JPEG cut short.
        (
            "short colour data",
            claiming(small.clone(), 640, 480),
            300,
            true,
        ),
        ("short grey data", claiming(grey, 640, 480), 300, true),
    ];
    for (name, bytes, width, refused) in cases {
        let old = processor.encode_cached_jpeg(bytes.clone(), width).await;
        let new = on_artwork_pool(|| encode_proxy_webp(&bytes, width, progressive_rows()));
        match (old, new) {
            // Both decode what data there is; the downscale is the one resize.
            (Ok(_), Ok(new)) if !refused => {
                assert_eq!(new, one_resize_webp(&bytes, width), "{name}");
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
