//! The `Rgba8` artwork pipeline against the `image` one in `processor`, over
//! the same synthetic inputs: refusals, decoded pixels, resizes and AVIF
//! variants.

use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};
use scryer_application::{AppError, TitleImageKind, TitleImageVariantSpec};

use super::pixels::{build_width_variants, load};
use super::sniff::ImageFormat;
use crate::error_reasons::{
    MEDIA_IMAGE_DECODE_FAILED, MEDIA_IMAGE_DIMENSIONS_TOO_LARGE,
    MEDIA_IMAGE_FORMAT_DETECTION_FAILED, MEDIA_IMAGE_FORMAT_UNSUPPORTED,
};
use crate::media::images::processor::{self, HttpTitleImageProcessor};
use scryer_image_processing::Rgba8;
use scryer_image_processing::artwork::{encode_avif, resize, scaled_height};

const LIMIT: u64 = 100_000_000;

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

fn same_refusal(old: &AppError, new: &AppError) {
    assert_eq!(old.validation_reason(), new.validation_reason());
    assert_eq!(old.refusal_facts(), new.refusal_facts());
}

/// A pool whose workers carry the artwork thread names, as the processor's
/// own pool does.
fn artwork_pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|index| format!("scry-aw-{index}"))
        .build()
        .unwrap()
}

