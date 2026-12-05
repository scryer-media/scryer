//! Every production path that reaches rav1e runs on the artwork pool: each
//! encode sees only the pool's threads, the global Rayon pool is never
//! built, and the same encodes called from anywhere else are refused.

use std::sync::Arc;

use image::ImageEncoder;
use scryer_application::TitleImageProcessor;
use scryer_application::overlays::{PushImageFormat, PushPixels};

use super::pixels::artwork_error;
use super::processor::{AVIF_QUALITY, AVIF_SPEED, HttpTitleImageProcessor};
use crate::media::overlays::{OverlayRenderer, marker_input_hash};
use scryer_image_processing::{Rgba8, artwork};

/// `image` as artwork AVIF, the encode title images and overlay renders call.
fn encode_artwork_avif(image: &image::RgbaImage) -> scryer_application::AppResult<Vec<u8>> {
    let picture = Rgba8::from_vec(image.width(), image.height(), image.as_raw().clone()).unwrap();
    artwork::encode_avif(picture.view(), AVIF_SPEED, AVIF_QUALITY).map_err(artwork_error)
}

fn card(width: u32, height: u32) -> image::RgbaImage {
    image::RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([(x * 3) as u8, (y * 2) as u8, 140, 255])
    })
}

/// Where a closure ran: whether on a Rayon worker, that pool's size, and
/// whether the thread is an artwork worker.
fn placement() -> (bool, usize, bool) {
    let artwork = std::thread::current()
        .name()
        .is_some_and(|name| name.starts_with("scry-aw-"));
    (
        rayon::current_thread_index().is_some(),
        rayon::current_num_threads(),
        artwork,
    )
}

/// Nextest runs each test in its own process, so a `build_global` that
/// succeeds at the end proves no path created the global pool.
#[tokio::test]
async fn avif_paths_stay_on_the_artwork_pool_and_never_build_the_global_pool() {
    let processor = HttpTitleImageProcessor::new();
    processor.configure_encoding_workers(2).await.unwrap();
    let threads = 2.min(std::thread::available_parallelism().unwrap().get());

    // Cached JPEG proxy: decode, resize and a speed 10 AVIF on the pool.
    let rgb = image::RgbImage::from_pixel(120, 180, image::Rgb([45, 89, 120]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .write_image(rgb.as_raw(), 120, 180, image::ExtendedColorType::Rgb8)
        .unwrap();
    let proxy = processor.encode_cached_jpeg(jpeg, 100).await.unwrap();
    assert_eq!(
        image::guess_format(&proxy).unwrap(),
        image::ImageFormat::Avif
    );

    // Artwork AVIF, as title images and overlay renders call it.
    let (place, poster) = processor
        .run_on_artwork_pool("artwork avif", || {
            Ok((placement(), encode_artwork_avif(&card(90, 135))?))
        })
        .await
        .unwrap();
    assert_eq!(place, (true, threads, true));
    assert!(!poster.is_empty());

    // Overlay push encode with its marker, as the engine dispatches it.
    let pixels = PushPixels {
        width: 90,
        height: 135,
        rgba: Arc::new(card(90, 135).into_raw()),
    };
    let renderer = OverlayRenderer::new();
    let push_pixels = pixels.clone();
    let push_renderer = renderer.clone();
    let (place, pushed) = processor
        .run_on_artwork_pool("overlay push encode", move || {
            let bytes = push_renderer.encode_push(&push_pixels, PushImageFormat::Avif, "0a1b")?;
            Ok((placement(), bytes))
        })
        .await
        .unwrap();
    assert_eq!(place, (true, threads, true));
    assert_eq!(marker_input_hash(&pushed).as_deref(), Some("0a1b"));

    // The same encodes off the pool are refused rather than reaching rav1e.
    let off_pool = tokio::task::spawn_blocking(move || {
        (
            encode_artwork_avif(&card(8, 8)).is_err(),
            renderer
                .encode_push(&pixels, PushImageFormat::Avif, "0a1b")
                .is_err(),
        )
    })
    .await
    .unwrap();
    assert_eq!(off_pool, (true, true));
    let other_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .thread_name(|index| format!("other-{index}"))
        .build()
        .unwrap();
    assert!(other_pool.install(|| encode_artwork_avif(&card(8, 8)).is_err()));

    assert!(
        rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build_global()
            .is_ok(),
        "no AVIF path created the global Rayon pool"
    );
}

#[test]
fn a_named_thread_outside_rayon_is_refused() {
    let refused = std::thread::Builder::new()
        .name("scry-aw-impostor".into())
        .spawn(|| encode_artwork_avif(&card(8, 8)).is_err())
        .unwrap()
        .join()
        .unwrap();
    assert!(refused);
}
