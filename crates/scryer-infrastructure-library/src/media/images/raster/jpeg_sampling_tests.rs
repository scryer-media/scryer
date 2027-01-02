use super::*;
use crate::media::images::raster;
use crate::media::images::raster::jpeg::decode_jpeg;

/// Frame coding a synthetic JPEG uses.
#[derive(Clone, Copy, Debug)]
enum Coding {
    Baseline,
    /// Progressive: an interleaved DC scan, then a scan of each component's
    /// other coefficients, which are all zero. Without those a decoder may
    /// smooth the picture, as libjpeg does.
    Progressive,
}

/// Builds a small JPEG with the given `(h, v)` sampling factor per component.
/// Every block holds only a DC value, which varies by block and component,
/// so each component decodes to a patterned plane at its own resolution.
/// Four-component images carry an Adobe marker selecting CMYK, or YCCK when
/// `ycck` is set.
fn synthetic_jpeg(width: u16, height: u16, sampling: &[(u8, u8)], coding: Coding) -> Vec<u8> {
    synthetic_jpeg_with_transform(width, height, sampling, coding, false)
}

fn synthetic_jpeg_with_transform(
    width: u16,
    height: u16,
    sampling: &[(u8, u8)],
    coding: Coding,
    ycck: bool,
) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8];
    if sampling.len() == 4 {
        out.extend_from_slice(&[0xFF, 0xEE, 0x00, 0x0E]);
        out.extend_from_slice(b"Adobe");
        out.extend_from_slice(&[0x00, 0x64, 0x00, 0x00, 0x00, 0x00, u8::from(ycck) * 2]);
    }
    // One quantisation table of ones.
    out.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    out.extend_from_slice(&[1; 64]);
    out.extend_from_slice(&frame_header(width, height, sampling, coding));
    out.extend_from_slice(&huffman_table(0x00, &DC_BITS, &DC_VALUES));
    out.extend_from_slice(&huffman_table(0x10, &AC_BITS, &AC_VALUES));
    let count = sampling.len() as u8;
    out.extend_from_slice(&[0xFF, 0xDA, 0x00, 6 + 2 * count, count]);
    for id in 1..=count {
        out.extend_from_slice(&[id, 0x00]);
    }
    let spectral_end = if matches!(coding, Coding::Baseline) {
        63
    } else {
        0
    };
    out.extend_from_slice(&[0x00, spectral_end, 0x00]);
    out.extend_from_slice(&entropy_data(width, height, sampling, coding));
    if matches!(coding, Coding::Progressive) {
        for (id, &factors) in (1..=count).zip(sampling) {
            out.extend_from_slice(&[0xFF, 0xDA, 0x00, 8, 1, id, 0x00, 1, 63, 0x00]);
            out.extend_from_slice(&zero_scan(width, height, sampling, factors));
        }
    }
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
}

/// A scan of one component whose every block ends at once: the blocks its
/// own samples fill, not those that pad a whole MCU.
fn zero_scan(width: u16, height: u16, sampling: &[(u8, u8)], (h, v): (u8, u8)) -> Vec<u8> {
    let blocks = |side: u16, factor: u8, largest: Option<u8>| {
        (u32::from(side) * u32::from(factor))
            .div_ceil(u32::from(largest.unwrap_or(factor)))
            .div_ceil(8)
    };
    let across = blocks(width, h, sampling.iter().map(|s| s.0).max());
    let down = blocks(height, v, sampling.iter().map(|s| s.1).max());
    let (_, code, len) = huffman_codes(&AC_BITS, &AC_VALUES)[0];
    let mut bits = BitWriter::default();
    for _ in 0..across * down {
        bits.put(u32::from(code), len);
    }
    bits.finish()
}

fn frame_header(width: u16, height: u16, sampling: &[(u8, u8)], coding: Coding) -> Vec<u8> {
    let marker = match coding {
        Coding::Baseline => 0xC0,
        Coding::Progressive => 0xC2,
    };
    let count = sampling.len() as u8;
    let mut out = vec![0xFF, marker, 0x00, 8 + 3 * count, 8];
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&width.to_be_bytes());
    out.push(count);
    for (id, (h, v)) in (1..).zip(sampling) {
        out.extend_from_slice(&[id, (h << 4) | v, 0x00]);
    }
    out
}