#[test]
fn decoded_pixels_match_the_image_pipeline() {
    let opaque = pattern(33, 21, false);
    let translucent = pattern(33, 21, true);
    let rgb = DynamicImage::ImageRgba8(opaque.clone()).to_rgb8();
    let luma = DynamicImage::ImageRgba8(opaque.clone()).to_luma8();
    let base_jpeg = jpeg(&DynamicImage::ImageRgb8(rgb.clone()));
    let mut inputs = vec![
        ("jpeg-rgb", base_jpeg.clone()),
        ("jpeg-grey", jpeg(&DynamicImage::ImageLuma8(luma.clone()))),
        (
            "png-rgba",
            png(translucent.as_raw(), 33, 21, ExtendedColorType::Rgba8),
        ),
        (
            "png-rgb",
            png(rgb.as_raw(), 33, 21, ExtendedColorType::Rgb8),
        ),
        (
            "png-grey",
            png(luma.as_raw(), 33, 21, ExtendedColorType::L8),
        ),
        ("png-palette", palette_png()),
    ];
    for orientation in 1..=8 {
        inputs.push(("jpeg-oriented", with_orientation(&base_jpeg, orientation)));
    }
    for (name, bytes) in inputs {
        let old = processor::decode_artwork(&bytes).unwrap();
        let (_, new) = load(&bytes, LIMIT).unwrap();
        assert_eq!((new.width(), new.height()), old.dimensions(), "{name}");
        assert_eq!(new.as_bytes(), old.as_raw().as_slice(), "{name}");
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
    let old = processor::decode_artwork(&bytes).unwrap();
    let (_, new) = load(&bytes, LIMIT).unwrap();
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
fn refusals_carry_the_same_codes_and_facts() {
    let oversized = jpeg_claiming(20_000, 20_000);
    let old = processor::decode_artwork(&oversized).unwrap_err();
    assert_eq!(
        old.validation_reason(),
        Some(MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
    );
    // The processor's limit follows the host's memory; read it back.
    let scryer_application::RefusalFactValue::Text(limit) = &old.refusal_facts()[0].value else {
        panic!("maxPixels is one value");
    };
    let limit: u64 = limit.parse().unwrap();
    same_refusal(&old, &load(&oversized, limit).unwrap_err());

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
        (good[..20].to_vec(), MEDIA_IMAGE_DECODE_FAILED),
        (b"\x89PNG\r\n\x1a\n\0\0".to_vec(), MEDIA_IMAGE_DECODE_FAILED),
    ] {
        let old = processor::decode_artwork(&bytes).unwrap_err();
        let new = load(&bytes, LIMIT).unwrap_err();
        assert_eq!(old.validation_reason(), Some(reason));
        same_refusal(&old, &new);
    }
}

/// WebP and AVIF sources decode in the codec module, not here, so this
/// pipeline refuses them as undecodable until that decoder is wired in.
#[test]
fn webp_and_avif_sources_reach_the_codec_seam() {
    let mut webp = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
        .write_image(
            pattern(4, 4, false).as_raw(),
            4,
            4,
            ExtendedColorType::Rgba8,
        )
        .unwrap();
    let avif = b"\0\0\0\x1cftypavif\0\0\0\0avifmif1miaf".to_vec();
    for bytes in [webp, avif] {
        assert_eq!(
            load(&bytes, LIMIT).unwrap_err().validation_reason(),
            Some(MEDIA_IMAGE_DECODE_FAILED)
        );
    }
}

/// The crate's resize gives the requested sizes, the same pixels from a
/// cropped view as from a packed copy of that crop, and the processor's
/// heights.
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
    for (w, h, target) in [(800, 1200, 300), (3, 7, 2), (1000, 1, 10), (5, 5, 9)] {
        assert_eq!(
            scaled_height(w, h, target),
            processor::scaled_height(w, h, target)
        );
    }
}

/// `bytes` through both pipelines: the same source facts, variant keys and
/// sizes. A full-width variant is the processor's byte for byte; a narrower
/// one is the crate's one resize, encoded at the same speed and quality.
fn check_variants(case: &str, bytes: &[u8], specs: &[TitleImageVariantSpec]) {
    let old = HttpTitleImageProcessor::new_for_tests(true)
        .process_bytes_for_tests(
            TitleImageKind::Poster,
            "https://example.com/poster",
            bytes,
            specs.to_vec(),
        )
        .unwrap();
    let (format, picture) = load(bytes, LIMIT).unwrap();
    let pool = artwork_pool(2);
    let new = pool
        .install(|| build_width_variants(&picture, specs, 4, 85))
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
                    encode_avif(resize(picture.view(), width, height).unwrap().view(), 4, 85)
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
fn variants_match_the_image_pipeline_and_the_one_resize() {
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

#[test]
fn variants_refuse_outside_the_artwork_pool_like_the_image_pipeline() {
    let picture = Rgba8::from_vec(8, 8, pattern(8, 8, false).into_raw()).unwrap();
    let specs = [TitleImageVariantSpec {
        variant_key: "w8".into(),
        width: 8,
    }];
    let new = build_width_variants(&picture, &specs, 4, 85).unwrap_err();
    let old = processor::build_width_variant(&pattern(8, 8, false), "w8", 8).unwrap_err();
    assert_eq!(new.to_string(), old.to_string());
    // A Rayon pool with other thread names is refused too.
    let other = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .unwrap();
    assert!(
        other
            .install(|| build_width_variants(&picture, &specs, 4, 85))
            .is_err()
    );
}

/// Translucent PNG artwork: a poster with fully transparent margins and a
/// soft-edged vignette, hard-edged cut-outs, and an RGBA file whose alpha is
/// all 255, checked as `check_variants` describes.
#[test]
fn translucent_variants_match_the_image_pipeline_and_the_one_resize() {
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
        if x < 12 || x >= 84 || y < 10 {
            0
        } else if y < 30 {
            ((y - 10) * 12) as u8
        } else {
            255
        }
    };
    let cut_outs = |x: u32, y: u32| if (x / 8 + y / 8) % 4 == 0 { 0 } else { 255 };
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

/// The artwork decoder reads AVIF and WebP through the image crate's
/// codecs, and their refusals reach the application with the same reason
/// codes the codecs carried when they lived here.
#[test]
fn codec_decodes_and_refusals_keep_their_reason_codes() {
    use scryer_image_processing::codec::avif_decode::{AlphaOutput, decode_avif};
    use scryer_image_processing::codec::webp::{decode_webp_into, encode_webp_lossy};

    use super::pixels::artwork_error;
    use crate::error_reasons::MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED;

    let source = pattern(40, 60, false);
    let avif = processor::artwork_pool(2)
        .unwrap()
        .install(|| processor::encode_artwork_avif(&source, None))
        .unwrap();
    let picture = decode_avif(&avif, u64::MAX).unwrap();
    let mut straight = vec![0; picture.rgba_len()];
    picture
        .write_rgba(&mut straight, AlphaOutput::Straight)
        .unwrap();
    let decoded = processor::decode_artwork(&avif).expect("decode_artwork reads AVIF");
    assert_eq!(decoded.dimensions(), (40, 60));
    assert_eq!(decoded.as_raw(), &straight);

    let refused = artwork_error(decode_avif(&avif, 40 * 60 - 1).err().unwrap());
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
        let refused = artwork_error(decode_avif(garbage, u64::MAX).err().unwrap());
        assert_eq!(refused.validation_reason(), Some(MEDIA_IMAGE_DECODE_FAILED));
    }

    let webp = encode_webp_lossy(source.as_raw(), 40, 60, 90.0, None).unwrap();
    let decoded = processor::decode_artwork(&webp).expect("decode_artwork reads WebP");
    assert_eq!(decoded.dimensions(), (40, 60));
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
