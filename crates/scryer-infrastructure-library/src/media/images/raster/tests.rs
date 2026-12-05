use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};
use scryer_application::RefusalFact;

use super::jpeg::decode_jpeg;
use super::orient::orient;
use super::png::{decode_png, encode_png};
use super::sniff::{ImageFormat, sniff};
use super::{AppError, Rgba8, Rgba8View, expand_to_rgba};
use crate::error_reasons::{
    MEDIA_IMAGE_DECODE_FAILED, MEDIA_IMAGE_DIMENSIONS_EMPTY, MEDIA_IMAGE_DIMENSIONS_TOO_LARGE,
};

/// A deterministic picture whose every pixel differs, alpha included.
fn pattern(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([
            (x * 37 + y * 11) as u8,
            (x * 5 + y * 71) as u8,
            (x * y + 3) as u8,
            (200 + x + y) as u8,
        ])
    })
}

fn jpeg_of(image: &DynamicImage) -> Vec<u8> {
    let mut out = Vec::new();
    image
        .write_to(
            &mut std::io::Cursor::new(&mut out),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    out
}

fn png_of(data: &[u8], width: u32, height: u32, color: ExtendedColorType) -> Vec<u8> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(data, width, height, color)
        .unwrap();
    out
}

fn assert_oversized(error: AppError, max_pixels: u64, pixels: u64) {
    assert_eq!(
        error.validation_reason(),
        Some(MEDIA_IMAGE_DIMENSIONS_TOO_LARGE)
    );
    assert_eq!(
        error.refusal_facts(),
        [
            RefusalFact::new("maxPixels", max_pixels.to_string()),
            RefusalFact::new("pixels", pixels.to_string()),
        ]
    );
}

#[test]
fn buffers_refuse_empty_and_oversized_pictures_before_allocating() {
    assert_eq!(
        Rgba8::new(0, 5, 100).unwrap_err().validation_reason(),
        Some(MEDIA_IMAGE_DIMENSIONS_EMPTY)
    );
    assert_oversized(Rgba8::new(11, 10, 109).unwrap_err(), 109, 110);
    assert_oversized(
        Rgba8::new(u32::MAX, u32::MAX, u64::MAX).unwrap_err(),
        u64::MAX,
        u64::from(u32::MAX) * u64::from(u32::MAX),
    );
    let picture = Rgba8::new(11, 10, 110).unwrap();
    assert_eq!(picture.as_bytes(), &[0; 440][..]);
    assert_eq!(picture.into_vec().len(), 440);
    assert!(Rgba8::from_vec(2, 2, vec![0; 15]).is_none());
    assert!(Rgba8::from_vec(0, 2, Vec::new()).is_none());
    assert!(Rgba8View::new(2, 2, &[0; 17]).is_none());
}

#[test]
fn a_cropped_view_reads_its_rectangle_and_copies_packed() {
    let source = pattern(5, 4);
    let picture = Rgba8::from_vec(5, 4, source.as_raw().clone()).unwrap();
    let view = picture.view();
    assert_eq!(view.as_packed(), Some(source.as_raw().as_slice()));
    assert!(view.crop(4, 0, 2, 1).is_none());
    assert!(view.crop(0, 0, 0, 1).is_none());
    assert!(view.crop(u32::MAX, 0, 1, 1).is_none());

    let crop = view.crop(1, 1, 3, 3).unwrap();
    assert!(crop.as_packed().is_none());
    let expected = image::imageops::crop_imm(&source, 1, 1, 3, 3).to_image();
    assert_eq!(crop.to_owned().as_bytes(), expected.as_raw().as_slice());
    assert_eq!(crop.rows().count(), 3);
    assert_eq!(crop.row(2), &expected.as_raw()[24..36]);
}

#[test]
fn jpeg_decodes_to_the_same_pixels_as_image() {
    let rgb = DynamicImage::ImageRgba8(pattern(33, 17)).to_rgb8();
    for source in [
        DynamicImage::ImageRgb8(rgb.clone()),
        DynamicImage::ImageLuma8(DynamicImage::ImageRgb8(rgb).to_luma8()),
    ] {
        let bytes = jpeg_of(&source);
        let ours = decode_jpeg(&bytes, 10_000).unwrap();
        let theirs = image::load_from_memory(&bytes).unwrap().into_rgba8();
        assert_eq!((ours.width(), ours.height()), (33, 17));
        assert_eq!(ours.as_bytes(), theirs.as_raw().as_slice());
    }
}

