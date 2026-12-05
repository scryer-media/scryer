use super::*;
use image::ImageEncoder;

/// A deterministic opaque test card: gradients plus seeded noise, so every
/// size exercises real prediction and quantization work.
fn test_card(width: u32, height: u32, seed: u32) -> Vec<u8> {
    let mut state = seed | 1;
    let mut noise = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state & 0x1f) as u8
    };
    let mut out = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let r = (x * 255 / width.max(1)) as u8;
            let g = (y * 255 / height.max(1)) as u8;
            let b = ((x ^ y) & 0xff) as u8;
            out.extend_from_slice(&[
                r.saturating_add(noise()),
                g.saturating_sub(noise()),
                b.wrapping_add(noise()),
                255,
            ]);
        }
    }
    out
}

/// A pool whose workers carry the artwork prefix, like the real one.
fn pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|index| format!("{ARTWORK_THREAD_PREFIX}test-{index}"))
        .build()
        .expect("test pool")
}

/// The tile count `image` uses today: ravif is built without its
/// `threading` feature, so it caps tiles by the host's parallelism.
fn image_crate_tiles(w: u32, h: u32, speed: u8, quality: u8) -> usize {
    let host = std::thread::available_parallelism().map_or(1, |n| n.get());
    host.min(area_tiles(w, h, speed, quality))
}

/// What `image` (through ravif and avif-serialize) writes for these pixels.
fn image_crate_avif(
    rgba: &[u8],
    w: u32,
    h: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder =
        image::codecs::avif::AvifEncoder::new_with_speed_quality(&mut out, speed, quality)
            .with_num_threads(None);
    if let Some(exif) = exif {
        encoder.set_exif_metadata(exif.to_vec()).expect("exif");
    }
    encoder
        .write_image(rgba, w, h, image::ExtendedColorType::Rgba8)
        .expect("image crate encode");
    out
}

/// One ISOBMFF box: its type and its body (after the 8-byte header).
fn boxes(mut data: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut found = Vec::new();
    while !data.is_empty() {
        assert!(data.len() >= 8, "truncated box header");
        let len = u32::from_be_bytes(data[..4].try_into().unwrap()) as usize;
        assert!(
            len >= 8 && len <= data.len(),
            "box length {len} out of range"
        );
        found.push((data[4..8].try_into().unwrap(), &data[8..len]));
        data = &data[len..];
    }
    found
}

fn child<'a>(boxes: &[([u8; 4], &'a [u8])], kind: &[u8; 4]) -> &'a [u8] {
    let matches: Vec<_> = boxes.iter().filter(|(k, _)| k == kind).collect();
    assert_eq!(
        matches.len(),
        1,
        "expected one {}",
        String::from_utf8_lossy(kind)
    );
    matches[0].1
}

fn be16(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}

/// Every iloc item, as (id, [(absolute offset, length)]).
fn iloc_items(iloc: &[u8]) -> Vec<(u16, Vec<(usize, usize)>)> {
    assert_eq!(&iloc[..4], &[0; 4], "iloc version 0, no flags");
    assert_eq!(
        &iloc[4..6],
        &[0x44, 0],
        "4-byte offsets and lengths, no base offset"
    );
    let count = be16(iloc, 6);
    let mut at = 8;
    (0..count)
        .map(|_| {
            let id = be16(iloc, at);
            assert_eq!(be16(iloc, at + 2), 0, "data_reference_index");
            let extents = be16(iloc, at + 4);
            at += 6;
            let extents = (0..extents)
                .map(|_| {
                    let extent = (be32(iloc, at) as usize, be32(iloc, at + 4) as usize);
                    at += 8;
                    extent
                })
                .collect();
            (id, extents)
        })
        .collect()
}

fn item_bytes(file: &[u8], id: u16) -> Vec<u8> {
    let top = boxes(file);
    let meta = boxes(&child(&top, b"meta")[4..]);
    let items = iloc_items(child(&meta, b"iloc"));
    let (_, extents) = items
        .iter()
        .find(|(item, _)| *item == id)
        .expect("item in iloc");
    extents
        .iter()
        .flat_map(|&(offset, len)| file[offset..offset + len].to_vec())
        .collect()
}

