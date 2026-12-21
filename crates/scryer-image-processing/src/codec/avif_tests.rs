use super::*;
use crate::codec::avif_decode::{AlphaOutput, decode_avif};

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

/// A pool of `threads` workers for an encode to run on.
fn pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("test pool")
}

/// A decoded file: its size, whether it has an alpha plane, and its pixels
/// as straight RGBA8.
struct Decoded {
    width: u32,
    height: u32,
    has_alpha: bool,
    rgba: Vec<u8>,
}

fn decode(file: &[u8]) -> Decoded {
    let picture = decode_avif(file, u64::MAX).expect("the file decodes");
    let mut rgba = vec![0; picture.rgba_len()];
    picture
        .write_rgba(&mut rgba, AlphaOutput::Straight)
        .expect("the picture converts");
    Decoded {
        width: picture.width(),
        height: picture.height(),
        has_alpha: picture.has_alpha(),
        rgba,
    }
}

/// Peak signal-to-noise ratio of the colour of the pixels `keep` selects,
/// in dB; infinite when they match exactly or none are selected.
fn colour_psnr(source: &[u8], decoded: &[u8], keep: impl Fn(&[u8; 4]) -> bool) -> f64 {
    let (mut squares, mut samples) = (0f64, 0usize);
    for (a, b) in source
        .as_chunks::<4>()
        .0
        .iter()
        .zip(decoded.as_chunks::<4>().0)
    {
        if keep(a) {
            for c in 0..3 {
                squares += (f64::from(a[c]) - f64::from(b[c])).powi(2);
            }
            samples += 3;
        }
    }
    if squares == 0.0 {
        return f64::INFINITY;
    }
    10.0 * (255f64.powi(2) * samples as f64 / squares).log10()
}

/// The largest and the mean difference between the source's and the
/// decoded alpha.
fn alpha_error(source: &[u8], decoded: &[u8]) -> (u8, f64) {
    let errors: Vec<u8> = source
        .as_chunks::<4>()
        .0
        .iter()
        .zip(decoded.as_chunks::<4>().0)
        .map(|(a, b)| a[3].abs_diff(b[3]))
        .collect();
    let total: u64 = errors.iter().map(|&e| u64::from(e)).sum();
    (
        errors.iter().copied().max().unwrap_or(0),
        total as f64 / errors.len().max(1) as f64,
    )
}

/// Reads bits most significant first, as AV1 headers are written.
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    fn bit(&mut self) -> bool {
        let byte = self.data[self.at / 8];
        self.at += 1;
        (byte >> (7 - (self.at - 1) % 8)) & 1 == 1
    }

    fn read(&mut self, bits: u32) -> u32 {
        (0..bits).fold(0, |value, _| (value << 1) | u32::from(self.bit()))
    }

    /// The spec's `ns(n)`: a value below `n` in the fewest bits.
    fn ns(&mut self, n: u32) -> u32 {
        let w = n.ilog2() + 1;
        let m = (1 << w) - n;
        let v = self.read(w - 1);
        if v < m {
            v
        } else {
            (v << 1) - m + self.read(1)
        }
    }
}

const OBU_SEQUENCE_HEADER: u8 = 1;
const OBU_FRAME_HEADER: u8 = 3;
const OBU_FRAME: u8 = 6;

/// The OBUs of an AV1 item, as (type, payload).
fn obus(mut data: &[u8]) -> Vec<(u8, &[u8])> {
    let mut found = Vec::new();
    while !data.is_empty() {
        let header = data[0];
        assert_eq!(header & 0x81, 0, "forbidden and reserved bits are zero");
        assert_ne!(header & 2, 0, "every OBU carries its size");
        let mut at = 1 + usize::from(header & 4 != 0);
        let mut size = 0usize;
        for shift in (0..8).map(|byte| byte * 7) {
            let byte = data[at];
            at += 1;
            size |= usize::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                break;
            }
        }
        found.push(((header >> 3) & 0xf, &data[at..at + size]));
        data = &data[at + size..];
    }
    found
}

/// The colour config of a sequence header.
#[derive(Debug, PartialEq, Eq)]
enum Colour {
    Monochrome {
        full_range: bool,
    },
    Described {
        primaries: u32,
        transfer: u32,
        matrix: u32,
        full_range: bool,
    },
}

