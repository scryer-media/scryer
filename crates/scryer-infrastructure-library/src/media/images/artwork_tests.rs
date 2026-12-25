//! The artwork pipeline over synthetic inputs: decoded pixels against the
//! `image` crate's decoders, refusals and their codes, resizes, and AVIF
//! variants against the processor's own run.

use std::borrow::Cow;

use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};
use scryer_application::host_tier::HostTier;
use scryer_application::{AppError, TitleImageKind, TitleImageVariantSpec};

use super::pixels::{build_width_variants, load, load_width_variants_within, load_within};
use super::sniff::ImageFormat;
use crate::error_reasons::{
    MEDIA_IMAGE_DECODE_FAILED, MEDIA_IMAGE_DIMENSIONS_TOO_LARGE,
    MEDIA_IMAGE_FORMAT_DETECTION_FAILED, MEDIA_IMAGE_FORMAT_UNSUPPORTED, MEDIA_IMAGE_TRUNCATED,
};
use crate::media::images::encode_policy;
use crate::media::images::processor::{self, HttpTitleImageProcessor, source_pixel_limit};
use scryer_image_processing::Rgba8;
use scryer_image_processing::artwork::{encode_avif, resize, scaled_height};
use scryer_image_processing::codec::avif::pool_threads;
use scryer_image_processing::jpeg::ProgressiveRows;

const LIMIT: u64 = scryer_image_processing::limits::MAX_SOURCE_PIXELS;

/// How far a decoded JPEG sample may be from the `image` crate's.
const JPEG_ROUNDING: u8 = 2;

fn pattern(width: u32, height: u32, alpha: bool) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([
            (x * 37 + y * 11) as u8,
            (x * 5 + y * 71) as u8,
            (x * y + 3) as u8,
            if alpha { (x * 29 + y * 3) as u8 } else { 255 },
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

fn png(data: &[u8], width: u32, height: u32, color: ExtendedColorType) -> Vec<u8> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(data, width, height, color)
        .unwrap();
    out
}

fn palette_png() -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = ::png::Encoder::new(&mut out, 4, 2);
    encoder.set_color(::png::ColorType::Indexed);
    encoder.set_palette(vec![10, 20, 30, 40, 50, 60, 70, 80, 90]);
    encoder.set_trns(vec![0, 128]);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[0, 1, 2, 1, 2, 0, 1, 2]).unwrap();
    writer.finish().unwrap();
    out
}

/// A progressive colour JPEG of one DC scan: a flat, differing 8x8 block of
/// each component after another, at 4:4:4.
fn progressive_blocks(width: u16, height: u16) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xDB, 0, 67, 0];
    out.extend_from_slice(&[8; 64]);
    out.extend_from_slice(&[0xFF, 0xC2, 0, 17, 8]);
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&[3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0]);
    // Every size category from 0 to 11 has the four bit code of its number.
    out.extend_from_slice(&[0xFF, 0xC4, 0, 31, 0, 0, 0, 0, 12]);
    out.extend_from_slice(&[0; 12]);
    out.extend(0..12u8);
    out.extend_from_slice(&[0xFF, 0xDA, 0, 12, 3, 1, 0, 2, 0, 3, 0, 0, 0, 0]);
    let mut bits = Vec::new();
    let mut before = [0i32; 3];
    for block_y in 0..i32::from(height.div_ceil(8)) {
        for block_x in 0..i32::from(width.div_ceil(8)) {
            for (at, before) in before.iter_mut().enumerate() {
                let level = (block_x * 23 + block_y * 41 + at as i32 * 67) % 200 - 100;
                let change = level - *before;
                *before = level;
                let size = 32 - change.unsigned_abs().leading_zeros();
                let value = if change < 0 {
                    change + (1 << size) - 1
                } else {
                    change
                };
                bits.extend((0..4).rev().map(|bit| (size >> bit) & 1 == 1));
                bits.extend((0..size).rev().map(|bit| (value >> bit) & 1 == 1));
            }
        }
    }
    for byte in bits.chunks(8) {
        let packed = (0..8).fold(0u8, |packed, bit| {
            packed << 1 | u8::from(byte.get(bit).copied().unwrap_or(true))
        });
        out.push(packed);
        if packed == 0xFF {
            out.push(0);
        }
    }
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
}

/// `jpeg` with an Exif APP1 segment stating `orientation`.
pub(super) fn with_orientation(jpeg: &[u8], orientation: u16) -> Vec<u8> {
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

/// An AVIF of `pattern`, with an Exif item stating `orientation`.
fn avif_with_orientation(
    (width, height): (u32, u32),
    translucent: bool,
    orientation: u16,
) -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    tiff.extend_from_slice(&orientation.to_le_bytes());
    tiff.extend_from_slice(&[0; 6]);
    let source = pattern(width, height, translucent);
    artwork_pool(1)
        .install(|| {
            scryer_image_processing::codec::avif::encode_rgba8(
                source.as_raw(),
                width,
                height,
                10,
                85,
                Some(&tiff),
            )
        })
        .unwrap()
}

fn jpeg_claiming(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = jpeg(&DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        8,
        8,
        image::Rgb([45, 89, 120]),
    )));
    let sof = bytes.windows(2).position(|m| m == [0xFF, 0xC0]).unwrap();
    bytes[sof + 5..sof + 7].copy_from_slice(&height.to_be_bytes());
    bytes[sof + 7..sof + 9].copy_from_slice(&width.to_be_bytes());
    bytes
}

/// `bytes` decoded by the `image` crate and turned upright the way an EXIF
/// orientation asks.
fn image_oracle(bytes: &[u8], orientation: u16) -> RgbaImage {
    let image = image::load_from_memory(bytes).unwrap();
    match orientation {
        2 => image.fliph(),
        3 => image.rotate180(),
        4 => image.flipv(),
        5 => image.rotate90().fliph(),
        6 => image.rotate90(),
        7 => image.rotate270().fliph(),
        8 => image.rotate270(),
        _ => image,
    }
    .to_rgba8()
}

/// An artwork pool of `threads` workers, built as the processor builds its
/// own.
fn artwork_pool(threads: usize) -> processor::ArtworkPool {
    processor::artwork_pool(threads).unwrap()
}