/// Standard luminance DC table (ITU T.81 K.3).
const DC_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
const DC_VALUES: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
/// AC table holding end-of-block and one unused symbol.
const AC_BITS: [u8; 16] = [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const AC_VALUES: [u8; 2] = [0x00, 0x01];

fn huffman_table(class_and_id: u8, bits: &[u8; 16], values: &[u8]) -> Vec<u8> {
    let length = (2 + 1 + 16 + values.len()) as u16;
    let mut out = vec![0xFF, 0xC4];
    out.extend_from_slice(&length.to_be_bytes());
    out.push(class_and_id);
    out.extend_from_slice(bits);
    out.extend_from_slice(values);
    out
}

/// Canonical Huffman code and length for each symbol of a table.
fn huffman_codes(bits: &[u8; 16], values: &[u8]) -> Vec<(u8, u16, u8)> {
    let mut codes = Vec::new();
    let mut code = 0u16;
    let mut symbols = values.iter();
    for (index, &count) in bits.iter().enumerate() {
        for _ in 0..count {
            codes.push((*symbols.next().unwrap(), code, index as u8 + 1));
            code += 1;
        }
        code <<= 1;
    }
    codes
}

#[derive(Default)]
struct BitWriter {
    out: Vec<u8>,
    acc: u32,
    used: u8,
}

impl BitWriter {
    fn put(&mut self, value: u32, len: u8) {
        for shift in (0..len).rev() {
            self.acc = (self.acc << 1) | ((value >> shift) & 1);
            self.used += 1;
            if self.used == 8 {
                let byte = self.acc as u8;
                self.out.push(byte);
                if byte == 0xFF {
                    self.out.push(0x00);
                }
                self.acc = 0;
                self.used = 0;
            }
        }
    }

    fn finish(mut self) -> Vec<u8> {
        while self.used != 0 {
            self.put(1, 1);
        }
        self.out
    }
}

fn entropy_data(width: u16, height: u16, sampling: &[(u8, u8)], coding: Coding) -> Vec<u8> {
    let dc_codes = huffman_codes(&DC_BITS, &DC_VALUES);
    let eob = huffman_codes(&AC_BITS, &AC_VALUES)[0];
    let h_max = sampling.iter().map(|s| s.0).max().unwrap();
    let v_max = sampling.iter().map(|s| s.1).max().unwrap();
    let (mcus_x, mcus_y) = if sampling.len() == 1 {
        // A single-component scan is not interleaved: one block per unit.
        (width.div_ceil(8), height.div_ceil(8))
    } else {
        (
            width.div_ceil(8 * u16::from(h_max)),
            height.div_ceil(8 * u16::from(v_max)),
        )
    };
    let mut previous = vec![0i32; sampling.len()];
    let mut bits = BitWriter::default();
    for mcu_y in 0..u32::from(mcus_y) {
        for mcu_x in 0..u32::from(mcus_x) {
            for (component, &(h, v)) in sampling.iter().enumerate() {
                let (h, v) = if sampling.len() == 1 { (1, 1) } else { (h, v) };
                for block_y in 0..u32::from(v) {
                    for block_x in 0..u32::from(h) {
                        let x = mcu_x * u32::from(h) + block_x;
                        let y = mcu_y * u32::from(v) + block_y;
                        let level = ((x * 37 + y * 91 + component as u32 * 53) % 160) as i32;
                        let dc = (level - 80) * 8;
                        let diff = dc - previous[component];
                        previous[component] = dc;
                        let category = (32 - diff.unsigned_abs().leading_zeros()) as u8;
                        let (_, code, len) = dc_codes[usize::from(category)];
                        bits.put(u32::from(code), len);
                        let magnitude = if diff < 0 { diff - 1 } else { diff };
                        bits.put(magnitude as u32 & ((1 << category) - 1), category);
                        if matches!(coding, Coding::Baseline) {
                            bits.put(u32::from(eob.1), eob.2);
                        }
                    }
                }
            }
        }
    }
    bits.finish()
}

/// Layouts the decoder handles in both codings. Each must still decode, to
/// the same pixels as a direct decode.
const SUPPORTED: &[(&str, &[(u8, u8)])] = &[
    ("greyscale", &[(1, 1)]),
    ("4:4:4", &[(1, 1), (1, 1), (1, 1)]),
    ("4:2:2", &[(2, 1), (1, 1), (1, 1)]),
    ("4:2:0", &[(2, 2), (1, 1), (1, 1)]),
    ("4:4:0", &[(1, 2), (1, 1), (1, 1)]),
    ("4:1:1", &[(4, 1), (1, 1), (1, 1)]),
    ("4:2:0 with 4:2:2 chroma", &[(2, 2), (2, 1), (1, 1)]),
    ("cmyk", &[(1, 1), (1, 1), (1, 1), (1, 1)]),
    ("chroma only vertically finer", &[(1, 1), (1, 2), (1, 1)]),
    ("luma 2x1 with chroma 1x2", &[(2, 1), (1, 2), (1, 1)]),
];

/// Layouts where a later component is horizontally finer than the first,
/// by a factor of two or four. Neither coding is refused ahead of the
/// decoder; each progressive frame decodes as its baseline frame does.
const FINER_ACROSS: &[(&str, &[(u8, u8)])] = &[
    ("chroma 2x2 over luma 1x1", &[(1, 1), (2, 2), (1, 1)]),
    ("last 2x2 over luma 1x1", &[(1, 1), (1, 1), (2, 2)]),
    ("chroma 2x1 over luma 1x1", &[(1, 1), (2, 1), (1, 1)]),
    ("luma 1x2 with chroma 2x1", &[(1, 2), (2, 1), (1, 1)]),
    ("chroma 4x1 over luma 2x2", &[(2, 2), (4, 1), (1, 1)]),
    ("cmyk with black 2x2", &[(1, 1), (1, 1), (1, 1), (2, 2)]),
];

/// Layouts where a later component is sampled three across, finer than the
/// first. Progressive frames of these are refused ahead of the decoder, which
/// would read them as it does the baseline ones.
const THREE_ACROSS: &[(&str, &[(u8, u8)])] = &[
    ("chroma 3x1 over luma 1x1", &[(1, 1), (3, 1), (1, 1)]),
    ("chroma 3x2 over luma 1x1", &[(1, 1), (3, 2), (1, 1)]),
    ("last 3x1 over luma 1x1", &[(1, 1), (1, 1), (3, 1)]),
];

/// The layout the header-walk tests use as the refused one.
const REFUSED: &[(u8, u8)] = &[(1, 1), (3, 1), (1, 1)];

const SIZES: &[(u16, u16)] = &[(16, 16), (37, 29), (7, 9)];
/// Both ways of decoding a progressive JPEG's rows.
const PROGRESSIVE_ROWS: [raster::jpeg::ProgressiveRows; 2] = [
    raster::jpeg::ProgressiveRows::Banded,
    raster::jpeg::ProgressiveRows::WholePlanes,
];

/// A progressive JPEG large enough for the decoder to take bands gives the
/// same rows and the same resize either way, and is refused as truncated
/// either way when cut short.
#[test]
fn banded_and_whole_plane_progressive_rows_agree() {
    let jpeg = synthetic_jpeg(1280, 960, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive);
    let (width, height, rgb) = raster::jpeg::decode_jpeg_rgb(&jpeg, u64::MAX).unwrap();
    let sizes = [(width / 4, height / 4), (97, 73)];
    let mut resized = Vec::new();
    for progressive in PROGRESSIVE_ROWS {
        let mut rows = Vec::new();
        let size = raster::jpeg::decode_jpeg_rows(&jpeg, u64::MAX, progressive, |row| {
            rows.extend_from_slice(row);
            Ok(())
        })
        .unwrap();
        assert_eq!(size, (width, height), "{progressive:?}");
        assert!(
            rows == rgb,
            "{progressive:?} rows differ from the whole decode"
        );
        resized
            .push(raster::jpeg::resize_jpeg_rows(&jpeg, u64::MAX, progressive, 1, &sizes).unwrap());
        let sos = jpeg.windows(2).position(|m| m == [0xFF, 0xDA]).unwrap();
        for cut in [sos + 40, (sos + jpeg.len()) / 2, jpeg.len() - 3] {
            assert_eq!(
                raster::jpeg::decode_jpeg_rows(&jpeg[..cut], u64::MAX, progressive, |_| Ok(()))
                    .err(),
                Some(ImageError::JpegTruncated),
                "{progressive:?} cut at {cut}"
            );
        }
    }
    assert!(
        resized[0] == resized[1],
        "banded and whole-plane resizes differ"
    );
}

fn assert_refused(bytes: &[u8], label: &str) {
    let refused =
        refuse_unsupported_jpeg_sampling(bytes).expect_err(&format!("{label} must be refused"));
    assert_eq!(refused, ImageError::JpegSamplingUnsupported, "{label}");
}

fn assert_decodes_like_a_direct_decode(jpeg: &[u8], width: u16, height: u16, label: &str) {
    refuse_unsupported_jpeg_sampling(jpeg)
        .unwrap_or_else(|error| panic!("{label} refused: {error}"));
    let direct = crate::test_jpeg::load(jpeg)
        .unwrap_or_else(|error| panic!("{label} direct decode: {error}"))
        .to_rgba8();
    let decoded = decode_jpeg(jpeg, u64::MAX)
        .unwrap_or_else(|error| panic!("{label} guarded decode: {error}"));
    assert_eq!(
        (decoded.width(), decoded.height()),
        (u32::from(width), u32::from(height)),
        "{label}"
    );
    assert!(
        decoded.as_bytes() == direct.as_raw(),
        "{label} pixels differ"
    );
}

#[test]
fn supported_layouts_decode_to_the_same_pixels_as_a_direct_decode() {
    for &(label, sampling) in SUPPORTED {
        for coding in [Coding::Baseline, Coding::Progressive] {
            for &(width, height) in SIZES {
                let jpeg = synthetic_jpeg(width, height, sampling, coding);
                let label = format!("{label} {coding:?} {width}x{height}");
                assert_decodes_like_a_direct_decode(&jpeg, width, height, &label);
            }
        }
    }
}

/// Frames finer across than their first component, by two or four, pass
/// the guard in both codings, and a progressive frame decodes to exactly
/// its baseline frame's pixels.
#[test]
fn frames_finer_across_by_two_or_four_decode_as_their_baseline_frames() {
    for &(label, sampling) in FINER_ACROSS {
        for &(width, height) in SIZES {
            let label = format!("{label} {width}x{height}");
            let baseline = synthetic_jpeg(width, height, sampling, Coding::Baseline);
            let progressive = synthetic_jpeg(width, height, sampling, Coding::Progressive);
            for jpeg in [&baseline, &progressive] {
                refuse_unsupported_jpeg_sampling(jpeg)
                    .unwrap_or_else(|error| panic!("{label} refused: {error}"));
            }
            let decoded = [&baseline, &progressive].map(|jpeg| decode_jpeg(jpeg, u64::MAX));
            let rows = [&baseline, &progressive].map(|jpeg| {
                let mut rows = Vec::new();
                raster::jpeg::decode_jpeg_rows(
                    jpeg,
                    u64::MAX,
                    raster::jpeg::ProgressiveRows::Banded,
                    |row| {
                        rows.extend_from_slice(row);
                        Ok(())
                    },
                )
                .map(|_| rows)
            });
            let [baseline, progressive] =
                decoded.map(|d| d.unwrap_or_else(|error| panic!("{label}: {error}")));
            assert_eq!(
                (baseline.width(), baseline.height()),
                (u32::from(width), u32::from(height)),
                "{label}"
            );
            assert!(baseline == progressive, "{label} progressive pixels differ");
            let [baseline_rows, progressive_rows] = rows.map(Result::unwrap);
            assert!(baseline_rows == progressive_rows, "{label} rows differ");
        }
    }
}

/// A four-component JPEG decodes straight to RGBA as its RGB decode with
/// opaque alpha added, CMYK and YCCK, in both codings.
#[test]
fn four_component_jpegs_decode_to_their_rgb_with_opaque_alpha() {
    for coding in [Coding::Baseline, Coding::Progressive] {
        for (label, sampling, ycck) in [
            ("cmyk", &[(1u8, 1u8), (1, 1), (1, 1), (1, 1)][..], false),
            ("cmyk 2x2", &[(2, 2), (1, 1), (1, 1), (1, 1)], false),
            ("ycck", &[(2, 2), (1, 1), (1, 1), (2, 2)], true),
        ] {
            let jpeg = synthetic_jpeg_with_transform(37, 29, sampling, coding, ycck);
            let rgba = decode_jpeg(&jpeg, u64::MAX).unwrap();
            let (_, _, rgb) = raster::jpeg::decode_jpeg_rgb(&jpeg, u64::MAX).unwrap();
            let spread: Vec<u8> = rgb
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect();
            assert!(rgba.as_bytes() == spread, "{label} {coding:?}");
        }
    }
}

#[test]
fn ycck_decodes_to_the_same_pixels_as_a_direct_decode() {
    let sampling = [(2, 2), (1, 1), (1, 1), (2, 2)];
    for coding in [Coding::Baseline, Coding::Progressive] {
        let jpeg = synthetic_jpeg_with_transform(37, 29, &sampling, coding, true);
        let direct = crate::test_jpeg::load(&jpeg).unwrap().to_rgba8();
        assert!(
            decode_jpeg(&jpeg, u64::MAX).unwrap().as_bytes() == direct.as_raw(),
            "{coding:?}"
        );
    }
}

/// Progressive frames with a later component three across are refused
/// before decoding by every decode. Baseline frames of them pass the guard and
/// decode, as a first component three across does in either coding. Factors
/// that do not divide the largest one are refused by the decoder.
#[test]
fn only_progressive_frames_three_across_a_later_component_are_refused() {
    for &(label, sampling) in THREE_ACROSS {
        for &(width, height) in SIZES {
            let progressive = synthetic_jpeg(width, height, sampling, Coding::Progressive);
            let label = format!("{label} {width}x{height}");
            assert_refused(&progressive, &label);
            for refused in [
                decode_jpeg(&progressive, u64::MAX).err(),
                raster::jpeg::decode_jpeg_rgb(&progressive, u64::MAX).err(),
                raster::jpeg::decode_jpeg_rows(
                    &progressive,
                    u64::MAX,
                    raster::jpeg::ProgressiveRows::Banded,
                    |_| Ok(()),
                )
                .err(),
                raster::proxy::upright_jpeg(&progressive, 4, raster::jpeg::ProgressiveRows::Banded)
                    .err(),
            ] {
                assert_eq!(
                    refused,
                    Some(ImageError::JpegSamplingUnsupported),
                    "{label}"
                );
            }
            let baseline = synthetic_jpeg(width, height, sampling, Coding::Baseline);
            assert!(
                refuse_unsupported_jpeg_sampling(&baseline).is_ok(),
                "{label}"
            );
            let decoded = decode_jpeg(&baseline, u64::MAX)
                .unwrap_or_else(|error| panic!("{label} baseline: {error}"));
            assert_eq!(
                (decoded.width(), decoded.height()),
                (u32::from(width), u32::from(height)),
                "{label} baseline"
            );
        }
    }
    let [baseline, progressive] = [Coding::Baseline, Coding::Progressive].map(|coding| {
        let jpeg = synthetic_jpeg(37, 29, &[(3, 1), (1, 1), (1, 1)], coding);
        decode_jpeg(&jpeg, u64::MAX).unwrap_or_else(|error| panic!("luma 3x1 {coding:?}: {error}"))
    });
    assert!(baseline == progressive, "luma 3x1 pixels differ");
    let uneven = synthetic_jpeg(37, 29, &[(3, 1), (2, 1), (1, 1)], Coding::Baseline);
    let refused = decode_jpeg(&uneven, u64::MAX).err();
    assert!(
        matches!(refused, Some(ImageError::DecodeFailed(_))),
        "chroma 2x1 under luma 3x1: {refused:?}"
    );
}

#[test]
fn hostile_header_bytes_never_panic_the_guard() {
    let jpeg = synthetic_jpeg(7, 9, REFUSED, Coding::Progressive);
    let header_end = jpeg
        .windows(2)
        .position(|pair| pair == [0xFF, 0xDA])
        .unwrap()
        + 2;
    for end in 0..=jpeg.len() {
        let _ = refuse_unsupported_jpeg_sampling(&jpeg[..end]);
    }
    let mut mutated = jpeg.clone();
    for at in 0..header_end {
        for value in 0..=u8::MAX {
            mutated[at] = value;
            let _ = refuse_unsupported_jpeg_sampling(&mutated);
            let _ = refuse_unsupported_jpeg_sampling(&mutated[..=at]);
        }
        mutated[at] = jpeg[at];
    }
}

/// Dimensions the decoder reads from the stream's frame header, which shows
/// it walked to the same frame header as the guard. The decoder refuses the
/// [`REFUSED`] sampling itself once it reads that header, so the header's
/// sampling bytes are first swapped for 4:2:0 ones of the same length; every
/// byte the walk passes over stays as it was.
fn decoder_dimensions(bytes: &[u8]) -> (u32, u32) {
    let refused = frame_header(7, 9, REFUSED, Coding::Progressive);
    let supported = frame_header(7, 9, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive);
    let at = bytes
        .windows(refused.len())
        .position(|window| window == refused)
        .expect("the refused frame header");
    let swapped = [&bytes[..at], &supported, &bytes[at + refused.len()..]].concat();
    crate::test_jpeg::dimensions(&swapped)
}

/// Inserts `bytes` in front of the frame header.
fn insert_before_frame(jpeg: &[u8], bytes: &[u8]) -> Vec<u8> {
    let frame = jpeg
        .windows(2)
        .position(|pair| pair == [0xFF, 0xC2] || pair == [0xFF, 0xC0])
        .unwrap();
    [&jpeg[..frame], bytes, &jpeg[frame..]].concat()
}

#[test]
fn fill_bytes_and_stray_bytes_before_the_frame_are_walked_like_the_decoder() {
    let jpeg = synthetic_jpeg(7, 9, REFUSED, Coding::Progressive);
    for padding in [&[0xFF, 0xFF][..], &[0x12, 0x34, 0xFF, 0x00], &[0xFF]] {
        let padded = insert_before_frame(&jpeg, padding);
        assert_eq!(decoder_dimensions(&padded), (7, 9), "{padding:02X?}");
        assert_refused(&padded, &format!("{padding:02X?}"));
    }
}

#[test]
fn a_six_byte_app0_is_walked_by_its_length_like_the_decoder() {
    const SIX_BYTE_APP0: [u8; 8] = [0xFF, 0xE0, 0x00, 0x06, 0x4A, 0x46, 0x49, 0x46];
    let jpeg = synthetic_jpeg(7, 9, REFUSED, Coding::Progressive);

    // The frame header follows the segment directly: the decoder reads it, so
    // the guard must too. A walk one byte longer would take the frame's 0xFF
    // as segment data and let the layout through.
    let direct = insert_before_frame(&jpeg, &SIX_BYTE_APP0);
    assert_eq!(decoder_dimensions(&direct), (7, 9));
    assert_refused(&direct, "frame after a six-byte APP0");

    // An APP1 after the segment whose length runs past the frame header hides
    // the frame from the decoder, which then finds none. The guard walks the
    // same bytes and leaves the stream for the decoder to refuse.
    let frame_end = jpeg
        .windows(2)
        .position(|pair| pair == [0xFF, 0xC2])
        .unwrap()
        + 2
        + 17;
    let app1_span = (frame_end + 4) as u16;
    let mut prefix = SIX_BYTE_APP0.to_vec();
    prefix.extend_from_slice(&[0xFF, 0xE1]);
    prefix.extend_from_slice(&app1_span.to_be_bytes());
    let hidden = [&jpeg[..2], &prefix, &jpeg[2..]].concat();
    assert!(jpeg_turbo::read(&hidden, jpeg_turbo::DecodeLimits::new(u64::MAX)).is_err());
    assert_eq!(refuse_unsupported_jpeg_sampling(&hidden), Ok(()));
}

#[test]
fn segments_before_the_frame_are_skipped_by_their_length() {
    let jpeg = synthetic_jpeg(7, 9, REFUSED, Coding::Progressive);
    // A comment whose payload looks like a supported frame header must not
    // be taken for the real one.
    let decoy = frame_header(7, 9, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive);
    let mut comment = vec![0xFF, 0xFE];
    comment.extend_from_slice(&((decoy.len() + 2) as u16).to_be_bytes());
    comment.extend_from_slice(&decoy);
    let commented = insert_before_frame(&jpeg, &comment);
    assert_eq!(decoder_dimensions(&commented), (7, 9));
    assert_refused(&commented, "frame after a comment");
}

#[test]
fn streams_without_a_readable_frame_are_left_to_the_decoder() {
    let jpeg = synthetic_jpeg(7, 9, REFUSED, Coding::Progressive);
    let frame = jpeg
        .windows(2)
        .position(|pair| pair == [0xFF, 0xC2])
        .unwrap();
    for bytes in [
        &[][..],
        &[0xFF],
        &[0x89, 0x50, 0x4E, 0x47],
        &jpeg[..frame + 10],
        &[0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x08],
        &[0xFF, 0xD8, 0xFF, 0xFE, 0x00, 0x01, 0xFF, 0xC2],
    ] {
        assert!(
            refuse_unsupported_jpeg_sampling(bytes).is_ok(),
            "{bytes:02X?}"
        );
    }
}

/// The row decode hands over the whole-image RGB decode row by row, in
/// both codings and every supported layout, CMYK and YCCK included.
#[test]
fn row_decode_is_the_rgb_decode_row_by_row() {
    let ycck = [(2, 2), (1, 1), (1, 1), (2, 2)];
    for coding in [Coding::Baseline, Coding::Progressive] {
        let mut cases: Vec<(String, Vec<u8>)> = SUPPORTED
            .iter()
            .flat_map(|&(label, sampling)| {
                SIZES.iter().map(move |&(width, height)| {
                    (
                        format!("{label} {coding:?} {width}x{height}"),
                        synthetic_jpeg(width, height, sampling, coding),
                    )
                })
            })
            .collect();
        cases.push((
            format!("ycck {coding:?}"),
            synthetic_jpeg_with_transform(37, 29, &ycck, coding, true),
        ));
        for (label, jpeg) in cases {
            let (width, height, whole) = raster::jpeg::decode_jpeg_rgb(&jpeg, u64::MAX).unwrap();
            let mut rows = Vec::new();
            let size = raster::jpeg::decode_jpeg_rows(
                &jpeg,
                u64::MAX,
                raster::jpeg::ProgressiveRows::Banded,
                |row| {
                    assert_eq!(row.len(), width as usize * 3, "{label}");
                    rows.extend_from_slice(row);
                    Ok(())
                },
            )
            .unwrap_or_else(|error| panic!("{label}: {error}"));
            assert_eq!(size, (width, height), "{label}");
            assert!(rows == whole, "{label} rows differ");
        }
    }
}

/// The row decode refuses on the pixel limit before any row, and stops
/// at the first error its caller returns.
#[test]
fn row_decode_refuses_before_any_row_and_stops_at_the_callers_error() {
    let jpeg = synthetic_jpeg(37, 29, &[(2, 2), (1, 1), (1, 1)], Coding::Baseline);
    let mut rows = 0;
    let refused = raster::jpeg::decode_jpeg_rows(
        &jpeg,
        37 * 29 - 1,
        raster::jpeg::ProgressiveRows::Banded,
        |_| {
            rows += 1;
            Ok(())
        },
    );
    assert!(matches!(
        refused,
        Err(ImageError::DimensionsTooLarge { .. })
    ));
    assert_eq!(rows, 0);
    let stopped = raster::jpeg::decode_jpeg_rows(
        &jpeg,
        u64::MAX,
        raster::jpeg::ProgressiveRows::Banded,
        |_| {
            rows += 1;
            if rows == 3 {
                Err(ImageError::NoPixels)
            } else {
                Ok(())
            }
        },
    );
    assert_eq!(stopped, Err(ImageError::NoPixels));
    assert_eq!(rows, 3);
}

/// A JPEG cut anywhere after its scan header, up to and including its end
/// marker, is refused as truncated by every decode, the proxy's included.
#[test]
fn jpegs_cut_short_are_refused_as_truncated_by_every_decode() {
    let photo = image::RgbImage::from_fn(64, 48, |x, y| {
        image::Rgb([(x * 4) as u8, (y * 5) as u8, ((x + y) * 3) as u8])
    });
    let encoded = crate::test_jpeg::rgb(&photo, 90);
    let cases = [
        ("encoded baseline", encoded),
        (
            "4:2:0 baseline",
            synthetic_jpeg(37, 29, &[(2, 2), (1, 1), (1, 1)], Coding::Baseline),
        ),
        (
            "4:2:0 progressive",
            synthetic_jpeg(37, 29, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive),
        ),
        (
            "grey progressive",
            synthetic_jpeg(37, 29, &[(1, 1)], Coding::Progressive),
        ),
    ];
    for (label, jpeg) in cases {
        let (width, height, _) = raster::jpeg::decode_jpeg_rgb(&jpeg, u64::MAX).unwrap();
        let sos = jpeg.windows(2).position(|m| m == [0xFF, 0xDA]).unwrap();
        let scan_data = sos + 2 + usize::from(u16::from_be_bytes([jpeg[sos + 2], jpeg[sos + 3]]));
        for cut in scan_data..jpeg.len() {
            let short = &jpeg[..cut];
            let label = format!("{label} cut at {cut} of {}", jpeg.len());
            assert_eq!(
                decode_jpeg(short, u64::MAX).err(),
                Some(ImageError::JpegTruncated),
                "{label}"
            );
            assert_eq!(
                raster::jpeg::decode_jpeg_rgb(short, u64::MAX).err(),
                Some(ImageError::JpegTruncated),
                "{label}"
            );
            // Rows handed over before the refusal are not checked: every
            // caller discards them with the refusal, and the decoder can hand
            // over the rows above a cut whose chroma it upsampled from the cut.
            for progressive in PROGRESSIVE_ROWS {
                let label = format!("{label} {progressive:?}");
                let mut rows = 0;
                let refused = raster::jpeg::decode_jpeg_rows(short, u64::MAX, progressive, |_| {
                    rows += 1;
                    Ok(())
                });
                assert_eq!(refused.err(), Some(ImageError::JpegTruncated), "{label}");
                assert!(rows <= height, "{label}");
                assert_eq!(
                    raster::jpeg::resize_jpeg_rows(
                        short,
                        u64::MAX,
                        progressive,
                        1,
                        &[(width / 2, height / 2)]
                    )
                    .err(),
                    Some(ImageError::JpegTruncated),
                    "{label} resized"
                );
                for target in [width, width / 2] {
                    assert_eq!(
                        raster::proxy::upright_jpeg(short, target, progressive).err(),
                        Some(ImageError::JpegTruncated),
                        "{label} to {target}"
                    );
                }
            }
        }
        assert!(decode_jpeg(&jpeg, u64::MAX).is_ok(), "{label} complete");
    }
}

/// The cached-JPEG proxy decodes through the same guard, at full width and
/// when it downscales.
#[test]
fn proxy_jpegs_pass_the_guard() {
    let refused = synthetic_jpeg(7, 9, REFUSED, Coding::Progressive);
    let supported = synthetic_jpeg(7, 9, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive);
    for width in [7, 4] {
        assert_eq!(
            raster::proxy::upright_jpeg(&refused, width, raster::jpeg::ProgressiveRows::Banded)
                .err(),
            Some(ImageError::JpegSamplingUnsupported),
            "{width}"
        );
        let picture =
            raster::proxy::upright_jpeg(&supported, width, raster::jpeg::ProgressiveRows::Banded)
                .expect("4:2:0 decodes");
        assert_eq!(picture.width(), width);
        let decoded = decode_jpeg(&supported, u64::MAX).unwrap();
        let height = raster::artwork::scaled_height(7, 9, width);
        assert_eq!(
            picture,
            raster::artwork::resize(decoded.view(), width, height).unwrap(),
            "progressive {width}"
        );
    }
}

/// A JPEG resized from its rows is its whole decode, turned upright for each
/// EXIF orientation, through the crate's resize: the same pixels,
/// baseline and progressive, every supported layout, to several sizes in
/// one pass, its own among them. Its header size and its pixel-limit refusal are the whole
/// decode's.
#[test]
fn resized_rows_are_the_whole_decode_resized() {
    let photo = image::RgbImage::from_fn(97, 61, |x, y| {
        image::Rgb([
            (x * 7 + y) as u8,
            ((y * 9) ^ x) as u8,
            ((x * y) % 251) as u8,
        ])
    });
    let encoded = crate::test_jpeg::rgb(&photo, 90);
    let mut cases = vec![("encoded baseline".to_string(), encoded)];
    for coding in [Coding::Baseline, Coding::Progressive] {
        for &(label, sampling) in SUPPORTED {
            for &(width, height) in SIZES {
                cases.push((
                    format!("{label} {coding:?} {width}x{height}"),
                    synthetic_jpeg(width, height, sampling, coding),
                ));
            }
        }
    }
    for (label, jpeg) in cases {
        let whole = decode_jpeg(&jpeg, u64::MAX).unwrap();
        let (width, height) = (whole.width(), whole.height());
        assert_eq!(
            raster::jpeg::jpeg_dimensions(&jpeg, u64::MAX),
            Ok((width, height)),
            "{label}"
        );
        for orientation in 1..=8 {
            let upright = raster::orient::orient(whole.clone(), orientation);
            let (width, height) = (upright.width(), upright.height());
            assert_eq!(
                raster::orient::upright_size((whole.width(), whole.height()), orientation),
                (width, height),
                "{label} {orientation}"
            );
            // The decode that writes its rows where they belong upright is
            // the whole decode turned, however a progressive file is held.
            for rows in PROGRESSIVE_ROWS {
                let direct =
                    raster::jpeg::decode_jpeg_upright(&jpeg, u64::MAX, rows, orientation).unwrap();
                assert_eq!(
                    (direct.width(), direct.height(), direct.is_opaque()),
                    (width, height, true),
                    "{label} {orientation} {rows:?}"
                );
                assert!(
                    direct.as_bytes() == upright.as_bytes(),
                    "{label} {orientation} {rows:?}: the upright decode differs"
                );
            }
            let sizes: Vec<(u32, u32)> = [width / 2, width / 3, 1, width]
                .into_iter()
                .map(|target| {
                    (
                        target,
                        raster::artwork::scaled_height(width, height, target),
                    )
                })
                .collect();
            let want = raster::artwork::resize_many(upright.view(), &sizes).unwrap();
            for progressive in PROGRESSIVE_ROWS {
                let got = raster::jpeg::resize_jpeg_rows(
                    &jpeg,
                    u64::MAX,
                    progressive,
                    orientation,
                    &sizes,
                )
                .unwrap_or_else(|error| panic!("{label}: {error}"));
                assert!(
                    got == want,
                    "{label} {progressive:?} orientation {orientation} differs"
                );
            }
        }
    }

    let jpeg = synthetic_jpeg(37, 29, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive);
    let limit = 37 * 29 - 1;
    let refused = decode_jpeg(&jpeg, limit).err();
    assert!(matches!(
        refused,
        Some(ImageError::DimensionsTooLarge { .. })
    ));
    assert_eq!(raster::jpeg::jpeg_dimensions(&jpeg, limit).err(), refused);
    assert_eq!(
        raster::jpeg::resize_jpeg_rows(
            &jpeg,
            limit,
            raster::jpeg::ProgressiveRows::Banded,
            1,
            &[(18, 14)]
        )
        .err(),
        refused
    );
}
