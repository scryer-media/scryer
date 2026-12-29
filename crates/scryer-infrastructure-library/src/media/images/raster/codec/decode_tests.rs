use super::avif::encode_rgba8;
use super::avif_decode::{AlphaOutput, read_avif};
use super::webp::{WebpChroma, decode_webp_into, encode_webp_lossy, webp_dimensions};
use crate::media::images::raster::ImageError;
use image::RgbaImage;

/// The poster pipeline's AVIF settings.
const SPEED: u8 = 4;
const QUALITY: u8 = 85;

/// `source` as Scryer writes artwork AVIF, on a two-thread artwork pool.
fn encode(source: &RgbaImage) -> Vec<u8> {
    rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .thread_name(|index| format!("scry-aw-{index}"))
        .build()
        .expect("artwork pool")
        .install(|| {
            encode_rgba8(
                source.as_raw(),
                source.width(),
                source.height(),
                SPEED,
                QUALITY,
                None,
            )
        })
        .expect("encode")
}

/// Smooth gradients in every channel with saturated corners, so a wrong
/// matrix, range or channel order shows as a large error.
fn gradient(width: u32, height: u32, alpha: impl Fn(u32, u32) -> u8) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        let red = (x * 255 / (width - 1)) as u8;
        let green = (y * 255 / (height - 1)) as u8;
        let blue = (((x + y) * 255) / (width + height - 2)) as u8;
        image::Rgba([red, 255 - green, blue, alpha(x, y)])
    })
}

/// Mean absolute difference per channel, in 8-bit levels.
fn mean_error(expected: &[u8], actual: &[u8]) -> [f64; 4] {
    assert_eq!(expected.len(), actual.len());
    let mut sums = [0u64; 4];
    for (a, b) in expected
        .as_chunks::<4>()
        .0
        .iter()
        .zip(actual.as_chunks::<4>().0.iter())
    {
        for channel in 0..4 {
            sums[channel] += u64::from(a[channel].abs_diff(b[channel]));
        }
    }
    let pixels = (expected.len() / 4) as f64;
    sums.map(|sum| sum as f64 / pixels)
}

fn decode_straight(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let picture = read_avif(bytes, u64::MAX).expect("AVIF decodes");
    let mut out = vec![0; picture.rgba_len()];
    picture
        .write_rgba(&mut out, AlphaOutput::Straight)
        .expect("conversion");
    (picture.width(), picture.height(), out)
}

#[test]
fn our_avif_decodes_back_to_its_pixels() {
    let source = gradient(120, 180, |_, _| 255);
    let bytes = encode(&source);
    let picture = read_avif(&bytes, u64::MAX).expect("AVIF decodes");
    assert_eq!((picture.width(), picture.height()), (120, 180));
    assert!(!picture.has_alpha(), "an opaque poster has no alpha plane");

    // Opaque: both alpha modes write the same bytes, all alpha 255.
    let mut straight = vec![0; picture.rgba_len()];
    picture
        .write_rgba(&mut straight, AlphaOutput::Straight)
        .unwrap();
    let mut premultiplied = vec![7; picture.rgba_len()];
    picture
        .write_rgba(&mut premultiplied, AlphaOutput::Premultiplied)
        .unwrap();
    assert_eq!(straight, premultiplied);
    let error = mean_error(source.as_raw(), &straight);
    assert!(error[..3].iter().all(|e| *e < 2.5), "{error:?}");
    assert_eq!(error[3], 0.0);
}

#[test]
fn avif_alpha_plane_comes_back_straight_or_premultiplied() {
    let source = gradient(64, 96, |x, y| ((x * 4 + y) % 256) as u8);
    let bytes = encode(&source);
    let picture = read_avif(&bytes, u64::MAX).expect("AVIF decodes");
    assert!(picture.has_alpha());
    let (_, _, straight) = decode_straight(&bytes);
    let error = mean_error(source.as_raw(), &straight);
    assert!(error[3] < 2.0, "alpha {error:?}");
    // Colour under nearly transparent pixels is free to drift; compare
    // where alpha is solid.
    let solid: Vec<(usize, usize)> = source
        .as_raw()
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, pixel)| pixel[3] > 200)
        .map(|(index, _)| (index, index * 4))
        .collect();
    let colour_error = solid
        .iter()
        .map(|&(_, at)| {
            (0..3)
                .map(|c| u64::from(source.as_raw()[at + c].abs_diff(straight[at + c])))
                .sum::<u64>()
        })
        .sum::<u64>() as f64
        / (solid.len() * 3) as f64;
    assert!(colour_error < 3.0, "{colour_error}");

    let mut premultiplied = vec![0; picture.rgba_len()];
    picture
        .write_rgba(&mut premultiplied, AlphaOutput::Premultiplied)
        .unwrap();
    for (s, p) in straight
        .as_chunks::<4>()
        .0
        .iter()
        .zip(premultiplied.as_chunks::<4>().0.iter())
    {
        assert_eq!(s[3], p[3]);
        for c in 0..3 {
            let expected = (u32::from(s[c]) * u32::from(s[3]) + 127) / 255;
            assert_eq!(u32::from(p[c]), expected);
        }
    }
}