#[test]
fn decoded_pixels_match_the_image_crate() {
    let opaque = pattern(33, 21, false);
    let translucent = pattern(33, 21, true);
    let rgb = DynamicImage::ImageRgba8(opaque.clone()).to_rgb8();
    let luma = DynamicImage::ImageRgba8(opaque.clone()).to_luma8();
    let base_jpeg = jpeg(&DynamicImage::ImageRgb8(rgb.clone()));
    let mut inputs = vec![
        ("jpeg-rgb", base_jpeg.clone(), 1),
        (
            "jpeg-grey",
            jpeg(&DynamicImage::ImageLuma8(luma.clone())),
            1,
        ),
        (
            "png-rgba",
            png(translucent.as_raw(), 33, 21, ExtendedColorType::Rgba8),
            1,
        ),
        (
            "png-rgb",
            png(rgb.as_raw(), 33, 21, ExtendedColorType::Rgb8),
            1,
        ),
        (
            "png-grey",
            png(luma.as_raw(), 33, 21, ExtendedColorType::L8),
            1,
        ),
        ("png-palette", palette_png(), 1),
    ];
    for orientation in 1..=8 {
        inputs.push((
            "jpeg-oriented",
            with_orientation(&base_jpeg, orientation),
            orientation,
        ));
    }
    for (name, bytes, orientation) in inputs {
        let old = image_oracle(&bytes, orientation);
        let (_, new) = load_within(&bytes, LIMIT).unwrap();
        assert_eq!((new.width(), new.height()), old.dimensions(), "{name}");
        // A JPEG decodes to libjpeg-turbo's samples, which the `image`
        // crate's decoder rounds differently by a step; every other format
        // is exact.
        let allowed = if name.starts_with("jpeg") {
            JPEG_ROUNDING
        } else {
            0
        };
        let apart = new
            .as_bytes()
            .iter()
            .zip(old.as_raw())
            .map(|(new, old)| new.abs_diff(*old))
            .max();
        assert!(apart <= Some(allowed), "{name}: {apart:?} apart");
    }
}

/// `image` rounds 16-bit samples to 8 bits; this pipeline keeps the high
/// byte. No sample differs by more than one.
#[test]
fn sixteen_bit_png_differs_by_at_most_one_level() {
    let samples: Vec<u16> = (0..33 * 21 * 4)
        .map(|i| (i * 2_531 % 65_536) as u16)
        .collect();
    let bytes = png(
        &samples
            .iter()
            .flat_map(|v| v.to_ne_bytes())
            .collect::<Vec<_>>(),
        33,
        21,
        ExtendedColorType::Rgba16,
    );
    let old = image_oracle(&bytes, 1);
    let (_, new) = load_within(&bytes, LIMIT).unwrap();
    let worst = old
        .as_raw()
        .iter()
        .zip(new.as_bytes())
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap();
    assert!(worst <= 1, "{worst}");
}