/// A little-endian TIFF block whose only tag is the image description.
fn description_tiff(text: &[u8]) -> Vec<u8> {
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
fn matches_the_image_crate_payload_and_file_at_each_speed() {
    let settings = [(4, 85), (7, 75), (10, 60)];
    let sizes = [(1, 1), (37, 53), (200, 300), (520, 520)];
    // One worker gives one tile everywhere; four workers give several tiles
    // on the larger cards, as on the Fast artwork pool.
    for threads in [1, 4] {
        let pool = pool(threads);
        for (speed, quality) in settings {
            for (seed, (w, h)) in sizes.into_iter().enumerate() {
                let rgba = test_card(w, h, seed as u32 + 7);
                let tiles = image_crate_tiles(w, h, speed, quality);
                let (direct, reference) = pool.install(|| {
                    (
                        encode_with_tiles(&rgba, w, h, speed, quality, None, tiles)
                            .expect("direct encode"),
                        image_crate_avif(&rgba, w, h, speed, quality, None),
                    )
                });
                let case =
                    format!("{w}x{h} s{speed} q{quality} {tiles} tiles on {threads} threads");
                assert_eq!(
                    item_bytes(&direct, COLOR_ID),
                    item_bytes(&reference, COLOR_ID),
                    "AV1 payload, {case}"
                );
                assert!(direct == reference, "file bytes, {case}");
                if tiles == 0 {
                    // ravif passes zero for images under one tile; the pool
                    // path never passes less than one, which rav1e treats
                    // the same.
                    let one = pool.install(|| {
                        encode_with_tiles(&rgba, w, h, speed, quality, None, 1).unwrap()
                    });
                    assert!(one == reference, "one tile equals zero tiles, {case}");
                }
            }
        }
    }
}

/// Alpha shapes that reach each branch of ravif's colour clean-up.
#[derive(Clone, Copy, Debug)]
enum Alpha {
    /// A soft disc on a fully transparent field: partly transparent pixels
    /// touch fully transparent ones, so the colour under them is cleaned.
    SoftDisc,
    /// Hard-edged holes only (0 or 255): nothing to clean, colour kept.
    HardHoles,
    /// Partly transparent everywhere, never 0: nothing to clean.
    Veil,
    /// Scattered single transparent pixels in a gradient.
    Speckle,
}

fn translucent_card(width: u32, height: u32, seed: u32, alpha: Alpha) -> Vec<u8> {
    let mut rgba = test_card(width, height, seed);
    let (cx, cy) = (width as f32 / 2., height as f32 / 2.);
    let radius = cx.min(cy).max(1.);
    for y in 0..height {
        for x in 0..width {
            let at = ((y * width + x) * 4 + 3) as usize;
            rgba[at] = match alpha {
                Alpha::SoftDisc => {
                    let d = ((x as f32 - cx).hypot(y as f32 - cy) / radius).min(1.);
                    ((1. - d) * 3. * 255.).min(255.) as u8
                }
                Alpha::HardHoles => {
                    if (x / 5 + y / 7) % 3 == 0 {
                        0
                    } else {
                        255
                    }
                }
                Alpha::Veil => (64 + (x * 3 + y * 5) % 190) as u8,
                Alpha::Speckle => {
                    if (x * 7 + y * 13 + seed) % 11 == 0 {
                        0
                    } else {
                        (x * 255 / width.max(1)) as u8 | 1
                    }
                }
            };
        }
    }
    rgba
}

#[test]
fn translucent_images_match_the_image_crate_byte_for_byte() {
    let shapes = [
        Alpha::SoftDisc,
        Alpha::HardHoles,
        Alpha::Veil,
        Alpha::Speckle,
    ];
    let sizes = [(1, 1), (1, 9), (9, 1), (2, 2), (37, 53), (200, 300)];
    for threads in [1, 4] {
        let pool = pool(threads);
        for (speed, quality) in [(4, 85), (10, 60)] {
            for (seed, (w, h)) in sizes.into_iter().enumerate() {
                for shape in shapes {
                    let rgba = translucent_card(w, h, seed as u32 + 3, shape);
                    let tiles = image_crate_tiles(w, h, speed, quality).max(1);
                    let (direct, reference) = pool.install(|| {
                        (
                            encode_with_tiles(&rgba, w, h, speed, quality, None, tiles)
                                .expect("direct encode"),
                            image_crate_avif(&rgba, w, h, speed, quality, None),
                        )
                    });
                    let case = format!(
                        "{shape:?} {w}x{h} s{speed} q{quality} {tiles} tiles on {threads} threads"
                    );
                    if rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255) {
                        assert!(direct == reference, "opaque file bytes, {case}");
                        continue;
                    }
                    assert_eq!(
                        item_bytes(&direct, ALPHA_ID),
                        item_bytes(&reference, ALPHA_ID),
                        "alpha AV1 payload, {case}"
                    );
                    assert_eq!(
                        item_bytes(&direct, COLOR_ID),
                        item_bytes(&reference, COLOR_ID),
                        "colour AV1 payload, {case}"
                    );
                    assert!(direct == reference, "file bytes, {case}");
                }
            }
        }
    }
    // With Exif as well: Exif, alpha and colour items together.
    let (w, h) = (64, 96);
    let rgba = translucent_card(w, h, 5, Alpha::SoftDisc);
    let tiff = description_tiff(b"synthetic");
    let tiles = image_crate_tiles(w, h, 4, 85).max(1);
    let (direct, reference) = pool(2).install(|| {
        (
            encode_with_tiles(&rgba, w, h, 4, 85, Some(&tiff), tiles).expect("direct encode"),
            image_crate_avif(&rgba, w, h, 4, 85, Some(&tiff)),
        )
    });
    assert!(direct == reference, "file bytes with alpha and Exif");
}