/// `rgb` as 10-bit Y'CbCr with the given luma weights and range.
fn to_ycbcr_10(rgb: [u8; 3], kr: f64, kb: f64, full: bool) -> [u16; 3] {
    let [r, g, b] = rgb.map(|v| f64::from(v) / 255.0);
    let kg = 1.0 - kr - kb;
    let y = kr * r + kg * g + kb * b;
    let cb = (b - y) / (2.0 * (1.0 - kb));
    let cr = (r - y) / (2.0 * (1.0 - kr));
    let (y, chroma_scale) = if full {
        (y * 1023.0, 1023.0)
    } else {
        (16.0 * 4.0 + y * 219.0 * 4.0, 224.0 * 4.0)
    };
    let c = |v: f64| v * chroma_scale + 512.0;
    [y, c(cb), c(cr)].map(|v| v.round().clamp(0.0, 1023.0) as u16)
}

/// `pixels` in 10 bits, each the three planes' samples, as an opaque 4:4:4
/// AVIF whose container and AV1 header both name `matrix` and the range.
fn ten_bit_avif(
    (width, height): (u32, u32),
    pixels: impl Iterator<Item = [u16; 3]>,
    matrix: u16,
    full: bool,
) -> Vec<u8> {
    use avif_turbo::{Cicp, EncodeOptions, InputPlane, Layout, PlanarImage, Samples};
    let mut samples: [Vec<u16>; 3] = Default::default();
    for pixel in pixels {
        for (plane, sample) in samples.iter_mut().zip(pixel) {
            plane.push(sample);
        }
    }
    let planes = samples
        .each_ref()
        .map(|plane| InputPlane::new(Samples::U16(plane), width as usize));
    let cicp = Cicp::new(1, 13, matrix, full);
    let image = PlanarImage::new(width, height, Layout::I444, 10, cicp, &planes);
    avif_turbo::encode_planes(&image, &EncodeOptions::new(8, 98)).expect("encodes")
}

#[test]
fn ten_bit_avifs_decode_with_their_matrix_and_range() {
    let source = gradient(96, 64, |_, _| 255);
    // BT.709, BT.601 and BT.2020 with non-constant luminance.
    for (matrix, kr, kb, full) in [
        (1, 0.2126, 0.0722, false),
        (6, 0.299, 0.114, true),
        (9, 0.2627, 0.0593, true),
    ] {
        let pixels = source
            .pixels()
            .map(|pixel| to_ycbcr_10([pixel[0], pixel[1], pixel[2]], kr, kb, full));
        let file = ten_bit_avif((96, 64), pixels, matrix, full);
        let (width, height, decoded) = decode_straight(&file);
        assert_eq!((width, height), (96, 64));
        let error = mean_error(source.as_raw(), &decoded);
        assert!(
            error[..3].iter().all(|e| *e < 2.0),
            "matrix {matrix}, full range {full}: {error:?}"
        );
    }
}

#[test]
fn identity_matrix_avif_decodes_gbr_planes() {
    let source = gradient(64, 64, |_, _| 255);
    // AV1's identity matrix stores G, B, R in the Y, U, V planes.
    let pixels = source
        .pixels()
        .map(|pixel| [pixel[1], pixel[2], pixel[0]].map(|v| (u32::from(v) * 1023 / 255) as u16));
    let file = ten_bit_avif((64, 64), pixels, 0, true);
    let (_, _, decoded) = decode_straight(&file);
    let error = mean_error(source.as_raw(), &decoded);
    assert!(error[..3].iter().all(|e| *e < 2.0), "{error:?}");
}