#[test]
fn refusals_carry_their_codes_and_facts() {
    let oversized = jpeg_claiming(20_000, 20_000);
    let limit = source_pixel_limit();
    let refused = load(&oversized).unwrap_err();
    assert_eq!(
        refused.validation_reason(),
        Some(MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
    );
    assert_eq!(
        refused.refusal_facts(),
        vec![
            scryer_application::RefusalFact::new("maxPixels", limit.to_string()),
            scryer_application::RefusalFact::new("pixels", "400000000".to_string()),
        ]
    );

    let good = jpeg(&DynamicImage::ImageRgb8(image::RgbImage::new(8, 8)));
    for (bytes, reason) in [
        (
            b"GIF89a\x01\0\x01\0".to_vec(),
            MEDIA_IMAGE_FORMAT_UNSUPPORTED,
        ),
        (b"BM....".to_vec(), MEDIA_IMAGE_FORMAT_UNSUPPORTED),
        (
            b"not an image".to_vec(),
            MEDIA_IMAGE_FORMAT_DETECTION_FAILED,
        ),
        (Vec::new(), MEDIA_IMAGE_FORMAT_DETECTION_FAILED),
        (good[..20].to_vec(), MEDIA_IMAGE_TRUNCATED),
        (b"\x89PNG\r\n\x1a\n\0\0".to_vec(), MEDIA_IMAGE_DECODE_FAILED),
    ] {
        let refused = load_within(&bytes, LIMIT).unwrap_err();
        assert_eq!(refused.validation_reason(), Some(reason));
        assert!(refused.refusal_facts().is_empty());
    }
}

/// WebP decodes through webp-turbo, losslessly here; a bare AVIF header with
/// no picture is refused as undecodable.
#[test]
fn webp_and_avif_sources_decode_through_the_codecs() {
    let mut webp = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
        .write_image(
            pattern(4, 4, false).as_raw(),
            4,
            4,
            ExtendedColorType::Rgba8,
        )
        .unwrap();
    let (format, decoded) = load_within(&webp, LIMIT).unwrap();
    assert_eq!(format, ImageFormat::Webp);
    assert_eq!(decoded.as_bytes(), pattern(4, 4, false).as_raw().as_slice());
    let avif = b"\0\0\0\x1cftypavif\0\0\0\0avifmif1miaf".to_vec();
    assert_eq!(
        load_within(&avif, LIMIT).unwrap_err().validation_reason(),
        Some(MEDIA_IMAGE_DECODE_FAILED)
    );
}

/// The crate's resize gives the requested sizes and the same pixels from a
/// cropped view as from a packed copy of that crop; variant heights round
/// down and never reach zero.
#[test]
fn resizes_keep_sizes_and_read_cropped_views_like_packed_copies() {
    for alpha in [false, true] {
        let source = pattern(97, 61, alpha);
        let picture = Rgba8::from_vec(97, 61, source.as_raw().clone()).unwrap();
        for (width, height) in [(48, 30), (13, 9), (97, 61), (1, 1)] {
            let new = resize(picture.view(), width, height).unwrap();
            assert_eq!((new.width(), new.height()), (width, height), "{alpha}");
        }
        let crop = picture.view().crop(10, 5, 40, 30).unwrap();
        let packed = image::imageops::crop_imm(&source, 10, 5, 40, 30).to_image();
        let packed = Rgba8::from_vec(40, 30, packed.into_raw()).unwrap();
        assert_eq!(
            resize(crop, 20, 15).unwrap().as_bytes(),
            resize(packed.view(), 20, 15).unwrap().as_bytes(),
            "{alpha}"
        );
    }
    for (w, h, target, expected) in [
        (800, 1200, 300, 450),
        (3, 7, 2, 4),
        (1000, 1, 10, 1),
        (5, 5, 9, 5),
    ] {
        assert_eq!(scaled_height(w, h, target), expected, "{w}x{h} to {target}");
    }
}

/// `bytes` through the processor and through `load` and
/// `build_width_variants` directly: the same source facts, variant keys and
/// sizes. A full-width variant is the same bytes; a narrower one is the
/// crate's one resize, encoded at the same speed and quality.
fn check_variants(case: &str, bytes: &[u8], specs: &[TitleImageVariantSpec]) {
    let old = HttpTitleImageProcessor::new_for_tests()
        .process_bytes_for_tests(
            TitleImageKind::Poster,
            "https://example.com/poster",
            bytes,
            specs.to_vec(),
        )
        .unwrap();
    let (format, picture) = load_within(bytes, LIMIT).unwrap();
    let pool = artwork_pool(2);
    let new = pool
        .install(|| build_width_variants(Cow::Borrowed(&picture), specs, 4, 85))
        .unwrap();
    assert_eq!(old.source_format, format.as_str(), "{case}");
    assert_eq!(
        (old.source_width, old.source_height),
        (picture.width() as i32, picture.height() as i32),
        "{case}"
    );
    assert_eq!(old.variants.len(), new.len(), "{case}");
    for (old, new) in old.variants.iter().zip(&new) {
        assert_eq!(
            (&old.variant_key, &old.format, old.width, old.height),
            (&new.variant_key, &new.format, new.width, new.height),
            "{case}"
        );
        let (width, height) = (new.width as u32, new.height as u32);
        if width == picture.width() {
            assert_eq!(old.digest, new.digest, "{case} {}", old.variant_key);
            assert!(old.bytes == new.bytes, "{case} {}", old.variant_key);
        } else {
            let expected = pool
                .install(|| {
                    encode_avif(
                        resize(picture.view(), width, height).unwrap().view(),
                        4,
                        85,
                        pool_threads(),
                    )
                })
                .unwrap();
            assert!(expected == new.bytes, "{case} {}", new.variant_key);
        }
    }
}

fn specs() -> Vec<TitleImageVariantSpec> {
    [("w48", 48), ("w500", 500), ("w21", 21)]
        .map(|(key, width)| TitleImageVariantSpec {
            variant_key: key.into(),
            width,
        })
        .to_vec()
}

#[test]
fn variants_match_the_processor_and_the_one_resize() {
    let source = DynamicImage::ImageRgba8(pattern(96, 144, false));
    let inputs = [
        ("jpeg", jpeg(&DynamicImage::ImageRgb8(source.to_rgb8()))),
        (
            "jpeg, orientation 6",
            with_orientation(&jpeg(&DynamicImage::ImageRgb8(source.to_rgb8())), 6),
        ),
        (
            "png",
            png(source.as_bytes(), 96, 144, ExtendedColorType::Rgba8),
        ),
    ];
    for (case, bytes) in inputs {
        check_variants(case, &bytes, &specs());
    }
    assert_eq!(ImageFormat::Jpeg.as_str(), "jpeg");
}

/// The variants of `bytes` straight from its bytes and from its whole
/// decoded picture: the same format, size and AVIF bytes, or the same
/// refusal.
fn assert_loaded_variants_match_the_whole_picture(
    case: &str,
    bytes: &[u8],
    max_pixels: u64,
    specs: &[TitleImageVariantSpec],
) {
    let pool = artwork_pool(2);
    let streamed = pool.install(|| {
        load_width_variants_within(bytes, max_pixels, ProgressiveRows::Banded, specs, 4, 85)
    });
    let whole_planes = pool.install(|| {
        load_width_variants_within(
            bytes,
            max_pixels,
            ProgressiveRows::WholePlanes,
            specs,
            4,
            85,
        )
    });
    assert_eq!(
        format!("{whole_planes:?}"),
        format!("{streamed:?}"),
        "{case}: banded and whole-plane rows differ"
    );
    let whole = pool.install(|| {
        let (format, picture) = load_within(bytes, max_pixels)?;
        let size = (picture.width(), picture.height());
        build_width_variants(Cow::Owned(picture), specs, 4, 85).map(|v| (format, size, v))
    });
    let (streamed, whole) = match (streamed, whole) {
        (Ok(streamed), Ok(whole)) => (streamed, whole),
        (Err(streamed), Err(whole)) => {
            assert_eq!(
                streamed.validation_reason(),
                whole.validation_reason(),
                "{case}"
            );
            assert_eq!(streamed.to_string(), whole.to_string(), "{case}");
            return;
        }
        (streamed, whole) => panic!("{case}: {:?} against {:?}", streamed.err(), whole.err()),
    };
    assert_eq!((streamed.0, streamed.1), (whole.0, whole.1), "{case}");
    assert_eq!(streamed.2.len(), specs.len(), "{case}");
    assert_eq!(whole.2.len(), specs.len(), "{case}");
    for (streamed, whole) in streamed.2.iter().zip(&whole.2) {
        assert_eq!(
            (
                &streamed.variant_key,
                &streamed.format,
                streamed.width,
                streamed.height
            ),
            (&whole.variant_key, &whole.format, whole.width, whole.height),
            "{case}"
        );
        assert_eq!(
            streamed.digest, whole.digest,
            "{case} {}",
            whole.variant_key
        );
        assert!(
            streamed.bytes == whole.bytes,
            "{case} {}",
            whole.variant_key
        );
    }
}

fn width_specs(widths: &[(&str, u32)]) -> Vec<TitleImageVariantSpec> {
    widths
        .iter()
        .map(|&(key, width)| TitleImageVariantSpec {
            variant_key: key.into(),
            width,
        })
        .collect()
}

/// The rows of a JPEG or an AVIF go into the resize, turned upright first when
/// its EXIF says so; every other source is decoded whole. Either way the
/// variants are byte for byte those of the whole picture, and a refusal
/// is the whole decode's.
#[test]
fn variants_straight_from_the_bytes_are_the_whole_picture_variants() {
    let source = DynamicImage::ImageRgba8(pattern(96, 144, false));
    let plain = jpeg(&DynamicImage::ImageRgb8(source.to_rgb8()));
    let narrower = width_specs(&[("w48", 48), ("w21", 21), ("w95", 95)]);
    let mixed = width_specs(&[("w48", 48), ("w500", 500)]);
    let repeated = width_specs(&[("w500", 500), ("w48", 48), ("w900", 900), ("other", 48)]);
    let cut = plain[..plain.len() / 2].to_vec();
    let avif =
        |translucent, orientation| avif_with_orientation((96, 144), translucent, orientation);
    let mut cut_avif = avif(false, 1);
    cut_avif.truncate(cut_avif.len() - 8);
    let cases = [
        ("jpeg without exif", plain.clone(), &narrower),
        (
            "jpeg, orientation 1",
            with_orientation(&plain, 1),
            &narrower,
        ),
        (
            "jpeg, orientation 2",
            with_orientation(&plain, 2),
            &narrower,
        ),
        (
            "jpeg, orientation 6",
            with_orientation(&plain, 6),
            &narrower,
        ),
        (
            "jpeg, orientation 0",
            with_orientation(&plain, 0),
            &narrower,
        ),
        ("jpeg, a full-width variant", plain.clone(), &mixed),
        (
            "jpeg, orientation 8, repeated full-width variants",
            with_orientation(&plain, 8),
            &repeated,
        ),
        ("progressive jpeg", progressive_blocks(96, 144), &narrower),
        (
            "progressive jpeg, orientation 5, a full-width variant",
            with_orientation(&progressive_blocks(96, 144), 5),
            &mixed,
        ),
        (
            "png",
            png(source.as_bytes(), 96, 144, ExtendedColorType::Rgba8),
            &narrower,
        ),
        (
            "translucent png",
            png(
                pattern(96, 144, true).as_raw(),
                96,
                144,
                ExtendedColorType::Rgba8,
            ),
            &narrower,
        ),
        ("jpeg cut short", cut, &narrower),
        ("avif", avif(false, 1), &narrower),
        ("avif, orientation 2", avif(false, 2), &mixed),
        ("avif, orientation 6", avif(false, 6), &narrower),
        (
            "avif, repeated full-width variants",
            avif(false, 1),
            &repeated,
        ),
        (
            "avif, turned by its container",
            with_container_rotation(&avif(false, 8), 1),
            &mixed,
        ),
        ("translucent avif", avif(true, 1), &narrower),
        ("translucent avif, orientation 6", avif(true, 6), &narrower),
        (
            "translucent avif, a full-width variant",
            avif(true, 1),
            &mixed,
        ),
        ("translucent avif, repeated", avif(true, 1), &repeated),
        ("avif cut short", cut_avif, &narrower),
    ];
    for (case, bytes, specs) in &cases {
        assert_loaded_variants_match_the_whole_picture(case, bytes, LIMIT, specs);
    }
    assert_loaded_variants_match_the_whole_picture(
        "jpeg past the pixel limit",
        &plain,
        96 * 144 - 1,
        &narrower,
    );
    let refused = artwork_pool(1)
        .install(|| {
            load_width_variants_within(
                &plain,
                96 * 144 - 1,
                ProgressiveRows::Banded,
                &narrower,
                4,
                85,
            )
        })
        .unwrap_err();
    assert_eq!(
        refused.validation_reason(),
        Some(MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
    );
}

#[test]
fn variants_refuse_outside_the_artwork_pool() {
    let picture = Rgba8::from_vec(8, 8, pattern(8, 8, false).into_raw()).unwrap();
    let specs = [TitleImageVariantSpec {
        variant_key: "w8".into(),
        width: 8,
    }];
    let refused = build_width_variants(Cow::Borrowed(&picture), &specs, 4, 85).unwrap_err();
    assert!(matches!(refused, AppError::Repository(_)), "{refused:?}");
    // A Rayon pool with other thread names is refused too.
    let other = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .unwrap();
    assert!(
        other
            .install(|| build_width_variants(Cow::Borrowed(&picture), &specs, 4, 85))
            .is_err()
    );
}

/// Translucent PNG artwork: a poster with fully transparent margins and a
/// soft-edged vignette, hard-edged cut-outs, and an RGBA file whose alpha is
/// all 255, checked as `check_variants` describes.
#[test]
fn translucent_variants_match_the_processor_and_the_one_resize() {
    let (w, h) = (96u32, 144u32);
    let base = pattern(w, h, false);
    let with_alpha = |alpha: &dyn Fn(u32, u32) -> u8| {
        let mut image = base.clone();
        for (x, y, px) in image.enumerate_pixels_mut() {
            px.0[3] = alpha(x, y);
        }
        png(image.as_raw(), w, h, ExtendedColorType::Rgba8)
    };
    let soft = |x: u32, y: u32| {
        let (dx, dy) = (x as f32 - 48., y as f32 - 72.);
        let d = (dx * dx / (40. * 40.) + dy * dy / (64. * 64.)).sqrt();
        ((1.2 - d) * 4. * 255.).clamp(0., 255.) as u8
    };
    let margins = |x: u32, y: u32| {
        if !(12..84).contains(&x) || y < 10 {
            0
        } else if y < 30 {
            ((y - 10) * 12) as u8
        } else {
            255
        }
    };
    let cut_outs = |x: u32, y: u32| {
        if (x / 8 + y / 8).is_multiple_of(4) {
            0
        } else {
            255
        }
    };
    let inputs = [
        ("soft edges", with_alpha(&soft)),
        ("transparent margins", with_alpha(&margins)),
        ("hard cut-outs", with_alpha(&cut_outs)),
        ("RGBA, all 255", with_alpha(&|_, _| 255)),
    ];
    for (case, bytes) in inputs {
        check_variants(case, &bytes, &specs());
    }
}

/// An overlay marker attached through the crate's AVIF encoder reads back
/// through the overlay engine's marker parser.
#[test]
fn crate_avif_exif_reads_back_as_the_overlay_marker() {
    let text = b"scryer-overlay:v1:0123abcd\0";
    let mut tiff = b"II*\0".to_vec();
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x010Eu16.to_le_bytes());
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&(text.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&26u32.to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    tiff.extend_from_slice(text);
    let (w, h) = (90, 135);
    let rgba: Vec<u8> = (0..w * h)
        .flat_map(|i| [(i % 251) as u8, 90, 160, 255])
        .collect();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .thread_name(|index| format!("scry-aw-test-{index}"))
        .build()
        .unwrap();
    for exif in [tiff.clone(), [vec![0; 4], tiff].concat()] {
        let avif = pool
            .install(|| {
                scryer_image_processing::codec::avif::encode_rgba8(&rgba, w, h, 10, 60, Some(&exif))
            })
            .unwrap();
        assert!(crate::media::overlays::has_marker(&avif));
        assert_eq!(
            crate::media::overlays::marker_input_hash(&avif).as_deref(),
            Some("0123abcd")
        );
    }
}

/// `avif`, an opaque file with an Exif item as this crate's encoder writes
/// it, with an `irot` property of `turns` quarter turns anticlockwise.
fn with_container_rotation(avif: &[u8], turns: u8) -> Vec<u8> {
    let at = |kind: &[u8; 4]| {
        avif.windows(4)
            .position(|window| window == kind)
            .expect("box")
            - 4
    };
    let (iloc, ipma, mdat) = (at(b"iloc"), at(b"ipma"), at(b"mdat"));
    let mut out = avif.to_vec();
    let mut add = |at: usize, more: u32| {
        let field = &mut out[at..at + 4];
        let value = u32::from_be_bytes(field.try_into().unwrap()) + more;
        field.copy_from_slice(&value.to_be_bytes());
    };
    // The property and its association make ten bytes, before `mdat`.
    for (kind, more) in [(b"meta", 10), (b"iprp", 10), (b"ipco", 9), (b"ipma", 1)] {
        add(at(kind), more);
    }
    // Two items: Exif in one or two extents, then the colour in one. Each
    // is an id, a data reference and an extent count, then the extents.
    let mut item = iloc + 16;
    for _ in 0..2 {
        let extents = usize::from(avif[item + 5]);
        for extent in 0..extents {
            add(item + 6 + extent * 8, 10);
        }
        item += 6 + extents * 8;
    }
    // One entry: version and flags, a count, the item, its property count.
    out[ipma + 18] += 1;
    out.insert(mdat, 0x80 | 4);
    let irot = [&9u32.to_be_bytes()[..], b"irot", &[turns]].concat();
    out.splice(ipma..ipma, irot);
    out
}

/// A picture that its AVIF container turns is turned once: the EXIF
/// orientation beside it says the same again. Without the container's
/// rotation the EXIF orientation is what turns it.
#[test]
fn an_avif_is_turned_by_its_container_or_else_by_its_exif() {
    let encode = |orientation| avif_with_orientation((40, 60), false, orientation);
    let load = |bytes: &[u8]| load_within(bytes, LIMIT).expect("load reads AVIF").1;
    let stored = load(&encode(1));
    assert_eq!((stored.width(), stored.height()), (40, 60));
    // One quarter turn anticlockwise is orientation 8.
    let upright = scryer_image_processing::orient::orient(stored, 8);
    assert_eq!((upright.width(), upright.height()), (60, 40));
    assert!(load(&encode(8)) == upright, "EXIF alone");
    for (case, orientation) in [("container alone", 1), ("both", 8)] {
        let turned = with_container_rotation(&encode(orientation), 1);
        assert!(load(&turned) == upright, "{case}");
        let premultiplied = super::pixels::load_premultiplied(&turned).expect("premultiplied");
        assert_eq!((premultiplied.width, premultiplied.height), (60, 40));
        assert!(premultiplied.rgba == upright.as_bytes(), "{case}");
    }
}

/// A master decoded for drawing: one without alpha is straight RGBA and says
/// so, a translucent one is multiplied and says it has alpha.
#[test]
fn a_premultiplied_master_reports_the_alpha_it_has() {
    use scryer_image_processing::codec::avif_decode::{AlphaOutput, read_avif};

    for translucent in [false, true] {
        let source = Rgba8::from_vec(40, 60, pattern(40, 60, translucent).into_raw()).unwrap();
        let avif = artwork_pool(1)
            .install(|| encode_avif(source.view(), 10, 85, pool_threads()))
            .unwrap();
        let still = read_avif(&avif, LIMIT).unwrap();
        assert_eq!(still.has_alpha(), translucent);
        let mut expected = vec![0; still.rgba_len()];
        still
            .write_rgba(&mut expected, AlphaOutput::Premultiplied)
            .unwrap();
        let any_alpha = expected
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] < 255);
        assert_eq!(any_alpha, translucent);

        let master = super::pixels::load_premultiplied(&avif).unwrap();
        assert_eq!((master.width, master.height), (40, 60));
        assert_eq!(master.has_alpha, translucent);
        assert!(master.rgba == expected, "translucent {translucent}");
        let straight = load_within(&avif, LIMIT).unwrap().1;
        assert_eq!(straight.is_opaque(), !translucent);
        assert_eq!(master.rgba == straight.as_bytes(), !translucent);
    }
}