/// ravif's colour clean-up, run on its own: the streamed rows equal
/// ravif's whole-image passes, written out here as a plain reference.
#[test]
fn streamed_clean_up_matches_the_whole_image_passes() {
    for shape in [Alpha::SoftDisc, Alpha::Speckle] {
        for (w, h) in [(1, 1), (1, 5), (5, 1), (3, 3), (31, 17)] {
            let rgba = translucent_card(w, h, 9, shape);
            let (w, h) = (w as usize, h as usize);
            let expected = reference_clean(&rgba, w, h);
            let got = Cleaner::new(&rgba, w, h).map(|mut cleaner| {
                (0..h)
                    .flat_map(|y| cleaner.row(y).to_vec())
                    .collect::<Vec<_>>()
            });
            assert_eq!(got, expected, "{shape:?} {w}x{h}");
            if (w, h) == (31, 17) {
                let cleaned = expected.expect("the colour is cleaned");
                let source = rgba.as_chunks::<4>().0;
                assert!(
                    cleaned
                        .iter()
                        .zip(source)
                        .any(|(clean, px)| clean[..] != px[..3]),
                    "{shape:?}: some colour changes"
                );
            }
        }
    }
}

/// ravif 0.13 `blurred_dirty_alpha`, whole-image, as RGB.
fn reference_clean(rgba: &[u8], w: usize, h: usize) -> Option<Vec<[u8; 3]>> {
    let at = |img: &[[u8; 4]], x: isize, y: isize| {
        let x = x.clamp(0, w as isize - 1) as usize;
        let y = y.clamp(0, h as isize - 1) as usize;
        img[y * w + x]
    };
    let nine = |img: &[[u8; 4]], x: usize, y: usize| {
        let mut out = Vec::with_capacity(9);
        for dy in -1..=1 {
            for dx in -1..=1 {
                out.push(at(img, x as isize + dx, y as isize + dy));
            }
        }
        out
    };
    let weighed = |px: [u8; 4]| -> (u32, [u32; 3]) {
        if px[3] == 0 {
            return (0, [0; 3]);
        }
        let w = 256 - u32::from(px[3]);
        (w, [0, 1, 2].map(|c| u32::from(px[c]) * w))
    };
    let src: Vec<[u8; 4]> = rgba.as_chunks::<4>().0.to_vec();
    let (mut sum, mut weights) = ([0u64; 3], 0u64);
    for y in 0..h {
        for x in 0..w {
            let px = src[y * w + x];
            if px[3] == 0 || px[3] == 255 {
                continue;
            }
            if nine(&src, x, y).iter().any(|n| n[3] == 0) {
                let (wt, s) = weighed(px);
                weights += u64::from(wt);
                for c in 0..3 {
                    sum[c] += u64::from(s[c]);
                }
            }
        }
    }
    if weights == 0 {
        return None;
    }
    let bg = sum.map(|c| (c / weights) as u8);
    let settle = |avg: [u8; 3], px: [u8; 4]| -> [u8; 4] {
        if px[3] == 0 {
            [avg[0], avg[1], avg[2], 0]
        } else {
            let [r, g, b] = [0, 1, 2].map(|c| {
                let (lo, hi) = premultiplied_minmax(px[c], px[3]);
                avg[c].max(lo).min(hi)
            });
            [r, g, b, px[3]]
        }
    };
    let mut bled = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let px = src[y * w + x];
            bled.push(if px[3] == 255 {
                px
            } else {
                let (wt, s) = nine(&src, x, y)
                    .into_iter()
                    .map(weighed)
                    .fold((0u32, [0u32; 3]), |(a, s), (b, t)| {
                        (a + b, [s[0] + t[0], s[1] + t[1], s[2] + t[2]])
                    });
                if wt == 0 {
                    [bg[0], bg[1], bg[2], 0]
                } else {
                    settle(s.map(|c| (c / wt) as u8), px)
                }
            });
        }
    }
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let px = bled[y * w + x];
            let px = if px[3] == 255 {
                px
            } else {
                let s = nine(&bled, x, y)
                    .into_iter()
                    .fold([0u16; 3], |s, n| [0, 1, 2].map(|c| s[c] + u16::from(n[c])));
                settle(s.map(|c| (c / 9) as u8), px)
            };
            out.push([px[0], px[1], px[2]]);
        }
    }
    Some(out)
}