#[test]
fn jpeg_past_the_pixel_limit_is_refused_on_its_header() {
    let bytes = jpeg_of(&DynamicImage::ImageRgba8(pattern(40, 30)).to_rgb8().into());
    assert_oversized(decode_jpeg(&bytes, 1_199).unwrap_err(), 1_199, 1_200);
    // Exactly the limit decodes.
    assert!(decode_jpeg(&bytes, 1_200).is_ok());
    // A frame header claiming 20,000 x 20,000 is refused, never allocated.
    let mut claiming = bytes.clone();
    let sof = claiming.windows(2).position(|m| m == [0xFF, 0xC0]).unwrap();
    claiming[sof + 5..sof + 9].copy_from_slice(&[0x4E, 0x20, 0x4E, 0x20]);
    assert_oversized(
        decode_jpeg(&claiming, 100_000_000).unwrap_err(),
        100_000_000,
        400_000_000,
    );
    // Cut inside the frame header. Short scan data still decodes, as it
    // does through `image`.
    for broken in [&bytes[..sof + 6], &b"\xFF\xD8\xFF\xE0"[..], b""] {
        assert_eq!(
            decode_jpeg(broken, 100_000_000)
                .unwrap_err()
                .validation_reason(),
            Some(MEDIA_IMAGE_DECODE_FAILED)
        );
    }
}

#[test]
fn png_decodes_every_colour_type_to_rgba8() {
    let rgba = pattern(9, 7);
    let theirs = |bytes: &[u8]| image::load_from_memory(bytes).unwrap().into_rgba8();
    let image = DynamicImage::ImageRgba8(rgba.clone());
    let cases = [
        png_of(rgba.as_raw(), 9, 7, ExtendedColorType::Rgba8),
        png_of(image.to_rgb8().as_raw(), 9, 7, ExtendedColorType::Rgb8),
        png_of(image.to_luma8().as_raw(), 9, 7, ExtendedColorType::L8),
        png_of(
            image.to_luma_alpha8().as_raw(),
            9,
            7,
            ExtendedColorType::La8,
        ),
    ];
    for bytes in cases {
        let ours = decode_png(&bytes, 63).unwrap();
        assert_eq!(ours.as_bytes(), theirs(&bytes).as_raw().as_slice());
    }

    // 16-bit samples keep their high byte.
    let wide: Vec<u8> = rgba
        .as_raw()
        .iter()
        .flat_map(|&v| (u16::from(v) << 8 | 0x7F).to_ne_bytes())
        .collect();
    let bytes = png_of(&wide, 9, 7, ExtendedColorType::Rgba16);
    assert_eq!(decode_png(&bytes, 63).unwrap().as_bytes(), rgba.as_raw());

    // A palette with a transparent entry.
    let mut bytes = Vec::new();
    let mut encoder = ::png::Encoder::new(&mut bytes, 3, 1);
    encoder.set_color(::png::ColorType::Indexed);
    encoder.set_palette(vec![10, 20, 30, 40, 50, 60]);
    encoder.set_trns(vec![0]);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[0, 1, 0]).unwrap();
    writer.finish().unwrap();
    assert_eq!(
        decode_png(&bytes, 3).unwrap().as_bytes(),
        [10, 20, 30, 0, 40, 50, 60, 255, 10, 20, 30, 0]
    );
}

#[test]
fn png_past_the_pixel_limit_is_refused_and_broken_png_fails() {
    let bytes = png_of(pattern(40, 30).as_raw(), 40, 30, ExtendedColorType::Rgba8);
    assert_oversized(decode_png(&bytes, 1_199).unwrap_err(), 1_199, 1_200);
    let mut claiming = bytes.clone();
    claiming[16..24].copy_from_slice(&[0, 0, 0x4E, 0x20, 0, 0, 0x4E, 0x20]);
    // The IHDR checksum no longer matches, so the size is never trusted.
    assert_eq!(
        decode_png(&claiming, 100_000_000)
            .unwrap_err()
            .validation_reason(),
        Some(MEDIA_IMAGE_DECODE_FAILED)
    );
    assert_eq!(
        decode_png(&bytes[..bytes.len() - 20], 100_000_000)
            .unwrap_err()
            .validation_reason(),
        Some(MEDIA_IMAGE_DECODE_FAILED)
    );
}

#[test]
fn png_encoding_round_trips_packed_and_cropped_views() {
    let source = Rgba8::from_vec(6, 5, pattern(6, 5).into_raw()).unwrap();
    let encoded = encode_png(source.view()).unwrap();
    assert_eq!(decode_png(&encoded, 30).unwrap(), source);
    let crop = source.view().crop(2, 1, 3, 4).unwrap();
    let encoded = encode_png(crop).unwrap();
    assert_eq!(decode_png(&encoded, 12).unwrap(), crop.to_owned());
}