/// The sequence header fields the encoder sets.
#[derive(Debug)]
struct Sequence {
    profile: u32,
    still_picture: bool,
    width: u32,
    height: u32,
    superblock_128: bool,
    superres: bool,
    cdef: bool,
    restoration: bool,
    high_bit_depth: bool,
    colour: Colour,
}

/// An AV1 item's sequence header, which must be the reduced still-picture
/// form.
fn sequence(av1: &[u8]) -> Sequence {
    let (_, payload) = obus(av1)
        .into_iter()
        .find(|(kind, _)| *kind == OBU_SEQUENCE_HEADER)
        .expect("a sequence header");
    let mut bits = Bits::new(payload);
    let profile = bits.read(3);
    let still_picture = bits.bit();
    assert!(bits.bit(), "reduced still-picture header");
    let _level = bits.read(5);
    let width_bits = bits.read(4) + 1;
    let height_bits = bits.read(4) + 1;
    let width = bits.read(width_bits) + 1;
    let height = bits.read(height_bits) + 1;
    let superblock_128 = bits.bit();
    let _filter_intra = bits.bit();
    let _intra_edge = bits.bit();
    let superres = bits.bit();
    let cdef = bits.bit();
    let restoration = bits.bit();
    let high_bit_depth = bits.bit();
    let monochrome = profile != 1 && bits.bit();
    let (primaries, transfer, matrix) = if bits.bit() {
        (bits.read(8), bits.read(8), bits.read(8))
    } else {
        (2, 2, 2)
    };
    let colour = if monochrome {
        Colour::Monochrome {
            full_range: bits.bit(),
        }
    } else {
        let full_range = (primaries, transfer, matrix) == (1, 13, 0) || bits.bit();
        Colour::Described {
            primaries,
            transfer,
            matrix,
            full_range,
        }
    };
    Sequence {
        profile,
        still_picture,
        width,
        height,
        superblock_128,
        superres,
        cdef,
        restoration,
        high_bit_depth,
        colour,
    }
}

/// What the frame header of a reduced still picture records: its tile
/// columns and rows, and its base quantizer index.
#[derive(Debug, PartialEq, Eq)]
struct FrameHeader {
    tile_cols: u32,
    tile_rows: u32,
    base_q_idx: u32,
}