#[test]
fn premultiplied_ranges_match_ravif() {
    assert_eq!((100, 100), premultiplied_minmax(100, 255));
    assert_eq!((78, 100), premultiplied_minmax(100, 10));
    assert_eq!((8, 119), premultiplied_minmax(100, 2));
    assert_eq!((16, 239), premultiplied_minmax(100, 1));
    assert_eq!((15, 255), premultiplied_minmax(255, 1));
}

#[test]
fn exif_item_matches_the_image_crate() {
    let (w, h) = (90, 135);
    let rgba = test_card(w, h, 3);
    let tiff = description_tiff(b"scryer-overlay:v1:0123abcd");
    let tiles = image_crate_tiles(w, h, 4, 85);
    let (direct, reference) = pool(2).install(|| {
        (
            encode_with_tiles(&rgba, w, h, 4, 85, Some(&tiff), tiles).expect("direct encode"),
            image_crate_avif(&rgba, w, h, 4, 85, Some(&tiff)),
        )
    });
    assert!(direct == reference, "file bytes with Exif");

    let mut framed = vec![0; 4];
    framed.extend_from_slice(&tiff);
    assert_eq!(item_bytes(&direct, EXIF_ID), framed);

    // An item that is already framed keeps its single extent.
    let reframed = pool(1).install(|| encode_rgba8(&rgba, w, h, 10, 60, Some(&framed)).unwrap());
    let top = boxes(&reframed);
    let meta = boxes(&child(&top, b"meta")[4..]);
    let items = iloc_items(child(&meta, b"iloc"));
    assert_eq!(items[0].0, EXIF_ID);
    assert_eq!(items[0].1.len(), 1);
    assert_eq!(item_bytes(&reframed, EXIF_ID), framed);
}