#[test]
fn avif_past_the_pixel_limit_is_refused_before_decoding() {
    let source = gradient(40, 60, |_, _| 255);
    let bytes = encode(&source);
    let refused = read_avif(&bytes, 40 * 60 - 1)
        .err()
        .expect("over the limit");
    assert_eq!(
        refused,
        ImageError::DimensionsTooLarge {
            width: 40,
            height: 60,
            max_pixels: 40 * 60 - 1,
            pixels: 40 * 60,
        }
    );
    assert!(read_avif(&bytes, 40 * 60).is_ok());

    // No bytes, cuts through the box headers, and a cut through the picture
    // data.
    for garbage in [
        &b""[..],
        &b"not an image"[..],
        &bytes[..10],
        &bytes[..100],
        &bytes[..bytes.len() - 8],
    ] {
        // The headers refuse the first ones, the decode the last.
        let refused = read_avif(garbage, u64::MAX)
            .and_then(|picture| {
                let mut out = vec![0; picture.rgba_len()];
                picture.write_rgba(&mut out, AlphaOutput::Straight)
            })
            .expect_err("garbage refused");
        assert!(
            matches!(refused, ImageError::DecodeFailed(_)),
            "{refused:?}"
        );
    }
}

/// The message of a refused AVIF has the cause that the decoder gives beside
/// the kind of its refusal, when it gives one.
#[test]
fn a_refused_avif_says_what_is_wrong_with_it() {
    let mut no_primary = encode(&gradient(40, 60, |_, _| 255));
    let at = no_primary.windows(4).position(|kind| kind == b"pitm");
    no_primary[at.expect("box")..][..4].copy_from_slice(b"skip");
    for (refused, message) in [
        (&no_primary[..], "malformed AVIF: no 'pitm' box"),
        (b"not an image", "not an AVIF file"),
    ] {
        assert_eq!(
            read_avif(refused, u64::MAX).err(),
            Some(ImageError::DecodeFailed(message.to_string()))
        );
    }
}

/// A matrix that no sum over one pixel's samples undoes is refused as an
/// undecodable file: BT.2020 constant luminance and ICtCp.
#[test]
fn an_avif_with_a_matrix_the_decoder_cannot_undo_is_refused() {
    use avif_turbo::{Cicp, EncodeOptions, InputPlane, Layout, PlanarImage, Samples};
    let samples = [128_u8; 16 * 16];
    let planes = [InputPlane::new(Samples::U8(&samples), 16); 3];
    for (matrix, decodes) in [(9, true), (10, false), (14, false)] {
        let cicp = Cicp::new(9, 16, matrix, true);
        let image = PlanarImage::new(16, 16, Layout::I444, 8, cicp, &planes);
        let file = avif_turbo::encode_planes(&image, &EncodeOptions::new(10, 60)).expect("encodes");
        match read_avif(&file, u64::MAX) {
            Ok(_) => assert!(decodes, "matrix {matrix}"),
            Err(error) => assert!(
                !decodes && matches!(error, ImageError::DecodeFailed(_)),
                "matrix {matrix}: {error:?}"
            ),
        }
    }
}

/// `avif`, an opaque file with an Exif item as this crate's encoder writes
/// it, with a property that turns it: `irot` and the quarter turns anticlockwise,
/// or `imir` and the axis it is mirrored in.
fn with_container_turn(avif: &[u8], kind: &[u8; 4], value: u8) -> Vec<u8> {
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
    let turn = [&9u32.to_be_bytes()[..], kind, &[value]].concat();
    out.splice(ipma..ipma, turn);
    out
}

/// The container's rotation is applied to the size and the pixels, and
/// reported, so that nothing applies it again; an EXIF orientation is
/// neither applied nor reported.
#[test]
fn an_avif_turned_by_its_container_says_so() {
    let source = gradient(40, 60, |_, _| 255);
    let mut tiff = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    tiff.extend_from_slice(&[8, 0, 0, 0, 0, 0, 0, 0]);
    let stored = encode_rgba8(source.as_raw(), 40, 60, 10, 85, Some(&tiff)).expect("encodes");
    let pixels = |file: &[u8], turned: bool| {
        let picture = read_avif(file, u64::MAX).expect("decodes");
        assert_eq!(picture.is_turned(), turned);
        let mut rgba = vec![0; picture.rgba_len()];
        picture
            .write_rgba(&mut rgba, AlphaOutput::Straight)
            .expect("converts");
        RgbaImage::from_raw(picture.width(), picture.height(), rgba).expect("size")
    };
    let upright = image::imageops::rotate270(&pixels(&stored, false));
    assert_eq!(upright.dimensions(), (60, 40));
    assert!(pixels(&with_container_turn(&stored, b"irot", 1), true) == upright);
}