/// Reads the uncompressed header of an AV1 item's one key frame, up to the
/// base quantizer index, following the spec's syntax for a reduced
/// still-picture header.
fn frame_header(av1: &[u8]) -> FrameHeader {
    let seq = sequence(av1);
    assert!(!seq.superres, "no superres");
    let (_, payload) = obus(av1)
        .into_iter()
        .find(|(kind, _)| matches!(*kind, OBU_FRAME | OBU_FRAME_HEADER))
        .expect("a frame");
    let mut bits = Bits::new(payload);
    let _disable_cdf_update = bits.bit();
    // The reduced header selects screen content tools per frame.
    let screen_content = bits.bit();
    if screen_content {
        let _force_integer_mv = bits.bit();
    }
    // frame_size() reads nothing without an override or superres.
    if bits.bit() {
        let _render_size = bits.read(32);
    }
    if screen_content {
        let _allow_intrabc = bits.bit();
    }
    // tile_info()
    let mi = |side: u32| 2 * ((side + 7) >> 3);
    let sb_shift = if seq.superblock_128 { 5 } else { 4 };
    let sb_size = sb_shift + 2;
    let sb_cols = (mi(seq.width) + (1 << sb_shift) - 1) >> sb_shift;
    let sb_rows = (mi(seq.height) + (1 << sb_shift) - 1) >> sb_shift;
    let max_tile_width_sb = 4096 >> sb_size;
    let max_tile_area_sb = (4096 * 2304) >> (2 * sb_size);
    let tile_log2 = |block: u32, target: u32| (0u32..).find(|&k| (block << k) >= target).unwrap();
    let min_log2_cols = tile_log2(max_tile_width_sb, sb_cols);
    let max_log2_cols = tile_log2(1, sb_cols.min(64));
    let max_log2_rows = tile_log2(1, sb_rows.min(64));
    let min_log2_tiles = min_log2_cols.max(tile_log2(max_tile_area_sb, sb_rows * sb_cols));
    let (tile_cols, tile_rows, tiles_log2) = if bits.bit() {
        let mut cols_log2 = min_log2_cols;
        while cols_log2 < max_log2_cols && bits.bit() {
            cols_log2 += 1;
        }
        let width_sb = (sb_cols + (1 << cols_log2) - 1) >> cols_log2;
        let mut rows_log2 = min_log2_tiles.saturating_sub(cols_log2);
        while rows_log2 < max_log2_rows && bits.bit() {
            rows_log2 += 1;
        }
        let height_sb = (sb_rows + (1 << rows_log2) - 1) >> rows_log2;
        (
            sb_cols.div_ceil(width_sb),
            sb_rows.div_ceil(height_sb),
            cols_log2 + rows_log2,
        )
    } else {
        let (mut cols, mut start, mut widest) = (0, 0, 0);
        while start < sb_cols {
            let size = bits.ns((sb_cols - start).min(max_tile_width_sb)) + 1;
            widest = widest.max(size);
            start += size;
            cols += 1;
        }
        let area = if min_log2_tiles > 0 {
            (sb_rows * sb_cols) >> (min_log2_tiles + 1)
        } else {
            sb_rows * sb_cols
        };
        let max_height_sb = (area / widest).max(1);
        let (mut rows, mut start) = (0, 0);
        while start < sb_rows {
            start += bits.ns((sb_rows - start).min(max_height_sb)) + 1;
            rows += 1;
        }
        let log2 = |n: u32| tile_log2(1, n);
        (cols, rows, log2(cols) + log2(rows))
    };
    if tiles_log2 > 0 {
        let _context_update_tile_id = bits.read(tiles_log2);
        let _tile_size_bytes_minus_1 = bits.read(2);
    }
    FrameHeader {
        tile_cols,
        tile_rows,
        base_q_idx: bits.read(8),
    }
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
        // Lossy on purpose: a box type is four bytes shown in a failure
        // message, not decoded.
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

/// The least colour PSNR, in dB, a test card decodes back to at each
/// quality used below. The cards carry 5 bits of noise per channel, so
/// these sit well under what a photograph reaches. A card of a few pixels
/// whose alpha leaves only one or two opaque reaches less at quality 60.
fn least_psnr(quality: u8, few_opaque_pixels: bool) -> f64 {
    match (quality, few_opaque_pixels) {
        (85, _) => 31.0,
        (75, _) => 28.0,
        (60, false) => 27.0,
        (60, true) => 23.0,
        _ => unreachable!("no bound for quality {quality}"),
    }
}

#[test]
fn opaque_images_decode_back_to_the_source() {
    let settings = [(4, 85), (7, 75), (10, 60)];
    let sizes = [(1, 1), (37, 53), (200, 300), (520, 520)];
    for (speed, quality) in settings {
        for (seed, (w, h)) in sizes.into_iter().enumerate() {
            let rgba = test_card(w, h, seed as u32 + 7);
            // One worker runs every tile in turn; four run several at once.
            let one = pool(1).install(|| encode_rgba8(&rgba, w, h, speed, quality, None).unwrap());
            let four = pool(4).install(|| encode_rgba8(&rgba, w, h, speed, quality, None).unwrap());
            let case = format!("{w}x{h} s{speed} q{quality}");
            assert!(one == four, "the pool size changed the bytes, {case}");
            let decoded = decode(&one);
            assert_eq!((decoded.width, decoded.height), (w, h), "{case}");
            assert!(!decoded.has_alpha, "an opaque image has no alpha, {case}");
            assert!(
                decoded
                    .rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|px| px[3] == 255)
            );
            let psnr = colour_psnr(&rgba, &decoded.rgba, |_| true);
            assert!(
                psnr >= least_psnr(quality, false),
                "PSNR {psnr:.2} dB, {case}"
            );
        }
    }
}