#[test]
fn container_fields_parse_back() {
    let (w, h) = (123, 77);
    let rgba = test_card(w, h, 11);
    let tiff = description_tiff(b"synthetic");
    for exif in [None, Some(tiff.as_slice())] {
        let file = pool(1).install(|| encode_rgba8(&rgba, w, h, 10, 60, exif).unwrap());
        let top = boxes(&file);
        let kinds: Vec<_> = top.iter().map(|(k, _)| *k).collect();
        assert_eq!(kinds, [*b"ftyp", *b"meta", *b"mdat"]);
        assert_eq!(child(&top, b"ftyp"), b"avif\0\0\0\0mif1miaf");

        let meta_body = child(&top, b"meta");
        assert_eq!(&meta_body[..4], &[0; 4]);
        let meta = boxes(&meta_body[4..]);
        let hdlr = child(&meta, b"hdlr");
        assert_eq!(&hdlr[8..12], b"pict");
        assert_eq!(be16(child(&meta, b"pitm"), 4), COLOR_ID);

        let iinf = child(&meta, b"iinf");
        let infes = boxes(&iinf[6..]);
        let types: Vec<_> = infes
            .iter()
            .map(|(_, b)| (b[0], be16(b, 4), b[8..12].to_vec()))
            .collect();
        let mut expected = vec![(2, COLOR_ID, b"av01".to_vec())];
        if exif.is_some() {
            expected.push((2, EXIF_ID, b"Exif".to_vec()));
        }
        assert_eq!(be16(iinf, 4) as usize, expected.len());
        assert_eq!(types, expected);

        let iprp = boxes(child(&meta, b"iprp"));
        let ipco = boxes(child(&iprp, b"ipco"));
        let kinds: Vec<_> = ipco.iter().map(|(k, _)| *k).collect();
        assert_eq!(
            kinds,
            [*b"ispe", *b"av1C", *b"pixi"],
            "no colr box, as today"
        );
        let ispe = child(&ipco, b"ispe");
        assert_eq!((be32(ispe, 4), be32(ispe, 8)), (w, h));
        assert_eq!(child(&ipco, b"av1C"), &[0x81, 0x3f, 0, 0]);
        assert_eq!(child(&ipco, b"pixi"), &[0, 0, 0, 0, 3, 8, 8, 8]);
        assert_eq!(
            child(&iprp, b"ipma"),
            &[0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 3, 1, 0x82, 3]
        );

        let items = iloc_items(child(&meta, b"iloc"));
        let mdat_start = file.len() - child(&top, b"mdat").len();
        let mut next = mdat_start;
        for (_, extents) in &items {
            for &(offset, len) in extents {
                assert_eq!(offset, next, "extents are packed in iloc order");
                next += len;
            }
        }
        assert_eq!(next, file.len(), "iloc covers mdat exactly");
        let ids: Vec<_> = items.iter().map(|(id, _)| *id).collect();
        match exif {
            None => {
                assert_eq!(ids, [COLOR_ID]);
                assert!(meta.iter().all(|(k, _)| k != b"iref"));
            }
            Some(tiff) => {
                assert_eq!(ids, [EXIF_ID, COLOR_ID]);
                let iref = child(&meta, b"iref");
                let refs = boxes(&iref[4..]);
                assert_eq!(refs.len(), 1);
                assert_eq!(&refs[0].0, b"cdsc");
                assert_eq!(
                    (be16(refs[0].1, 0), be16(refs[0].1, 2), be16(refs[0].1, 4)),
                    (EXIF_ID, 1, COLOR_ID)
                );
                assert_eq!(&item_bytes(&file, EXIF_ID)[4..], tiff);
            }
        }
        // The color item opens with a sequence header or temporal delimiter OBU.
        let av1 = item_bytes(&file, COLOR_ID);
        assert!(matches!((av1[0] >> 3) & 0xf, 1 | 2), "first OBU type");
    }
}

