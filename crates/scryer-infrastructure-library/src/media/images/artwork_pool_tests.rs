//! Every production path that reaches avif-turbo runs on the artwork pool: each
//! encode sees only the pool's threads, the global Rayon pool is never
//! built, and the same encodes called from anywhere else are refused.

use image::ImageEncoder;
use scryer_application::TitleImageProcessor;

use super::encode_policy::{POSTER_AVIF_QUALITY, POSTER_AVIF_SPEED};
use super::pixels;
use super::processor::HttpTitleImageProcessor;
use crate::media::overlays::encode_master;
use scryer_image_processing::Rgba8;

/// `image` as artwork AVIF, the encode title images and overlay renders call.
fn encode_artwork_avif(image: &image::RgbaImage) -> scryer_application::AppResult<Vec<u8>> {
    let picture = Rgba8::from_vec(image.width(), image.height(), image.as_raw().clone()).unwrap();
    pixels::encode_avif(picture.view(), POSTER_AVIF_SPEED, POSTER_AVIF_QUALITY)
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
    let processor = HttpTitleImageProcessor::new_for_tests();
    let threads = processor.workers();

    // Cached JPEG proxy: decode, resize and a lossy WebP on the pool.
    let rgb = image::RgbImage::from_pixel(120, 180, image::Rgb([45, 89, 120]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .write_image(rgb.as_raw(), 120, 180, image::ExtendedColorType::Rgb8)
        .unwrap();
    let proxy = processor.encode_cached_jpeg(jpeg, 100).await.unwrap();
    assert_eq!(
        image::guess_format(&proxy).unwrap(),
        image::ImageFormat::WebP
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

    // Overlay master encode, as the engine dispatches it when it stores a
    // poster's original.
    let mut source = Vec::new();
    image::codecs::png::PngEncoder::new(&mut source)
        .write_image(
            card(90, 135).as_raw(),
            90,
            135,
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    let master_source = source.clone();
    let (place, master) = processor
        .run_on_artwork_pool("overlay master encode", move || {
            Ok((placement(), encode_master(&master_source)?))
        })
        .await
        .unwrap();
    assert_eq!(place, (true, threads, true));
    assert_eq!(
        image::guess_format(&master).unwrap(),
        image::ImageFormat::Avif
    );

    // The same encodes off the pool are refused rather than reaching avif-turbo.
    let off_pool = tokio::task::spawn_blocking(move || {
        (
            encode_artwork_avif(&card(8, 8)).is_err(),
            encode_master(&source).is_err(),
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

/// A Rayon pool carrying the artwork thread names, but not built as the
/// artwork pool, is refused too.
#[test]
fn a_pool_named_like_the_artwork_pool_is_refused() {
    let impostor = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .thread_name(|index| format!("scry-aw-{index}"))
        .build()
        .unwrap();
    assert!(impostor.install(|| encode_artwork_avif(&card(8, 8)).is_err()));
}

/// An image alone on the pool encodes on all of its threads, and images side
/// by side on one each; a job that is over, or that panicked, no longer
/// counts.
#[tokio::test]
async fn encodes_side_by_side_take_one_thread_each() {
    let processor = HttpTitleImageProcessor::with_workers(4);
    let threads = || {
        processor.run_on_artwork_pool(
            "encoder threads",
            || Ok(super::processor::encoder_threads()),
        )
    };
    assert_eq!(threads().await.unwrap(), 4);
    let other = processor.pool().await.unwrap().job();
    assert_eq!(threads().await.unwrap(), 1);
    drop(other);
    let panicked = processor
        .run_on_artwork_pool("panicking", || -> scryer_application::AppResult<()> {
            panic!("on purpose")
        })
        .await;
    assert!(panicked.is_err());
    assert_eq!(threads().await.unwrap(), 4);
}