/// The encoder's colour item is an 8-bit, 4:4:4 still with BT.709
/// primaries, the sRGB transfer, the BT.601 matrix and full range, at the
/// picture's size; the alpha item is an 8-bit, full-range monochrome still.
#[test]
fn sequence_headers_describe_the_picture() {
    let (w, h) = (123, 77);
    let rgba = translucent_card(w, h, 4, Alpha::SoftDisc);
    let file = pool(1).install(|| encode_rgba8(&rgba, w, h, 10, 60, None).unwrap());
    let colour = sequence(&item_bytes(&file, COLOR_ID));
    assert_eq!(colour.profile, 1, "profile 1 carries 4:4:4");
    assert!(colour.still_picture);
    assert_eq!((colour.width, colour.height), (w, h));
    assert!(!colour.high_bit_depth);
    assert_eq!(
        colour.colour,
        Colour::Described {
            primaries: 1,
            transfer: 13,
            matrix: 6,
            full_range: true,
        }
    );
    let alpha = sequence(&item_bytes(&file, ALPHA_ID));
    assert_eq!(alpha.profile, 0);
    assert!(alpha.still_picture);
    assert_eq!((alpha.width, alpha.height), (w, h));
    assert!(!alpha.high_bit_depth);
    assert_eq!(alpha.colour, Colour::Monochrome { full_range: true });
}

/// Each speed's filter choices show in the sequence header: above quality
/// 55, CDEF runs up to speed 9 and loop restoration up to speed 8; at 55
/// or below neither runs. A side under 32 pixels turns both off.
#[test]
fn speed_and_quality_choose_the_loop_filters() {
    let (w, h) = (64, 48);
    let rgba = test_card(w, h, 2);
    let cases = [
        // (speed, quality, CDEF, loop restoration)
        (8, 85, true, true),
        (9, 85, true, false),
        (10, 85, false, false),
        (4, 40, false, false),
        (10, 40, false, false),
    ];
    for (speed, quality, cdef, restoration) in cases {
        let file = pool(1).install(|| encode_rgba8(&rgba, w, h, speed, quality, None).unwrap());
        let seq = sequence(&item_bytes(&file, COLOR_ID));
        assert_eq!(
            (seq.cdef, seq.restoration),
            (cdef, restoration),
            "speed {speed} quality {quality}"
        );
    }
    let small = test_card(31, 48, 2);
    let file = pool(1).install(|| encode_rgba8(&small, 31, 48, 8, 85, None).unwrap());
    let seq = sequence(&item_bytes(&file, COLOR_ID));
    assert_eq!((seq.cdef, seq.restoration), (false, false));
}

/// A higher quality gives a lower base quantizer, a larger file and a
/// closer picture.
#[test]
fn quality_lowers_the_quantizer() {
    let (w, h) = (96, 64);
    let rgba = test_card(w, h, 6);
    let encoded: Vec<_> = [20, 40, 60, 80, 95]
        .into_iter()
        .map(|quality| {
            let file = pool(1).install(|| encode_rgba8(&rgba, w, h, 8, quality, None).unwrap());
            let header = frame_header(&item_bytes(&file, COLOR_ID));
            let psnr = colour_psnr(&rgba, &decode(&file).rgba, |_| true);
            (quality, header.base_q_idx, file.len(), psnr)
        })
        .collect();
    for pair in encoded.windows(2) {
        let ((low, low_q, low_len, low_psnr), (high, high_q, high_len, high_psnr)) =
            (pair[0], pair[1]);
        assert!(
            high_q < low_q,
            "quality {high} quantizer {high_q} vs {low} {low_q}"
        );
        assert!(
            high_len > low_len,
            "quality {high} is {high_len} bytes vs {low} {low_len}"
        );
        assert!(
            high_psnr > low_psnr,
            "quality {high} {high_psnr:.2} dB vs {low} {low_psnr:.2}"
        );
    }
}

/// The quantizer each quality maps to: the production qualities (80 for
/// backgrounds, 85 for everything else), each end of the scale, and both
/// sides of the mapping's breakpoints at 82 and 25.
#[test]
fn quality_maps_to_these_quantizers() {
    let cases: [(u8, u8); 9] = [
        (100, 0),
        (85, 99),
        (82, 119),
        (81, 120),
        (80, 121),
        (55, 153),
        (26, 190),
        (25, 191),
        (1, 252),
    ];
    for (quality, quantizer) in cases {
        assert_eq!(
            quality_to_quantizer(f32::from(quality)),
            quantizer,
            "quality {quality}"
        );
    }
}