#[test]
fn refuses_bad_input_without_panicking() {
    let one = [0, 0, 0, 255];
    let encode = |rgba: &[u8], w, h, speed, quality| {
        pool(1).install(|| encode_rgba8(rgba, w, h, speed, quality, None))
    };
    for (w, h) in [
        (0, 1),
        (1, 0),
        (0, 0),
        (MAX_DIMENSION + 1, 1),
        (1, MAX_DIMENSION + 1),
        (MAX_DIMENSION, MAX_DIMENSION),
    ] {
        assert_eq!(
            encode(&one, w, h, 4, 85),
            Err(AvifEncodeError::Dimensions {
                width: w,
                height: h
            })
        );
    }
    assert_eq!(
        encode(&one[..3], 1, 1, 4, 85),
        Err(AvifEncodeError::BufferLength {
            expected: 4,
            actual: 3
        })
    );
    assert_eq!(
        encode(&[255; 8], 1, 1, 4, 85),
        Err(AvifEncodeError::BufferLength {
            expected: 4,
            actual: 8
        })
    );
    assert_eq!(
        encode(&[], 2, 2, 4, 85),
        Err(AvifEncodeError::BufferLength {
            expected: 16,
            actual: 0
        })
    );
    assert!(encode(&[9, 9, 9, 254], 1, 1, 4, 85).is_ok());
    assert!(encode(&[9, 9, 9, 0], 1, 1, 4, 85).is_ok());
    assert_eq!(encode(&one, 1, 1, 11, 85), Err(AvifEncodeError::Speed(11)));
    assert_eq!(
        encode(&one, 1, 1, 4, 101),
        Err(AvifEncodeError::Quality(101))
    );
    assert_eq!(encode(&one, 1, 1, 0, 85), Err(AvifEncodeError::Speed(0)));
    assert_eq!(encode(&one, 1, 1, 4, 0), Err(AvifEncodeError::Quality(0)));
    assert!(encode(&one, 1, 1, 10, 1).is_ok());
}

#[test]
fn refuses_to_encode_off_an_artwork_worker() {
    let one = [0, 0, 0, 255];
    assert_eq!(
        encode_rgba8(&one, 1, 1, 10, 60, None),
        Err(AvifEncodeError::NotArtworkWorker)
    );
    let unnamed = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .unwrap();
    assert_eq!(
        unnamed.install(|| encode_rgba8(&one, 1, 1, 10, 60, None)),
        Err(AvifEncodeError::NotArtworkWorker)
    );
    // A thread named like a worker but outside any Rayon pool is refused too.
    let named = std::thread::Builder::new()
        .name(format!("{ARTWORK_THREAD_PREFIX}impostor"))
        .spawn(move || encode_rgba8(&one, 1, 1, 10, 60, None))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(named, Err(AvifEncodeError::NotArtworkWorker));
}

#[test]
fn tiles_follow_the_picture_area_and_never_drop_below_one() {
    // Each case is (width, height, speed, quality, tiles rav1e encodes). A
    // 1000x1500 master holds 16 tiles of 300x300; a 2000x3000 poster 66,
    // rounded down to 64; a 3840x2160 background 92, rounded down to 64,
    // which rav1e cannot lay out on its 60x34 superblock grid: its nearest
    // layouts are 56 and 105, so the background gets 56.
    let cases = [
        (1000, 1500, 6, 85, 16),
        (2000, 3000, 4, 85, 64),
        (3840, 2160, 7, 80, 56),
        // The poster's width copies: w500 holds four, w250 and w70 one.
        (500, 750, 4, 85, 4),
        (250, 375, 4, 85, 1),
        (70, 105, 4, 85, 1),
        // ravif's smallest tile caps it: 1000x1500 at speed 4 holds 22
        // tiles of 256, so it still gets 16; 600x600 at speed 4 holds 5
        // and gets 4.
        (1000, 1500, 4, 85, 16),
        (600, 600, 4, 85, 4),
        (16, 16, 4, 85, 1),
        (300, 300, 4, 85, 1),
    ];
    for (width, height, speed, quality, tiles) in cases {
        let requested = picture_tiles(width, height, speed, quality);
        assert_eq!(
            rav1e_tiles(width, height, requested),
            tiles,
            "{width}x{height} at speed {speed}"
        );
        assert_eq!(requested, tiles, "{width}x{height} requests what it gets");
    }
}