/// `source` as an AVIF with an alpha plane, whatever its alphas are; the
/// crate's own encoder leaves out one that is all 255.
fn with_alpha_plane(source: &RgbaImage) -> Vec<u8> {
    use avif_turbo::{Cicp, EncodeOptions, InputPlane, Layout, PlanarImage, Samples};
    let (width, height) = source.dimensions();
    let plane = |channel: usize| -> Vec<u8> { source.pixels().map(|p| p[channel]).collect() };
    let planes = [1, 2, 0, 3].map(plane);
    let [g, b, r, alpha] = planes
        .each_ref()
        .map(|plane| InputPlane::new(Samples::U8(plane), width as usize));
    let colour = [g, b, r];
    // The identity matrix stores green, blue and red.
    let cicp = Cicp::new(1, 13, 0, true);
    let image = PlanarImage::new(width, height, Layout::I444, 8, cicp, &colour).with_alpha(alpha);
    avif_turbo::encode_planes(&image, &EncodeOptions::new(10, 85)).expect("encodes")
}

/// An AVIF resized by its rows is the picture decoded whole, turned upright
/// and then resized, byte for byte: with and without alpha, with an alpha
/// plane that turns out opaque, in every EXIF orientation, and turned or
/// mirrored by its container.
#[test]
fn an_avif_resized_by_its_rows_is_the_whole_picture_resized() {
    use super::avif_decode::{resize_avif_rows, resize_avif_rows_into};
    use crate::media::images::raster::{artwork::resize_many, orient};
    use image_resize_turbo::{RowSink, SinkError};
    struct Collected(Vec<u8>);
    impl RowSink for Collected {
        fn push_row(&mut self, rgb: &[u8]) -> Result<(), SinkError> {
            self.0.extend_from_slice(rgb);
            Ok(())
        }
    }

    let (width, height) = (91, 70);
    let tiff = [&b"II*\0\x08"[..], &[0; 5]].concat();
    let opaque = gradient(width, height, |_, _| 255);
    let stored = encode_rgba8(opaque.as_raw(), width, height, 10, 85, Some(&tiff)).unwrap();
    let late = gradient(width, height, |x, y| if y < 40 { 255 } else { x as u8 });
    let fading = gradient(width, height, |x, y| (x * 2 + y) as u8);
    let files = [
        ("opaque", stored.clone(), false),
        ("translucent", with_alpha_plane(&fading), true),
        ("translucent below", with_alpha_plane(&late), true),
        ("opaque alpha plane", with_alpha_plane(&opaque), true),
        (
            "turned once",
            with_container_turn(&stored, b"irot", 1),
            false,
        ),
        (
            "turned over",
            with_container_turn(&stored, b"irot", 2),
            false,
        ),
        (
            "mirrored one way",
            with_container_turn(&stored, b"imir", 0),
            false,
        ),
        (
            "mirrored the other",
            with_container_turn(&stored, b"imir", 1),
            false,
        ),
    ];
    for (what, file, has_alpha) in &files {
        let still = read_avif(file, u64::MAX).unwrap();
        assert_eq!(still.has_alpha(), *has_alpha, "{what}");
        let whole = still.to_rgba(AlphaOutput::Straight).unwrap();
        for orientation in 1..=8 {
            let whole = orient::orient(whole.clone(), orientation);
            let mut sizes = vec![(40, 33), (17, 5), (120, 90)];
            if !has_alpha {
                sizes.push((whole.width(), whole.height()));
            }
            let expected = resize_many(whole.view(), &sizes).unwrap();
            let made = resize_avif_rows(&still, orientation, &sizes).unwrap();
            assert!(made == expected, "{what}, orientation {orientation}");
            let mut sinks: Vec<Collected> = sizes.iter().map(|_| Collected(Vec::new())).collect();
            let targets = sizes.iter().copied();
            let targets = targets
                .zip(sinks.iter_mut().map(|sink| sink as &mut dyn RowSink))
                .collect();
            let rows = resize_avif_rows_into(&still, orientation, targets);
            assert_eq!(rows.is_err(), *has_alpha, "{what}");
            if rows.is_ok() {
                for (sink, expected) in sinks.iter().zip(&expected) {
                    let rgb = expected.as_bytes().as_chunks::<4>().0.iter();
                    let rgb: Vec<u8> = rgb.flat_map(|&[r, g, b, _]| [r, g, b]).collect();
                    assert!(sink.0 == rgb, "{what}, orientation {orientation}, rows");
                }
            }
        }
    }
}