/// The base quantizer index each production encode writes for this card:
/// posters at speed 4 and masters at speed 6 (both quality 85), backgrounds
/// at speed 7, quality 80. It is lower than the configured quantizer
/// because rav1e lowers a key frame's quantizer and, under psychovisual
/// tuning, scales it by the picture's activity; speed does not change it.
#[test]
fn production_encodes_write_these_base_quantizers() {
    let (w, h) = (96, 64);
    let rgba = test_card(w, h, 12);
    let cases: [(u8, u8, u8, u32); 3] = [(4, 85, 99, 68), (6, 85, 99, 68), (7, 80, 121, 97)];
    for (speed, quality, quantizer, base_q_idx) in cases {
        assert_eq!(quality_to_quantizer(f32::from(quality)), quantizer);
        let file = pool(1).install(|| encode_rgba8(&rgba, w, h, speed, quality, None).unwrap());
        assert_eq!(
            frame_header(&item_bytes(&file, COLOR_ID)).base_q_idx,
            base_q_idx,
            "speed {speed} quality {quality}"
        );
    }
}

/// Every field of a [`SpeedSettings`], by name, as its debug text.
fn settings_fields(s: &SpeedSettings) -> Vec<(&'static str, String)> {
    vec![
        ("multiref", format!("{:?}", s.multiref)),
        ("fast_deblock", format!("{:?}", s.fast_deblock)),
        (
            "rdo_lookahead_frames",
            format!("{:?}", s.rdo_lookahead_frames),
        ),
        (
            "scene_detection_mode",
            format!("{:?}", s.scene_detection_mode),
        ),
        ("cdef", format!("{:?}", s.cdef)),
        ("lrf", format!("{:?}", s.lrf)),
        ("lru_on_skip", format!("{:?}", s.lru_on_skip)),
        ("sgr_complexity", format!("{:?}", s.sgr_complexity)),
        ("segmentation", format!("{:?}", s.segmentation)),
        (
            "encode_bottomup",
            format!("{:?}", s.partition.encode_bottomup),
        ),
        (
            "non_square_partition_max_threshold",
            format!("{:?}", s.partition.non_square_partition_max_threshold),
        ),
        (
            "partition_range",
            format!("{:?}", s.partition.partition_range),
        ),
        (
            "reduced_tx_set",
            format!("{:?}", s.transform.reduced_tx_set),
        ),
        (
            "tx_domain_distortion",
            format!("{:?}", s.transform.tx_domain_distortion),
        ),
        (
            "tx_domain_rate",
            format!("{:?}", s.transform.tx_domain_rate),
        ),
        (
            "rdo_tx_decision",
            format!("{:?}", s.transform.rdo_tx_decision),
        ),
        (
            "enable_inter_tx_split",
            format!("{:?}", s.transform.enable_inter_tx_split),
        ),
        (
            "prediction_modes",
            format!("{:?}", s.prediction.prediction_modes),
        ),
        (
            "fine_directional_intra",
            format!("{:?}", s.prediction.fine_directional_intra),
        ),
        ("use_satd_subpel", format!("{:?}", s.motion.use_satd_subpel)),
        (
            "include_near_mvs",
            format!("{:?}", s.motion.include_near_mvs),
        ),
        (
            "me_allow_full_search",
            format!("{:?}", s.motion.me_allow_full_search),
        ),
    ]
}