#[test]
fn orientation_matches_image_for_every_exif_value() {
    let source = pattern(5, 3);
    let expected = |orientation| {
        let image = DynamicImage::ImageRgba8(source.clone());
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
        .into_rgba8()
    };
    for orientation in 0..=9 {
        let ours = orient(
            Rgba8::from_vec(5, 3, source.as_raw().clone()).unwrap(),
            orientation,
        );
        let theirs = expected(orientation);
        assert_eq!(
            (ours.width(), ours.height()),
            theirs.dimensions(),
            "{orientation}"
        );
        assert_eq!(ours.as_bytes(), theirs.as_raw().as_slice(), "{orientation}");
    }
}

#[test]
fn sniff_names_the_format() {
    let rgba = pattern(21, 13);
    let png = png_of(rgba.as_raw(), 21, 13, ExtendedColorType::Rgba8);
    let jpeg = jpeg_of(&DynamicImage::ImageRgba8(rgba.clone()).to_rgb8().into());
    let mut webp = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
        .write_image(rgba.as_raw(), 21, 13, ExtendedColorType::Rgba8)
        .unwrap();
    for (bytes, format) in [
        (&png, ImageFormat::Png),
        (&jpeg, ImageFormat::Jpeg),
        (&webp, ImageFormat::Webp),
    ] {
        assert_eq!(sniff(bytes), Some(format));
    }
    assert_eq!(
        sniff(b"\0\0\0\x1cftypavif\0\0\0\0avifmif1miaf"),
        Some(ImageFormat::Avif)
    );
    assert_eq!(
        sniff(b"\0\0\0\x1cftypmif1\0\0\0\0mif1avis"),
        Some(ImageFormat::Avif)
    );
    assert_eq!(sniff(b"\0\0\0\x14ftypisom\0\0\0\0mp41"), None);
    assert_eq!(sniff(b"GIF89a"), None);
    assert_eq!(sniff(&png[..7]), None);
}

#[test]
fn expansion_spreads_each_channel_count_in_place() {
    let mut grey = [7, 9, 0, 0, 0, 0, 0, 0];
    expand_to_rgba(&mut grey, 1);
    assert_eq!(grey, [7, 7, 7, 255, 9, 9, 9, 255]);
    let mut grey_alpha = [7, 1, 9, 2, 0, 0, 0, 0];
    expand_to_rgba(&mut grey_alpha, 2);
    assert_eq!(grey_alpha, [7, 7, 7, 1, 9, 9, 9, 2]);
    let mut rgb = [1, 2, 3, 4, 5, 6, 0, 0];
    expand_to_rgba(&mut rgb, 3);
    assert_eq!(rgb, [1, 2, 3, 255, 4, 5, 6, 255]);
}

/// An RGB PNG whose `tRNS` chunk makes one colour transparent.
fn png_with_transparent_colour(rgb: &[u8], width: u32, height: u32, key: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_trns(key.iter().flat_map(|c| [0, *c]).collect::<Vec<u8>>());
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(rgb).unwrap();
    writer.finish().unwrap();
    out
}

#[test]
fn decoders_mark_only_pictures_whose_format_rules_out_alpha_as_opaque() {
    let rgba = pattern(9, 7);
    let image = DynamicImage::ImageRgba8(rgba.clone());
    let rgb = image.to_rgb8();
    let key = [rgb.as_raw()[0], rgb.as_raw()[1], rgb.as_raw()[2]];
    let cases = [
        (
            "jpeg",
            decode_jpeg(&jpeg_of(&image.to_rgb8().into()), 63),
            true,
        ),
        (
            "png rgb",
            decode_png(&png_of(rgb.as_raw(), 9, 7, ExtendedColorType::Rgb8), 63),
            true,
        ),
        (
            "png grey",
            decode_png(
                &png_of(image.to_luma8().as_raw(), 9, 7, ExtendedColorType::L8),
                63,
            ),
            true,
        ),
        (
            "png rgba",
            decode_png(&png_of(rgba.as_raw(), 9, 7, ExtendedColorType::Rgba8), 63),
            false,
        ),
        (
            "png rgb with tRNS",
            decode_png(&png_with_transparent_colour(rgb.as_raw(), 9, 7, key), 63),
            false,
        ),
    ];
    for (name, picture, known) in cases {
        let mut picture = picture.unwrap();
        assert_eq!(picture.opaque, known, "{name}");
        assert_eq!(picture.view().opaque, known, "{name}");
        let scanned = picture.as_bytes().chunks_exact(4).all(|p| p[3] == 255);
        assert!(
            !known || scanned,
            "{name} marked opaque with translucent pixels"
        );
        assert_eq!(picture.is_opaque(), scanned, "{name}");
        // Turned upright, the mark stays; written to, it goes.
        assert_eq!(orient(picture.clone(), 6).opaque, known, "{name}");
        assert_eq!(orient(picture.clone(), 3).opaque, known, "{name}");
        picture.as_bytes_mut()[3] = 0;
        assert!(!picture.opaque && !picture.is_opaque(), "{name}");
    }
}