/// A resize by rows is held to the memory limit by what the rows take, and
/// refuses damaged picture data as the whole decode does.
#[test]
fn an_avif_resized_by_its_rows_is_refused_like_the_whole_picture() {
    use super::avif_decode::{DecodeLimits, resize_avif_rows};
    let file = encode(&gradient(256, 256, |_, _| 255));
    let resized = |file: &[u8], max_memory| {
        let limits = DecodeLimits::from(u64::MAX).with_max_memory(max_memory);
        resize_avif_rows(&read_avif(file, limits)?, 1, &[(64, 64)])
    };
    let estimate = avif_turbo::read(&file, u64::MAX)
        .unwrap()
        .memory_estimate(avif_turbo::DecodeOutput::PixelRows)
        .unwrap();
    assert!(resized(&file, estimate).is_ok());
    assert_eq!(
        resized(&file, estimate - 1).err(),
        Some(ImageError::DecodeTooMuchMemory {
            estimate,
            max_memory: estimate - 1
        })
    );
    let cut = &file[..file.len() - 8];
    let whole = read_avif(cut, u64::MAX).and_then(|still| still.to_rgba(AlphaOutput::Straight));
    let refused = resized(cut, u64::MAX).err().unwrap();
    assert!(matches!(refused, ImageError::DecodeFailed(_)), "{refused}");
    assert_eq!(Some(refused), whole.err());
}

/// PSNR over RGB, in dB.
fn psnr_rgb(expected: &[u8], actual: &[u8]) -> f64 {
    let mut squared = 0u64;
    let mut count = 0u64;
    for (a, b) in expected
        .as_chunks::<4>()
        .0
        .iter()
        .zip(actual.as_chunks::<4>().0.iter())
    {
        for c in 0..3 {
            let d = u64::from(a[c].abs_diff(b[c]));
            squared += d * d;
            count += 1;
        }
    }
    if squared == 0 {
        return f64::INFINITY;
    }
    10.0 * (255.0f64 * 255.0 / (squared as f64 / count as f64)).log10()
}

/// Saturated red marks with odd widths on black, so chroma edges fall
/// inside the half-resolution chroma samples. The sharp conversion keeps
/// them closer to the source than the plain one at the same quality, and
/// both stay the same image size and opaque.
#[test]
fn sharp_lossy_webp_keeps_saturated_edges_closer() {
    let source = RgbaImage::from_fn(96, 96, |x, y| {
        if (x / 3 + y / 5) % 2 == 1 {
            image::Rgba([230, 20, 30, 255])
        } else {
            image::Rgba([10, 10, 40, 255])
        }
    });
    let mut scores = Vec::new();
    for chroma in [WebpChroma::Standard, WebpChroma::Sharp] {
        let bytes = encode_webp_lossy(source.as_raw(), 96, 96, 70.0, chroma, None).unwrap();
        assert_eq!(&bytes[12..16], b"VP8 ", "{chroma:?}");
        let mut decoded = Vec::new();
        assert_eq!(
            decode_webp_into(&bytes, u64::MAX, &mut decoded).unwrap(),
            (96, 96)
        );
        scores.push(psnr_rgb(source.as_raw(), &decoded));
    }
    assert!(scores[1] > scores[0] + 0.5, "{scores:?}");
}