/// The artwork decoder reads AVIF and WebP through the image crate's
/// codecs, and their refusals reach the application with their reason
/// codes.
#[test]
fn codec_decodes_and_refusals_keep_their_reason_codes() {
    use scryer_image_processing::codec::avif_decode::{AlphaOutput, read_avif};
    use scryer_image_processing::codec::webp::{WebpChroma, decode_webp_into, encode_webp_lossy};

    use super::pixels::artwork_error;
    use crate::error_reasons::MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED;

    let source = pattern(40, 60, false);
    let picture = Rgba8::from_vec(40, 60, source.as_raw().clone()).unwrap();
    let avif = processor::artwork_pool(2)
        .unwrap()
        .install(|| {
            encode_avif(
                picture.view(),
                encode_policy::POSTER_AVIF_SPEED,
                encode_policy::POSTER_AVIF_QUALITY,
                pool_threads(),
            )
        })
        .unwrap();
    let picture = read_avif(&avif, u64::MAX).unwrap();
    let mut straight = vec![0; picture.rgba_len()];
    picture
        .write_rgba(&mut straight, AlphaOutput::Straight)
        .unwrap();
    let (_, decoded) = load_within(&avif, LIMIT).expect("load reads AVIF");
    assert_eq!((decoded.width(), decoded.height()), (40, 60));
    assert_eq!(decoded.as_bytes(), straight.as_slice());

    let refused = artwork_error(read_avif(&avif, 40 * 60 - 1).err().unwrap());
    assert_eq!(
        refused.validation_reason(),
        Some(MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
    );
    assert!(
        refused
            .refusal_facts()
            .contains(&scryer_application::RefusalFact::new(
                "maxPixels",
                "2399".to_string()
            ))
    );
    for garbage in [&b"not an image"[..], &avif[..avif.len() - 8]] {
        // The container refuses the first, the decode the second.
        let refused = read_avif(garbage, u64::MAX)
            .and_then(|picture| {
                let mut out = vec![0; picture.rgba_len()];
                picture.write_rgba(&mut out, AlphaOutput::Straight)
            })
            .unwrap_err();
        let refused = artwork_error(refused);
        assert_eq!(refused.validation_reason(), Some(MEDIA_IMAGE_DECODE_FAILED));
    }

    let cut = load_within(&avif[..avif.len() - 8], LIMIT).err().unwrap();
    assert_eq!(cut.validation_reason(), Some(MEDIA_IMAGE_DECODE_FAILED));

    let webp =
        encode_webp_lossy(source.as_raw(), 40, 60, 90.0, WebpChroma::Standard, None).unwrap();
    let (_, decoded) = load_within(&webp, LIMIT).expect("load reads WebP");
    assert_eq!((decoded.width(), decoded.height()), (40, 60));
    let mut out = Vec::new();
    let refused = artwork_error(decode_webp_into(&webp, 40 * 60 - 1, &mut out).unwrap_err());
    assert_eq!(
        refused.validation_reason(),
        Some(MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
    );
    let refused =
        artwork_error(decode_webp_into(&webp[..webp.len() / 2], u64::MAX, &mut out).unwrap_err());
    assert_eq!(refused.validation_reason(), Some(MEDIA_IMAGE_DECODE_FAILED));

    assert_eq!(
        artwork_error(scryer_image_processing::ImageError::JpegSamplingUnsupported)
            .validation_reason(),
        Some(MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED)
    );
}

/// A JPEG cut short is refused with its own code by the artwork load and
/// by the cached-JPEG proxy, at full width and when it downscales.
#[test]
fn jpegs_cut_short_are_refused_as_truncated_by_artwork_and_the_proxy() {
    use super::pixels::proxy_picture;

    let whole = jpeg(
        &DynamicImage::ImageRgba8(pattern(64, 48, false))
            .to_rgb8()
            .into(),
    );
    for cut in [whole.len() / 2, whole.len() - 2] {
        let cut = &whole[..cut];
        let reason = |error: AppError| error.validation_reason();
        assert_eq!(
            load_within(cut, LIMIT).err().and_then(reason),
            Some(MEDIA_IMAGE_TRUNCATED),
            "{}",
            cut.len()
        );
        for width in [64, 20] {
            for progressive in [ProgressiveRows::Banded, ProgressiveRows::WholePlanes] {
                assert_eq!(
                    proxy_picture(cut, width, progressive)
                        .err()
                        .and_then(reason),
                    Some(MEDIA_IMAGE_TRUNCATED),
                    "{} to {width} {progressive:?}",
                    cut.len()
                );
            }
        }
    }
    assert!(load_within(&whole, LIMIT).is_ok());
}

/// A poster master, an episode master and its small copy are byte for byte
/// those of the source decoded whole, turned upright and then resized, from
/// a baseline and a progressive JPEG and an AVIF with and without alpha, in
/// each EXIF orientation, larger than the masters and within them.
#[test]
fn masters_from_source_rows_are_the_whole_picture_masters() {
    use scryer_application::overlays::{
        EPISODE_MASTER_MAX_HEIGHT, EPISODE_MASTER_MAX_WIDTH, EPISODE_MASTER_SMALL_WIDTH, fit_within,
    };
    use scryer_image_processing::codec::webp::encode_webp_lossy;
    let webp = |picture: &Rgba8| {
        encode_webp_lossy(
            picture.as_bytes(),
            picture.width(),
            picture.height(),
            encode_policy::EPISODE_MASTER_WEBP_QUALITY,
            encode_policy::EPISODE_MASTER_WEBP_CHROMA,
            None,
        )
        .unwrap()
    };
    let baseline = |width, height| {
        jpeg(&DynamicImage::ImageRgb8(
            DynamicImage::ImageRgba8(pattern(width, height, false)).to_rgb8(),
        ))
    };
    let pool = artwork_pool(2);
    let turned = |stored: Vec<u8>| move |at| with_orientation(&stored, at);
    let avif = |size, translucent| move |at| avif_with_orientation(size, translucent, at);
    type Stored = Box<dyn Fn(u16) -> Vec<u8>>;
    let codings: [(&str, Stored, Stored); 4] = [
        (
            "baseline",
            Box::new(turned(baseline(1400, 210))),
            Box::new(turned(baseline(77, 50))),
        ),
        (
            "progressive",
            Box::new(turned(progressive_blocks(1400, 210))),
            Box::new(turned(progressive_blocks(77, 50))),
        ),
        (
            "avif",
            Box::new(avif((1400, 210), false)),
            Box::new(avif((77, 50), false)),
        ),
        (
            "translucent avif",
            Box::new(avif((1400, 210), true)),
            Box::new(avif((77, 50), true)),
        ),
    ];
    for (coding, large, small) in &codings {
        for (stored, orientation) in (1..=8).map(|at| (large, at)).chain([(small, 1)]) {
            let case = format!("{coding} orientation {orientation}");
            let bytes = stored(orientation);
            let (_, picture) = load_within(&bytes, LIMIT).unwrap();
            let within = |bounds| {
                let (width, height) = fit_within(picture.width(), picture.height(), bounds);
                resize(picture.view(), width, height).unwrap()
            };
            let made = pool
                .install(|| crate::media::overlays::encode_master(&bytes))
                .unwrap();
            let want = pool
                .install(|| {
                    encode_avif(
                        within((1000, 1500)).view(),
                        encode_policy::OVERLAY_MASTER_AVIF_SPEED,
                        encode_policy::OVERLAY_MASTER_AVIF_QUALITY,
                        pool_threads(),
                    )
                })
                .unwrap();
            assert!(made == want, "{case} poster master");

            let master = within((EPISODE_MASTER_MAX_WIDTH, EPISODE_MASTER_MAX_HEIGHT));
            let size = (master.width(), master.height());
            let width = EPISODE_MASTER_SMALL_WIDTH.min(size.0);
            let height = scaled_height(size.0, size.1, width);
            let small = resize(master.view(), width, height).unwrap();
            let made = pool
                .install(|| crate::media::overlays::encode_episode_master(&bytes))
                .unwrap();
            assert_eq!((made.master.0, made.master.1), size, "{case}");
            assert_eq!((made.small.0, made.small.1), (width, height), "{case}");
            assert!(made.master.2 == webp(&master), "{case} episode master");
            assert!(made.small.2 == webp(&small), "{case} episode small");
        }
    }
}

#[test]
fn an_owned_source_gives_the_borrowed_bytes_with_the_full_size_repeated() {
    let specs: Vec<TitleImageVariantSpec> = [("full", 500), ("w48", 48), ("same", 96), ("w21", 21)]
        .map(|(key, width)| TitleImageVariantSpec {
            variant_key: key.into(),
            width,
        })
        .to_vec();
    let pool = artwork_pool(2);
    for alpha in [false, true] {
        let picture = Rgba8::from_vec(96, 144, pattern(96, 144, alpha).into_raw()).unwrap();
        let (borrowed, owned, direct) = pool.install(|| {
            (
                build_width_variants(Cow::Borrowed(&picture), &specs, 4, 85).unwrap(),
                build_width_variants(Cow::Owned(picture.clone()), &specs, 4, 85).unwrap(),
                encode_avif(picture.view(), 4, 85, pool_threads()).unwrap(),
            )
        });
        assert_eq!(borrowed.len(), specs.len());
        for (borrowed, owned) in borrowed.iter().zip(&owned) {
            assert_eq!(
                (
                    &borrowed.variant_key,
                    borrowed.width,
                    borrowed.height,
                    &borrowed.digest
                ),
                (&owned.variant_key, owned.width, owned.height, &owned.digest),
                "alpha {alpha}"
            );
            assert!(
                borrowed.bytes == owned.bytes,
                "alpha {alpha} {}",
                owned.variant_key
            );
        }
        assert!(
            owned[0].bytes == direct && owned[2].bytes == direct,
            "alpha {alpha}"
        );
        assert_eq!((owned[1].width, owned[3].width), (48, 21));
    }
}

/// A photo-like JPEG: smooth gradients under fine deterministic grain, so
/// it carries the detail a real one does.
pub(super) fn photo_jpeg(width: u32, height: u32) -> Vec<u8> {
    let photo = image::RgbImage::from_fn(width, height, |x, y| {
        let grain = ((x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)) >> 13) % 24;
        image::Rgb([
            (x * 200 / width + grain) as u8,
            (y * 200 / height + grain) as u8,
            ((x + y) * 160 / (width + height) + grain) as u8,
        ])
    });
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90)
        .encode_image(&photo)
        .unwrap();
    out
}