/// rav1e's ladder is not powers of two: asked for 64 tiles at 3840x2160 it
/// encodes 105, and the nearest layout below is 56.
#[test]
fn rav1e_rounds_a_tile_request_up_to_its_next_layout() {
    assert_eq!(rav1e_tiles(3840, 2160, 64), 105);
    assert_eq!(rav1e_tiles(3840, 2160, 56), 56);
    assert_eq!(rav1e_tiles(3840, 2160, 57), 105);
    assert_eq!(rav1e_tiles(250, 375, 16), 12);
    assert_eq!(rav1e_tiles(70, 105, 64), 2);
}

/// The same picture encodes to the same bytes on a one-thread and a
/// four-thread pool: the pool decides only how many tiles run at once.
#[test]
fn the_pool_size_never_changes_the_bytes() {
    let (w, h) = (520, 780);
    let rgba = test_card(w, h, 5);
    assert_eq!(picture_tiles(w, h, 7, 75), 4);
    let one = pool(1).install(|| encode_rgba8(&rgba, w, h, 7, 75, None).expect("encode"));
    let four = pool(4).install(|| encode_rgba8(&rgba, w, h, 7, 75, None).expect("encode"));
    assert!(one == four, "a four-thread pool changed the bytes");
    let reference = pool(1).install(|| encode_with_tiles(&rgba, w, h, 7, 75, None, 4).unwrap());
    assert!(
        one == reference,
        "the production path used the picture's tiles"
    );
    let top = boxes(&one);
    let ipco = boxes(child(
        &boxes(child(&boxes(&child(&top, b"meta")[4..]), b"iprp")),
        b"ipco",
    ));
    let ispe = child(&ipco, b"ispe");
    assert_eq!((be32(ispe, 4), be32(ispe, 8)), (w, h));
}

/// Two concurrent encodes on a two-worker pool: the pool starts exactly two
/// threads, each encode sees a two-thread pool, and the global Rayon pool is
/// never created (rav1e builds no pool of its own and borrows no other).
/// Each nextest test runs in its own process, so the global pool is fresh.
#[test]
fn a_two_worker_pool_carries_all_of_the_encode_work() {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let started = std::sync::Arc::new(AtomicUsize::new(0));
    let counter = started.clone();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .thread_name(|index| format!("{ARTWORK_THREAD_PREFIX}test-{index}"))
        .start_handler(move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
        })
        .build()
        .unwrap();
    let seen = Mutex::new(std::collections::BTreeSet::new());
    let cards = [test_card(520, 780, 1), test_card(520, 780, 2)];
    let files: Vec<_> = pool.install(|| {
        use rayon::prelude::*;
        cards
            .par_iter()
            .map(|card| {
                seen.lock().unwrap().insert(rayon::current_thread_index());
                assert_eq!(rayon::current_num_threads(), 2);
                encode_rgba8(card, 520, 780, 7, 75, None).expect("encode")
            })
            .collect()
    });
    assert_eq!(
        started.load(Ordering::SeqCst),
        2,
        "the pool started two threads"
    );
    assert!(
        seen.lock()
            .unwrap()
            .iter()
            .all(|index| matches!(index, Some(0 | 1)))
    );
    for file in &files {
        assert!(!item_bytes(file, COLOR_ID).is_empty());
    }
    assert!(
        rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build_global()
            .is_ok(),
        "the global Rayon pool was never created"
    );
}