#[test]
fn lossy_webp_round_trips_and_image_reads_it() {
    let source = gradient(200, 300, |_, _| 255);
    let bytes = encode_webp_lossy(source.as_raw(), 200, 300, 90.0, WebpChroma::Standard, None)
        .expect("encode");
    assert_eq!(
        image::guess_format(&bytes).unwrap(),
        image::ImageFormat::WebP
    );
    assert_eq!(webp_dimensions(&bytes), Some((200, 300)));
    // Opaque input is written as plain VP8, with no alpha.
    assert_eq!(&bytes[12..16], b"VP8 ");

    let mut decoded = vec![1, 2, 3];
    let (width, height) = decode_webp_into(&bytes, u64::MAX, &mut decoded).expect("decode");
    assert_eq!((width, height), (200, 300));
    assert!(
        decoded
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 255)
    );
    let psnr = psnr_rgb(source.as_raw(), &decoded);
    assert!(psnr > 35.0, "{psnr} dB");

    // Readable by another decoder too, with the same pixels.
    let other = image::load_from_memory_with_format(&bytes, image::ImageFormat::WebP)
        .expect("image reads the encoder output")
        .to_rgba8();
    assert!(psnr_rgb(&decoded, other.as_raw()) > 45.0);

    // Lossy at q90 is far smaller than the pixels.
    assert!(bytes.len() < source.as_raw().len() / 10, "{}", bytes.len());
}

/// A buffer the encoder is given makes the file a borrowed one makes, with
/// and without alpha.
#[test]
fn owned_and_borrowed_pixels_make_the_same_webp() {
    for alpha in [255u8, 128] {
        let source = gradient(50, 75, |_, _| alpha);
        for chroma in [WebpChroma::Standard, WebpChroma::Sharp] {
            let borrowed = encode_webp_lossy(source.as_raw(), 50, 75, 90.0, chroma, None).unwrap();
            let owned =
                encode_webp_lossy(source.as_raw().clone(), 50, 75, 90.0, chroma, None).unwrap();
            assert!(owned == borrowed, "alpha {alpha}, {chroma:?}");
        }
    }
}

/// A little-endian TIFF block whose only tag is the image description.
fn description_exif(text: &[u8]) -> Vec<u8> {
    let mut text = text.to_vec();
    text.push(0);
    let mut tiff = b"II*\0".to_vec();
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x010Eu16.to_le_bytes());
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&(text.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&26u32.to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    tiff.extend_from_slice(&text);
    tiff
}

#[test]
fn lossy_webp_carries_exif_with_and_without_alpha() {
    let exif = description_exif(b"scryer-test:marker");
    for alpha in [255u8, 128] {
        let source = gradient(50, 75, |x, _| if x < 25 { alpha } else { 255 });
        let bytes = encode_webp_lossy(
            source.as_raw(),
            50,
            75,
            90.0,
            WebpChroma::Standard,
            Some(&exif),
        )
        .expect("encode");
        assert_eq!(&bytes[12..16], b"VP8X");
        let riff = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        assert_eq!(riff + 8, bytes.len());
        let reader = exif::Reader::new()
            .read_from_container(&mut std::io::Cursor::new(&bytes))
            .expect("EXIF found");
        let field = reader
            .get_field(exif::Tag::ImageDescription, exif::In::PRIMARY)
            .expect("description");
        assert_eq!(field.display_value().to_string(), "\"scryer-test:marker\"");
        let mut decoded = Vec::new();
        assert_eq!(
            decode_webp_into(&bytes, u64::MAX, &mut decoded).unwrap(),
            (50, 75)
        );
        let decoded_alpha = decoded[3];
        assert!(
            decoded_alpha.abs_diff(alpha) <= 2,
            "{decoded_alpha} vs {alpha}"
        );
        let other = image::load_from_memory_with_format(&bytes, image::ImageFormat::WebP)
            .expect("image reads it");
        assert_eq!((other.width(), other.height()), (50, 75));
    }
}

#[test]
fn webp_refusals_carry_their_kind() {
    let source = gradient(30, 40, |_, _| 255);
    let bytes =
        encode_webp_lossy(source.as_raw(), 30, 40, 90.0, WebpChroma::Standard, None).unwrap();
    let mut out = Vec::new();
    let refused = decode_webp_into(&bytes, 30 * 40 - 1, &mut out).expect_err("over the limit");
    assert_eq!(
        refused,
        ImageError::DimensionsTooLarge {
            width: 30,
            height: 40,
            max_pixels: 30 * 40 - 1,
            pixels: 30 * 40,
        }
    );
    let refused =
        decode_webp_into(&bytes[..bytes.len() / 2], u64::MAX, &mut out).expect_err("truncated");
    assert!(
        matches!(refused, ImageError::DecodeFailed(_)),
        "{refused:?}"
    );
    for (pixels, width, height) in [(&[0u8; 12][..], 2, 2), (&[][..], 0, 0)] {
        let refused = encode_webp_lossy(pixels, width, height, 90.0, WebpChroma::Standard, None)
            .expect_err("refused");
        assert!(
            matches!(refused, ImageError::EncodeFailed(_)),
            "{refused:?}"
        );
    }
}