/// `jpeg` rewritten as a progressive JPEG by the local `jpegtran`, in
/// memory, without changing its coefficients.
pub(super) fn progressive_jpeg(jpeg: &[u8]) -> Option<Vec<u8>> {
    use std::io::Write;
    let mut child = std::process::Command::new("jpegtran")
        .args(["-progressive", "-copy", "none"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    let input = jpeg.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output().ok()?;
    writer.join().ok()?.ok()?;
    (out.status.success() && !out.stdout.is_empty()).then_some(out.stdout)
}

/// Title artwork from its bytes to its AVIF variants, as the title image
/// path runs it: decoded whole then resized, against streamed into the
/// resize. Peak heap of every thread and wall time, on one artwork worker
/// and on four running four images at once. Synthetic posters and
/// backdrops, baseline and progressive, and the JPEGs listed, colon
/// separated, in `SCRYER_ARTWORK_CORPUS`.
#[tokio::test]
#[ignore = "timing run, not a check"]
async fn title_artwork_load_memory() {
    use scryer_application::disk::Disk;
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    for (width, height, what) in [(2000, 3000, "poster"), (3840, 2160, "backdrop")] {
        let baseline = photo_jpeg(width, height);
        if let Some(progressive) = progressive_jpeg(&baseline) {
            inputs.push((format!("synthetic {what} progressive"), progressive));
        } else {
            println!("jpegtran unavailable: synthetic progressive rows skipped");
        }
        inputs.push((format!("synthetic {what} baseline"), baseline));
    }
    for path in std::env::var("SCRYER_ARTWORK_CORPUS")
        .unwrap_or_default()
        .split(':')
        .filter(|path| !path.is_empty())
    {
        let path = std::path::PathBuf::from(path);
        let bytes = Disk::process().read(path.clone()).await.unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        inputs.push((format!("corpus {name}"), bytes));
    }

    println!(
        "| input | size | threads | path | peak heap | ms per batch | ms per image | 200,000 images (multiplied out) |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for (label, bytes) in &inputs {
        let (_, picture) = load_within(bytes, LIMIT).unwrap();
        let (width, height) = (picture.width(), picture.height());
        drop(picture);
        let kind = if width > height {
            TitleImageKind::Fanart
        } else {
            TitleImageKind::Poster
        };
        let specs = match kind {
            TitleImageKind::Fanart => width_specs(&[("w1280", 1280)]),
            TitleImageKind::Poster => width_specs(&[("w250", 250), ("w70", 70)]),
        };
        let (speed, quality) = encode_policy::title_artwork_avif(kind, HostTier::Standard);
        let whole = || {
            let (_, picture) = load_within(bytes, LIMIT).unwrap();
            build_width_variants(Cow::Owned(picture), &specs, speed, quality).unwrap()
        };
        let streamed = || {
            load_width_variants_within(
                bytes,
                LIMIT,
                ProgressiveRows::Banded,
                &specs,
                speed,
                quality,
            )
            .unwrap()
            .2
        };
        for threads in [1, 4] {
            let pool = artwork_pool(threads);
            for (path, run) in [
                ("whole", &whole as &(dyn Fn() -> _ + Sync)),
                ("streamed", &streamed as &(dyn Fn() -> _ + Sync)),
            ] {
                let batch = || {
                    pool.scope(|scope| {
                        for _ in 0..threads {
                            scope.spawn(|_| {
                                std::hint::black_box(run());
                            });
                        }
                    })
                };
                batch();
                let mut times = Vec::new();
                let mut peak = 0;
                for _ in 0..3 {
                    let before = crate::test_alloc::reset_peak();
                    let start = std::time::Instant::now();
                    batch();
                    times.push(start.elapsed().as_secs_f64() * 1000.0);
                    peak = peak.max(crate::test_alloc::peak().saturating_sub(before));
                }
                times.sort_by(f64::total_cmp);
                let ms = times[1];
                let per_image = ms / threads as f64;
                let hours = per_image * 200_000.0 / 3_600_000.0;
                println!(
                    "| {label} | {width}x{height} | {threads} | {path} | {:.2} MiB | {ms:.1} | {per_image:.1} | {hours:.1} h |",
                    peak as f64 / (1024.0 * 1024.0)
                );
            }
        }
    }
}

/// Title artwork through the title path's own load, under each host tier's
/// profile: small (one worker) and standard (four workers running four
/// images at once).
/// Peak heap of every thread beside each timing, per input and summed up
/// per profile. The JPEGs listed, colon separated, in
/// `SCRYER_ARTWORK_CORPUS`.
#[tokio::test]
#[ignore = "timing run, not a check"]
async fn title_artwork_tier_profiles() {
    use scryer_application::disk::Disk;
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    for path in std::env::var("SCRYER_ARTWORK_CORPUS")
        .unwrap_or_default()
        .split(':')
        .filter(|path| !path.is_empty())
    {
        let path = std::path::PathBuf::from(path);
        let bytes = Disk::process().read(path.clone()).await.unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        inputs.push((name, bytes));
    }
    let profiles = [
        ("small", 1, processor::PROGRESSIVE_ROWS),
        ("standard", 4, processor::PROGRESSIVE_ROWS),
    ];
    // (profile, progressive) -> (images, summed ms per image, peak bytes)
    let mut totals = std::collections::BTreeMap::<(&str, bool), (usize, f64, usize)>::new();
    println!("| input | size | profile | workers | peak heap | ms per batch | ms per image |");
    println!("|---|---|---|---|---|---|---|");
    for (label, bytes) in &inputs {
        // A progressive frame header (SOF2) before the first scan.
        let sos = bytes
            .windows(2)
            .position(|m| m == [0xFF, 0xDA])
            .unwrap_or(bytes.len());
        let progressive = bytes[..sos].windows(2).any(|m| m == [0xFF, 0xC2]);
        let (width, height) = scryer_image_processing::jpeg::jpeg_dimensions(bytes, LIMIT).unwrap();
        let kind = if width > height {
            TitleImageKind::Fanart
        } else {
            TitleImageKind::Poster
        };
        let specs = match kind {
            TitleImageKind::Fanart => width_specs(&[("w1280", 1280)]),
            TitleImageKind::Poster => width_specs(&[("w250", 250), ("w70", 70)]),
        };
        let (speed, quality) = encode_policy::title_artwork_avif(kind, HostTier::Standard);
        for (profile, workers, rows) in profiles {
            let pool = artwork_pool(workers);
            let batch = || {
                pool.scope(|scope| {
                    for _ in 0..workers {
                        scope.spawn(|_| {
                            std::hint::black_box(
                                load_width_variants_within(
                                    bytes, LIMIT, rows, &specs, speed, quality,
                                )
                                .unwrap(),
                            );
                        });
                    }
                })
            };
            batch();
            let mut times = Vec::new();
            let mut peak = 0;
            for _ in 0..3 {
                let before = crate::test_alloc::reset_peak();
                let start = std::time::Instant::now();
                batch();
                times.push(start.elapsed().as_secs_f64() * 1000.0);
                peak = peak.max(crate::test_alloc::peak().saturating_sub(before));
            }
            times.sort_by(f64::total_cmp);
            let ms = times[1];
            let per_image = ms / workers as f64;
            let total = totals.entry((profile, progressive)).or_default();
            total.0 += 1;
            total.1 += per_image;
            total.2 = total.2.max(peak);
            println!(
                "| {label} | {width}x{height} | {profile} | {workers} | {:.2} MiB | {ms:.1} | {per_image:.1} |",
                peak as f64 / (1024.0 * 1024.0)
            );
        }
    }
    println!();
    println!(
        "| profile | JPEGs | images | mean ms per image | highest peak heap | 200,000 images (multiplied out) |"
    );
    println!("|---|---|---|---|---|---|");
    for ((profile, progressive), (images, ms, peak)) in totals {
        let mean = ms / images as f64;
        println!(
            "| {profile} | {} | {images} | {mean:.1} | {:.2} MiB | {:.1} h |",
            if progressive {
                "progressive"
            } else {
                "baseline"
            },
            peak as f64 / (1024.0 * 1024.0),
            mean * 200_000.0 / 3_600_000.0
        );
    }
}

/// A JPEG streamed to variants all narrower than it never holds its whole
/// picture, as RGBA or RGB, which the whole decode does.
#[test]
fn a_jpeg_streamed_to_narrower_variants_never_holds_its_whole_picture() {
    let bytes = photo_jpeg(1000, 1500);
    let rgba = 1000 * 1500 * 4;
    let specs = width_specs(&[("w16", 16)]);
    let pool = artwork_pool(1);
    let peak_of = |run: &(dyn Fn() + Sync)| {
        pool.install(|| {
            let before = crate::test_alloc::reset_peak();
            run();
            crate::test_alloc::peak().saturating_sub(before)
        })
    };
    let whole = peak_of(&|| {
        let (_, picture) = load_within(&bytes, LIMIT).unwrap();
        build_width_variants(Cow::Owned(picture), &specs, 4, 85).unwrap();
    });
    let streamed = peak_of(&|| {
        load_width_variants_within(&bytes, LIMIT, ProgressiveRows::Banded, &specs, 4, 85).unwrap();
    });
    assert!(whole >= rgba, "whole decode peaked at {whole}");
    assert!(streamed < rgba / 2, "streamed decode peaked at {streamed}");
}

/// The JPEGs listed, colon separated, in `SCRYER_ARTWORK_CORPUS` give the
/// same variants streamed as decoded whole, at the title path's widths and
/// settings for their shape.
#[tokio::test]
#[ignore = "reads a local corpus named in SCRYER_ARTWORK_CORPUS"]
async fn corpus_variants_streamed_are_the_whole_picture_variants() {
    use scryer_application::disk::Disk;
    let paths = std::env::var("SCRYER_ARTWORK_CORPUS").expect("SCRYER_ARTWORK_CORPUS");
    for path in paths.split(':').filter(|path| !path.is_empty()) {
        let bytes = Disk::process()
            .read(std::path::PathBuf::from(path))
            .await
            .unwrap();
        let (_, picture) = load_within(&bytes, LIMIT).unwrap();
        let specs = if picture.width() > picture.height() {
            width_specs(&[("w1280", 1280)])
        } else {
            width_specs(&[("w250", 250), ("w70", 70)])
        };
        drop(picture);
        assert_loaded_variants_match_the_whole_picture(path, &bytes, LIMIT, &specs);
        println!("same variants: {path}");
    }
}