/// Peak resident memory of the process, in bytes. Test-only FFI: the crate
/// has no libc dependency.
#[cfg(unix)]
fn peak_rss_bytes() -> u64 {
    #[repr(C)]
    struct Rusage {
        utime: [i64; 2],
        stime: [i64; 2],
        maxrss: i64,
        rest: [i64; 13],
    }
    unsafe extern "C" {
        fn getrusage(who: i32, usage: *mut Rusage) -> i32;
    }
    let mut usage = std::mem::MaybeUninit::<Rusage>::zeroed();
    // SAFETY: RUSAGE_SELF (0) and a pointer to a buffer at least the size of
    // `struct rusage` on 64-bit macOS and Linux.
    let usage = unsafe {
        assert_eq!(getrusage(0, usage.as_mut_ptr()), 0);
        usage.assume_init()
    };
    let maxrss = usage.maxrss as u64;
    if cfg!(target_os = "macos") {
        maxrss
    } else {
        maxrss * 1024
    }
}

/// Measures one, two or four concurrent 1000x1500 speed 4 / quality 85
/// encodes on a pool of that size and writes the peak growth to the file
/// named by `SCRYER_AVIF_PEAK_OUT`. Run one per process.
#[cfg(unix)]
fn measure_peak(encodes: usize) {
    let cards: Vec<_> = (0..encodes)
        .map(|seed| test_card(1000, 1500, seed as u32 + 1))
        .collect();
    let pool = pool(encodes);
    pool.install(rayon::current_num_threads);
    let before = peak_rss_bytes();
    let sizes: Vec<usize> = pool.install(|| {
        use rayon::prelude::*;
        cards
            .par_iter()
            .map(|card| encode_rgba8(card, 1000, 1500, 4, 85, None).unwrap().len())
            .collect()
    });
    let after = peak_rss_bytes();
    let line = format!(
        "encodes={encodes} before={before} after={after} growth={} sizes={sizes:?}\n",
        after - before
    );
    if let Ok(path) = std::env::var("SCRYER_AVIF_PEAK_OUT") {
        std::fs::write(path, line).unwrap();
    }
}

#[cfg(unix)]
#[test]
#[ignore = "measurement, run on demand"]
fn measure_peak_one_encode() {
    measure_peak(1);
}

#[cfg(unix)]
#[test]
#[ignore = "measurement, run on demand"]
fn measure_peak_two_encodes() {
    measure_peak(2);
}

#[cfg(unix)]
#[test]
#[ignore = "measurement, run on demand"]
fn measure_peak_four_encodes() {
    measure_peak(4);
}

/// rav1e's assembly is built in: without its `asm` feature (or when the
/// assembler step is skipped) the CPU level type only has `RUST`, and on
/// x86-64 and aarch64 every CPU has at least the SSE2 or NEON level.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[test]
fn the_encoder_dispatches_to_assembly() {
    if std::env::var_os("RAV1E_CPU_TARGET").is_some() {
        return;
    }
    let level = format!("{:?}", rav1e::config::CpuFeatureLevel::default());
    assert_ne!(level, "RUST", "rav1e was built without its assembly");
}

/// An encode that takes its buffer over gives the bytes the borrowing one
/// gives, opaque and translucent, over several tiles, and refuses what it
/// refuses.
#[test]
fn an_owned_buffer_encodes_to_the_borrowed_bytes() {
    let (w, h) = (520, 780);
    for rgba in [
        test_card(w, h, 9),
        translucent_card(w, h, 9, Alpha::SoftDisc),
        translucent_card(w, h, 9, Alpha::HardHoles),
    ] {
        assert!(picture_tiles(w, h, 7, 75) > 1);
        let (borrowed, owned) = pool(2).install(|| {
            (
                encode_rgba8(&rgba, w, h, 7, 75, None).expect("borrowed"),
                encode_rgba8_owned(rgba.clone(), w, h, 7, 75, None).expect("owned"),
            )
        });
        assert!(
            borrowed == owned,
            "taking the buffer over changed the bytes"
        );
    }
    let short = vec![0; 15];
    assert_eq!(
        pool(1).install(|| encode_rgba8_owned(short, 2, 2, 7, 75, None)),
        Err(AvifEncodeError::BufferLength {
            expected: 16,
            actual: 15
        })
    );
    assert_eq!(
        encode_rgba8_owned(vec![0; 4], 1, 1, 10, 60, None),
        Err(AvifEncodeError::NotArtworkWorker)
    );
}