/// The encoder settings of each production speed at its quality, field by
/// field, and the smallest tile side each allows. Any change to a
/// per-speed setting changes the output, so it must change this table too.
#[test]
fn production_speeds_use_these_settings() {
    let cases: [(u8, u8, usize, [&str; 22]); 3] = [
        (
            4,
            85,
            256,
            [
                "false",
                "false",
                "1",
                "None",
                "true",
                "true",
                "false",
                "Reduced",
                "Simple",
                "false",
                "BLOCK_8X8",
                "PartitionRange { min: BLOCK_4X4, max: BLOCK_16X16 }",
                "true",
                "true",
                "false",
                "true",
                "false",
                "Simple",
                "true",
                "false",
                "false",
                "true",
            ],
        ),
        (
            6,
            85,
            128,
            [
                "false",
                "false",
                "1",
                "None",
                "true",
                "true",
                "false",
                "Reduced",
                "Simple",
                "false",
                "BLOCK_8X8",
                "PartitionRange { min: BLOCK_8X8, max: BLOCK_16X16 }",
                "false",
                "true",
                "false",
                "false",
                "false",
                "Simple",
                "true",
                "false",
                "false",
                "false",
            ],
        ),
        (
            7,
            80,
            128,
            [
                "false",
                "true",
                "1",
                "None",
                "true",
                "true",
                "false",
                "Reduced",
                "Simple",
                "false",
                "BLOCK_8X8",
                "PartitionRange { min: BLOCK_8X8, max: BLOCK_16X16 }",
                "false",
                "true",
                "false",
                "false",
                "false",
                "Simple",
                "false",
                "false",
                "false",
                "false",
            ],
        ),
    ];
    for (speed, quality, min_tile, expected) in cases {
        let (settings, tile) = speed_settings(speed, quality_to_quantizer(f32::from(quality)));
        assert_eq!(tile, min_tile, "speed {speed} quality {quality}");
        let fields = settings_fields(&settings);
        assert_eq!(fields.len(), expected.len());
        for ((name, got), want) in fields.iter().zip(expected) {
            assert_eq!(got, want, "{name} at speed {speed} quality {quality}");
        }
    }
}

/// The frame header records the tile layout [`picture_tiles`] chose, for
/// the colour and the alpha item alike.
#[test]
fn frame_headers_record_the_picture_tiles() {
    let cases = [
        (250, 375, 10, 60, 1),
        (520, 780, 7, 75, 4),
        (1000, 1500, 10, 60, 16),
    ];
    for (w, h, speed, quality, tiles) in cases {
        assert_eq!(picture_tiles(w, h, speed, quality), tiles);
        let rgba = translucent_card(w, h, 8, Alpha::Veil);
        let file = pool(4).install(|| encode_rgba8(&rgba, w, h, speed, quality, None).unwrap());
        for id in [COLOR_ID, ALPHA_ID] {
            let header = frame_header(&item_bytes(&file, id));
            assert_eq!(
                header.tile_cols * header.tile_rows,
                tiles as u32,
                "{w}x{h} item {id}: {header:?}"
            );
        }
    }
}

/// Alpha shapes that reach each branch of the colour clean-up.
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
                    if (x * 7 + y * 13 + seed).is_multiple_of(11) {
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

/// The largest single and mean alpha error a translucent card decodes back
/// with at each quality used below. The sawtooth and speckled cards are
/// harder than any real poster's alpha; a card of a few pixels has a
/// larger mean at quality 60.
fn most_alpha_error(quality: u8, few_pixels: bool) -> (u8, f64) {
    match (quality, few_pixels) {
        (85, _) => (24, 3.5),
        (60, false) => (72, 8.0),
        (60, true) => (32, 18.0),
        _ => unreachable!("no bound for quality {quality}"),
    }
}

#[test]
fn translucent_images_keep_their_alpha() {
    let shapes = [
        Alpha::SoftDisc,
        Alpha::HardHoles,
        Alpha::Veil,
        Alpha::Speckle,
    ];
    let sizes = [(1, 1), (1, 9), (9, 1), (2, 2), (37, 53), (200, 300)];
    for (speed, quality) in [(4, 85), (10, 60)] {
        for (seed, (w, h)) in sizes.into_iter().enumerate() {
            for shape in shapes {
                let rgba = translucent_card(w, h, seed as u32 + 3, shape);
                let one =
                    pool(1).install(|| encode_rgba8(&rgba, w, h, speed, quality, None).unwrap());
                let four =
                    pool(4).install(|| encode_rgba8(&rgba, w, h, speed, quality, None).unwrap());
                let case = format!("{shape:?} {w}x{h} s{speed} q{quality}");
                assert!(one == four, "the pool size changed the bytes, {case}");
                let opaque = rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255);
                let decoded = decode(&one);
                assert_eq!((decoded.width, decoded.height), (w, h), "{case}");
                assert_eq!(decoded.has_alpha, !opaque, "{case}");
                let items = iloc_items(child(&boxes(&child(&boxes(&one), b"meta")[4..]), b"iloc"));
                let ids: Vec<_> = items.iter().map(|(id, _)| *id).collect();
                if opaque {
                    assert_eq!(ids, [COLOR_ID], "{case}");
                    continue;
                }
                assert_eq!(ids, [ALPHA_ID, COLOR_ID], "{case}");
                let (most, mean) = alpha_error(&rgba, &decoded.rgba);
                // The colour under a transparent pixel is cleaned on purpose,
                // so only opaque pixels are held to the source colour.
                let psnr = colour_psnr(&rgba, &decoded.rgba, |px| px[3] == 255);
                let few_pixels = w * h <= 4;
                let (most_bound, mean_bound) = most_alpha_error(quality, few_pixels);
                assert!(
                    most <= most_bound && mean <= mean_bound,
                    "alpha off by up to {most}, {mean:.3} on average, {case}"
                );
                assert!(
                    psnr >= least_psnr(quality, few_pixels),
                    "PSNR {psnr:.2} dB, {case}"
                );
            }
        }
    }
}

