use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};

use super::jpeg::decode_jpeg;
use super::orient::orient;
use super::png::{PngCompression, decode_png, encode_png_with};
use super::{ImageError, ImageResult, Rgba8, Rgba8View, expand_to_rgba};

/// 8-bit RGBA PNG at the `png` crate's default compression, with no EXIF.
fn encode_png(picture: Rgba8View<'_>) -> ImageResult<Vec<u8>> {
    encode_png_with(picture, PngCompression::Balanced, None)
}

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

fn assert_oversized(error: ImageError, max_pixels: u64, pixels: u64) {
    let ImageError::DimensionsTooLarge {
        max_pixels: max,
        pixels: has,
        ..
    } = error
    else {
        panic!("not oversized: {error:?}");
    };
    assert_eq!((max, has), (max_pixels, pixels));
}

fn assert_decode_failed<T: std::fmt::Debug>(result: Result<T, ImageError>) {
    assert!(
        matches!(result, Err(ImageError::DecodeFailed(_))),
        "{result:?}"
    );
}

#[test]
fn buffers_refuse_empty_and_oversized_pictures_before_allocating() {
    assert_eq!(
        Rgba8::new(0, 5, 100).unwrap_err(),
        ImageError::DimensionsEmpty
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

/// `image` rounds its inverse transform and its colours otherwise than
/// libjpeg-turbo, which the decoder follows to the bit, so a level may differ
/// by two.
#[test]
fn jpeg_decodes_to_nearly_the_same_pixels_as_image() {
    let rgb = DynamicImage::ImageRgba8(pattern(33, 17)).to_rgb8();
    for source in [
        DynamicImage::ImageRgb8(rgb.clone()),
        DynamicImage::ImageLuma8(DynamicImage::ImageRgb8(rgb).to_luma8()),
    ] {
        let bytes = jpeg_of(&source);
        let ours = decode_jpeg(&bytes, 10_000).unwrap();
        let theirs = image::load_from_memory(&bytes).unwrap().into_rgba8();
        assert_eq!((ours.width(), ours.height()), (33, 17));
        assert_eq!(ours.as_bytes().len(), theirs.as_raw().len());
        let most = ours
            .as_bytes()
            .iter()
            .zip(theirs.as_raw())
            .map(|(ours, theirs)| ours.abs_diff(*theirs))
            .max();
        assert!(most <= Some(2), "a level differs by {most:?}");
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
    // Cut inside the frame header, or before it: the data runs out.
    for broken in [&bytes[..sof + 6], &b"\xFF\xD8\xFF\xE0"[..], b""] {
        assert_eq!(
            decode_jpeg(broken, 100_000_000).err(),
            Some(ImageError::JpegTruncated)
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
    assert_decode_failed(decode_png(&claiming, 100_000_000));
    assert_decode_failed(decode_png(&bytes[..bytes.len() - 20], 100_000_000));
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
fn png_encoding_matches_image_at_each_compression_with_and_without_exif() {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let source = pattern(53, 37);
    let exif = b"II*\0\x08\0\0\0\0\0\0\0\0\0".as_slice();
    for (ours, theirs) in [
        (PngCompression::Fast, CompressionType::Fast),
        (PngCompression::Balanced, CompressionType::Default),
        (PngCompression::High, CompressionType::Best),
    ] {
        for exif in [None, Some(exif)] {
            let mut expected = Vec::new();
            let mut encoder =
                PngEncoder::new_with_quality(&mut expected, theirs, FilterType::Adaptive);
            if let Some(exif) = exif {
                encoder.set_exif_metadata(exif.to_vec()).unwrap();
            }
            encoder
                .write_image(source.as_raw(), 53, 37, ExtendedColorType::Rgba8)
                .unwrap();
            let view = Rgba8View::new(53, 37, source.as_raw()).unwrap();
            let encoded = encode_png_with(view, ours, exif).unwrap();
            assert_eq!(encoded, expected, "{ours:?} with EXIF {}", exif.is_some());
        }
    }
    let view = Rgba8View::new(53, 37, source.as_raw()).unwrap();
    assert_eq!(
        encode_png(view).unwrap(),
        encode_png_with(view, PngCompression::Balanced, None).unwrap()
    );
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
        let scanned = picture
            .as_bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[3] == 255);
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

/// Rows handed over upright, for RGBA and RGB pixels and on pictures wider
/// and narrower than one block of gathered rows, are the rows of the
/// oriented copy.
#[test]
fn upright_rows_match_the_oriented_copy_for_every_exif_value() {
    use super::orient::for_each_upright_row;
    for (w, h) in [(5, 3), (37, 20), (16, 1), (1, 9)] {
        let source = pattern(w, h);
        for orientation in 0..=9 {
            let want = orient(
                Rgba8::from_vec(w, h, source.as_raw().clone()).unwrap(),
                orientation,
            );
            for bytes in [4, 3] {
                let packed: Vec<u8> = source
                    .as_raw()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|p| p[..bytes].to_vec())
                    .collect();
                let mut got = Vec::new();
                let mut rows = 0;
                for_each_upright_row::<()>(
                    &packed,
                    (w as usize, h as usize),
                    bytes,
                    orientation,
                    |row| {
                        assert_eq!(row.len(), want.width() as usize * bytes);
                        got.extend_from_slice(row);
                        rows += 1;
                        Ok(())
                    },
                )
                .unwrap();
                assert_eq!(rows, want.height() as usize);
                let want: Vec<u8> = want
                    .as_bytes()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|p| p[..bytes].to_vec())
                    .collect();
                assert_eq!(got, want, "{w}x{h} orientation {orientation} bytes {bytes}");
            }
        }
    }
}

/// The RGB decode is the RGBA decode without its alpha byte, colour and
/// grey alike, and refuses on the same pixel limit.
#[test]
fn jpeg_rgb_decode_is_the_rgba_decode_without_alpha() {
    use super::jpeg::decode_jpeg_rgb;
    let colour = DynamicImage::ImageRgba8(pattern(43, 29));
    for bytes in [
        jpeg_of(&DynamicImage::ImageRgb8(colour.to_rgb8())),
        jpeg_of(&DynamicImage::ImageLuma8(colour.to_luma8())),
    ] {
        let rgba = decode_jpeg(&bytes, 10_000).unwrap();
        let (w, h, rgb) = decode_jpeg_rgb(&bytes, 10_000).unwrap();
        assert_eq!((w, h), (43, 29));
        let stripped: Vec<u8> = rgba
            .as_bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        assert_eq!(rgb, stripped);
        assert_oversized(decode_jpeg_rgb(&bytes, 100).unwrap_err(), 100, 43 * 29);
    }
}

/// A proxy downscale, its rows pushed upright as RGB straight from the
/// decoder, is the crate's resize of the upright picture byte for byte,
/// for every orientation; a width the picture does not exceed returns the
/// upright picture itself.
#[test]
fn proxy_downscale_is_the_resize_of_the_upright_picture() {
    use super::artwork::{resize, scaled_height};
    use super::proxy::upright_jpeg;
    let base = jpeg_of(&DynamicImage::ImageRgb8(
        DynamicImage::ImageRgba8(pattern(61, 37)).to_rgb8(),
    ));
    for orientation in 1..=8 {
        let bytes = with_orientation(&base, orientation);
        let upright = orient(decode_jpeg(&bytes, u64::MAX).unwrap(), orientation);
        assert_eq!(
            upright_jpeg(&bytes, 1280, crate::jpeg::ProgressiveRows::Banded).unwrap(),
            upright,
            "{orientation}"
        );
        for width in [1, 20, upright.width() - 1] {
            let height = scaled_height(upright.width(), upright.height(), width);
            let want = resize(upright.view(), width, height).unwrap();
            let got = upright_jpeg(&bytes, width, crate::jpeg::ProgressiveRows::Banded).unwrap();
            assert_eq!(got, want, "orientation {orientation} width {width}");
            assert!(got.is_opaque());
        }
    }
}

/// Artwork resizes filter an opaque picture as it is and any other
/// premultiplied, from whole and cropped views, and a picture resized to its
/// own size keeps its pixels when it is opaque.
#[test]
fn artwork_resizes_go_by_the_alpha_of_the_view() {
    use super::artwork::resize_many;
    use image_resize_turbo::{ImageView, PixelLayout, ResizeOptions};
    let translucent = Rgba8::from_vec(97, 61, pattern(97, 61).into_raw()).unwrap();
    let mut opaque = translucent.clone();
    for pixel in opaque.as_bytes_mut().as_chunks_mut::<4>().0 {
        pixel[3] = 255;
    }
    let sizes = [(48, 30), (13, 9), (97, 61), (1, 1), (150, 90)];
    for (picture, is_opaque) in [(&opaque, true), (&translucent, false)] {
        for view in [picture.view(), picture.view().crop(10, 5, 40, 30).unwrap()] {
            let (width, height) = (view.width(), view.height());
            let packed = view.to_owned();
            let source =
                ImageView::new(PixelLayout::Rgba, packed.as_bytes(), width, height).unwrap();
            let want = image_resize_turbo::resize_many(source, &sizes, &ResizeOptions::new());
            let got = resize_many(view, &sizes).unwrap();
            assert_eq!(got, super::pictures(want).unwrap(), "{is_opaque}");
            assert!(got.iter().all(|made| made.is_opaque() == is_opaque));
            if is_opaque {
                assert_eq!(resize_many(view, &[(width, height)]).unwrap(), [packed]);
            }
        }
    }
    assert_eq!(
        resize_many(opaque.view(), &[(0, 4)]),
        Err(ImageError::TargetEmpty)
    );
}

/// A size too small for its picture, and one that takes too much memory, are
/// refused as that.
#[test]
fn a_resize_past_what_it_may_do_is_refused() {
    use super::artwork::resize;
    use super::jpeg::{ProgressiveRows, resize_jpeg_rows};
    let line = Rgba8::from_vec(8193, 1, vec![255; 8193 * 4]).unwrap();
    for (width, height, allowed) in [(3, 1, true), (2, 1, false), (40_000, 40_000, false)] {
        let made = resize(line.view(), width, height);
        assert_eq!(made.is_ok(), allowed, "{width}x{height}");
        if !allowed {
            assert!(
                matches!(made, Err(ImageError::ResizeRefused(_))),
                "{made:?}"
            );
        }
    }
    // A small source is given less than the largest.
    let jpeg = jpeg_of(&DynamicImage::new_rgb8(16, 16));
    let sized = |max_pixels, side| {
        let rows = ProgressiveRows::Banded;
        resize_jpeg_rows(&jpeg, max_pixels, rows, 1, &[(side, side)])
    };
    assert!(sized(256, 4000).is_ok());
    assert!(matches!(
        sized(256, 4200),
        Err(ImageError::ResizeRefused(_))
    ));
    assert!(sized(u64::MAX, 4200).is_ok());
}

/// What an encoder refuses a row for comes back through the resize as it was.
#[test]
fn an_encoder_that_refuses_a_row_stops_the_resize_with_its_own_error() {
    use super::codec::avif::{AvifEncodeError, AvifRows};
    use super::jpeg::{ProgressiveRows, resize_jpeg_rows_into};
    let jpeg = jpeg_of(&DynamicImage::new_rgb8(32, 24));
    let mut encoder = AvifRows::new(16, 12, 0, 85, || 1);
    let targets = vec![encoder.target()];
    assert_eq!(
        resize_jpeg_rows_into(&jpeg, u64::MAX, ProgressiveRows::Banded, 1, targets),
        Err(ImageError::Avif(AvifEncodeError::Speed(0)))
    );
}

/// Fully transparent pixels add no colour to the result, whatever colour
/// they carry: opaque blue next to transparent pixels of every colour
/// stays pure blue, and a wholly transparent picture resizes to
/// transparent black.
#[test]
fn transparent_pixels_contribute_no_colour() {
    use super::artwork::resize;
    let mut bytes = Vec::with_capacity(40 * 30 * 4);
    for y in 0..30u32 {
        for x in 0..40u32 {
            if (x + y / 3) % 2 == 0 {
                let seed = x * 7 + y * 13;
                bytes.extend_from_slice(&[(seed * 37) as u8, (seed * 59) as u8, 255, 0]);
            } else {
                bytes.extend_from_slice(&[0, 0, 255, 255]);
            }
        }
    }
    let split = Rgba8::from_vec(40, 30, bytes).unwrap();
    for (width, height) in [(20, 15), (17, 11), (5, 3), (1, 1), (40, 30)] {
        let resized = resize(split.view(), width, height).unwrap();
        let mut coloured = 0;
        for pixel in resized.as_bytes().as_chunks::<4>().0.iter() {
            if pixel[3] == 0 {
                assert_eq!(*pixel, [0, 0, 0, 0], "{width}x{height}");
            } else {
                assert_eq!(&pixel[..3], &[0, 0, 255], "{width}x{height}: {pixel:?}");
                coloured += 1;
            }
        }
        assert!(coloured > 0, "{width}x{height}");
    }

    let clear = Rgba8::from_vec(9, 7, [200, 100, 50, 0].repeat(9 * 7)).unwrap();
    for (width, height) in [(3, 2), (4, 3), (9, 7)] {
        let resized = resize(clear.view(), width, height).unwrap();
        assert!(
            resized
                .as_bytes()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| *pixel == [0, 0, 0, 0]),
            "{width}x{height}"
        );
    }
}