/// Settings and sizes the format has no room for are refused, not adjusted.
#[test]
fn webp_encoding_refuses_out_of_range_settings() {
    let pixel = [0u8, 0, 0, 255];
    for quality in [-1.0, 100.5, f32::NAN, f32::INFINITY] {
        let refused = encode_webp_lossy(&pixel, 1, 1, quality, WebpChroma::Standard, None)
            .expect_err("quality refused");
        assert!(
            matches!(refused, ImageError::EncodeFailed(_)),
            "{refused:?}"
        );
    }
    let row = pixel.repeat(16_384);
    for (width, height) in [(16_384, 1), (1, 16_384)] {
        let refused = encode_webp_lossy(&row, width, height, 90.0, WebpChroma::Standard, None)
            .expect_err("edge refused");
        assert!(
            matches!(refused, ImageError::EncodeFailed(_)),
            "{refused:?}"
        );
    }
    let longest = &row[..16_383 * 4];
    let bytes = encode_webp_lossy(longest, 16_383, 1, 90.0, WebpChroma::Standard, None)
        .expect("the longest edge");
    assert_eq!(webp_dimensions(&bytes), Some((16_383, 1)));
}

/// A header declaring the largest frame is reported as too large, with its
/// size, and nothing is allocated for it.
#[test]
fn an_oversized_webp_header_is_refused_by_size() {
    let source = gradient(16, 16, |_, _| 255);
    let mut bytes =
        encode_webp_lossy(source.as_raw(), 16, 16, 90.0, WebpChroma::Standard, None).unwrap();
    // Frame tag (3 bytes) and start code (3), then width and height.
    bytes[26..28].copy_from_slice(&16_383u16.to_le_bytes());
    bytes[28..30].copy_from_slice(&16_383u16.to_le_bytes());
    assert_eq!(webp_dimensions(&bytes), Some((16_383, 16_383)));
    let mut out = Vec::new();
    assert_eq!(
        decode_webp_into(&bytes, 100_000_000, &mut out).expect_err("too large"),
        ImageError::DimensionsTooLarge {
            width: 16_383,
            height: 16_383,
            max_pixels: 100_000_000,
            pixels: 16_383 * 16_383,
        }
    );
    assert_eq!(out.capacity(), 0);
}

/// A one-frame animation around `still`, a plain `VP8 ` file.
fn animation_of(still: &[u8], width: u32, height: u32) -> Vec<u8> {
    let u24 = |value: u32| value.to_le_bytes()[..3].to_vec();
    let chunk = |name: &[u8; 4], body: &[u8]| {
        let mut chunk = name.to_vec();
        chunk.extend_from_slice(&(body.len() as u32).to_le_bytes());
        chunk.extend_from_slice(body);
        if body.len() % 2 == 1 {
            chunk.push(0);
        }
        chunk
    };
    let header = [vec![0x02, 0, 0, 0], u24(width - 1), u24(height - 1)].concat();
    let frame = [
        u24(0),
        u24(0),
        u24(width - 1),
        u24(height - 1),
        u24(100),
        vec![0],
        still[12..].to_vec(),
    ]
    .concat();
    let body = [
        b"WEBP".to_vec(),
        chunk(b"VP8X", &header),
        chunk(b"ANIM", &[0; 6]),
        chunk(b"ANMF", &frame),
    ]
    .concat();
    chunk(b"RIFF", &body)
}

#[test]
fn an_animated_webp_is_refused() {
    let source = gradient(16, 16, |_, _| 255);
    let still =
        encode_webp_lossy(source.as_raw(), 16, 16, 90.0, WebpChroma::Standard, None).unwrap();
    let animated = animation_of(&still, 16, 16);
    image::load_from_memory_with_format(&animated, image::ImageFormat::WebP)
        .expect("a readable animation");
    assert_eq!(webp_dimensions(&animated), Some((16, 16)));
    let mut out = Vec::new();
    let refused = decode_webp_into(&animated, u64::MAX, &mut out).expect_err("animated");
    assert!(
        matches!(refused, ImageError::DecodeFailed(_)),
        "{refused:?}"
    );
}