/// A file with Exif and alpha holds three items: Exif, alpha and colour in
/// `iloc` and `mdat`; colour, Exif and alpha in `iinf`; the Exif item
/// describes the colour item and the alpha item is its auxiliary.
#[test]
fn exif_and_alpha_items_sit_together() {
    let (w, h) = (64, 96);
    let rgba = translucent_card(w, h, 5, Alpha::SoftDisc);
    let tiff = description_tiff(b"synthetic");
    let file = pool(2).install(|| encode_rgba8(&rgba, w, h, 4, 85, Some(&tiff)).unwrap());
    let top = boxes(&file);
    let meta = boxes(&child(&top, b"meta")[4..]);
    let ids: Vec<_> = iloc_items(child(&meta, b"iloc"))
        .iter()
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(ids, [EXIF_ID, ALPHA_ID, COLOR_ID]);
    let iinf = child(&meta, b"iinf");
    let infes: Vec<_> = boxes(&iinf[6..])
        .iter()
        .map(|(_, b)| (be16(b, 4), b[8..12].to_vec()))
        .collect();
    assert_eq!(
        infes,
        [
            (COLOR_ID, b"av01".to_vec()),
            (EXIF_ID, b"Exif".to_vec()),
            (ALPHA_ID, b"av01".to_vec()),
        ]
    );
    let refs: Vec<_> = boxes(&child(&meta, b"iref")[4..])
        .iter()
        .map(|(kind, b)| (*kind, be16(b, 0), be16(b, 2), be16(b, 4)))
        .collect();
    assert_eq!(
        refs,
        [
            (*b"cdsc", EXIF_ID, 1, COLOR_ID),
            (*b"auxl", ALPHA_ID, 1, COLOR_ID),
        ]
    );
    assert_eq!(&item_bytes(&file, EXIF_ID)[4..], tiff);
    let decoded = decode(&file);
    assert!(decoded.has_alpha);
    assert_eq!((decoded.width, decoded.height), (w, h));
}

/// The colour clean-up, run on its own: the streamed rows equal the
/// whole-image passes, written out here as a plain reference.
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

/// The colour clean-up as whole-image passes, as RGB.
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

/// The range a colour value may move to at a given alpha and still
/// premultiply to the same stored value.
#[test]
fn premultiplied_ranges_keep_the_premultiplied_value() {
    assert_eq!((100, 100), premultiplied_minmax(100, 255));
    assert_eq!((78, 100), premultiplied_minmax(100, 10));
    assert_eq!((8, 119), premultiplied_minmax(100, 2));
    assert_eq!((16, 239), premultiplied_minmax(100, 1));
    assert_eq!((15, 255), premultiplied_minmax(255, 1));
}

/// A TIFF block is stored behind a zero offset to its header, and an item
/// that is already framed that way is stored as given.
#[test]
fn exif_item_carries_the_tiff_block() {
    let (w, h) = (90, 135);
    let rgba = test_card(w, h, 3);
    let tiff = description_tiff(b"scryer-overlay:v1:0123abcd");
    let direct = pool(2).install(|| encode_rgba8(&rgba, w, h, 4, 85, Some(&tiff)).unwrap());
    let decoded = decode(&direct);
    assert_eq!((decoded.width, decoded.height), (w, h));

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
        // The smallest tile area caps it: 1000x1500 at speed 4 holds 22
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
    let header = frame_header(&item_bytes(&one, COLOR_ID));
    assert_eq!(
        header.tile_cols * header.tile_rows,
        4,
        "the encode used the picture's tiles"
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
}
