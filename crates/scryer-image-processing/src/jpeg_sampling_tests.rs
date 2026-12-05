use super::*;
use crate::jpeg::decode_jpeg;
use std::io::Cursor;
use zune_core::bytestream::ZCursor;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

/// Frame coding a synthetic JPEG uses.
#[derive(Clone, Copy, Debug)]
enum Coding {
    Baseline,
    /// Progressive with only the interleaved DC scan.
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
    if matches!(coding, Coding::Baseline) {
        out.extend_from_slice(&huffman_table(0x10, &AC_BITS, &AC_VALUES));
    }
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
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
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

/// Layouts where a later component is horizontally finer than the first.
/// Progressive frames of these are refused; baseline frames still decode.
const FINER_ACROSS: &[(&str, &[(u8, u8)])] = &[
    ("chroma 2x2 over luma 1x1", &[(1, 1), (2, 2), (1, 1)]),
    ("last 2x2 over luma 1x1", &[(1, 1), (1, 1), (2, 2)]),
    ("chroma 2x1 over luma 1x1", &[(1, 1), (2, 1), (1, 1)]),
    ("luma 1x2 with chroma 2x1", &[(1, 2), (2, 1), (1, 1)]),
    ("chroma 4x1 over luma 2x2", &[(2, 2), (4, 1), (1, 1)]),
    ("cmyk with black 2x2", &[(1, 1), (1, 1), (1, 1), (2, 2)]),
];

const SIZES: &[(u16, u16)] = &[(16, 16), (37, 29), (7, 9)];

fn assert_refused(bytes: &[u8], label: &str) {
    let refused =
        refuse_unsupported_jpeg_sampling(bytes).expect_err(&format!("{label} must be refused"));
    assert_eq!(refused, ImageError::JpegSamplingUnsupported, "{label}");
}

fn assert_decodes_like_a_direct_decode(jpeg: &[u8], width: u16, height: u16, label: &str) {
    refuse_unsupported_jpeg_sampling(jpeg)
        .unwrap_or_else(|error| panic!("{label} refused: {error}"));
    let direct = image::load_from_memory(jpeg)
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

#[test]
fn baseline_frames_finer_across_than_the_first_component_still_decode() {
    for &(label, sampling) in FINER_ACROSS {
        for &(width, height) in SIZES {
            let jpeg = synthetic_jpeg(width, height, sampling, Coding::Baseline);
            let label = format!("{label} baseline {width}x{height}");
            assert_decodes_like_a_direct_decode(&jpeg, width, height, &label);
        }
    }
}

#[test]
fn ycck_decodes_to_the_same_pixels_as_a_direct_decode() {
    let sampling = [(2, 2), (1, 1), (1, 1), (2, 2)];
    for coding in [Coding::Baseline, Coding::Progressive] {
        let jpeg = synthetic_jpeg_with_transform(37, 29, &sampling, coding, true);
        let direct = image::load_from_memory(&jpeg).unwrap().to_rgba8();
        assert!(
            decode_jpeg(&jpeg, u64::MAX).unwrap().as_bytes() == direct.as_raw(),
            "{coding:?}"
        );
    }
}

#[test]
fn progressive_frames_finer_across_than_the_first_component_are_refused_before_decoding() {
    for &(label, sampling) in FINER_ACROSS {
        for &(width, height) in SIZES {
            let jpeg = synthetic_jpeg(width, height, sampling, Coding::Progressive);
            let label = format!("{label} progressive {width}x{height}");
            assert_refused(&jpeg, &label);
            for refused in [
                decode_jpeg(&jpeg, u64::MAX).err(),
                crate::jpeg::decode_jpeg_rgb(&jpeg, u64::MAX).err(),
            ] {
                assert_eq!(
                    refused,
                    Some(ImageError::JpegSamplingUnsupported),
                    "{label}"
                );
            }
        }
    }
}

/// The refused layout still panics the decoder this crate ships with, read
/// directly without the guard. When the decoder stops panicking on it, the
/// guard can be narrowed.
#[test]
fn the_decoder_still_panics_on_a_refused_layout() {
    let jpeg = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
    let outcome = std::panic::catch_unwind(|| {
        JpegDecoder::new_with_options(ZCursor::new(&jpeg[..]), DecoderOptions::default())
            .decode()
            .map(|_| ())
    });
    assert!(outcome.is_err(), "decoder no longer panics: {outcome:?}");
}

#[test]
fn hostile_header_bytes_never_panic_the_guard() {
    let jpeg = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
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
/// it walked to the same frame header as the guard.
fn decoder_dimensions(bytes: &[u8]) -> (u32, u32) {
    image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Jpeg)
        .into_dimensions()
        .unwrap()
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
    let jpeg = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
    for padding in [&[0xFF, 0xFF][..], &[0x12, 0x34, 0xFF, 0x00], &[0xFF]] {
        let padded = insert_before_frame(&jpeg, padding);
        assert_eq!(decoder_dimensions(&padded), (7, 9), "{padding:02X?}");
        assert_refused(&padded, &format!("{padding:02X?}"));
    }
}

#[test]
fn six_byte_app0_hides_what_follows_as_the_decoder_reads_it() {
    let jpeg = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
    let frame_end = {
        let frame = jpeg
            .windows(2)
            .position(|pair| pair == [0xFF, 0xC2])
            .unwrap();
        frame + 2 + 17
    };
    // The decoder consumes seven bytes for a six-byte APP0, so it takes the
    // trailing 0xFF as segment data and reads the APP1 header as stray bytes.
    // A walker that consumed six would read an APP1 whose length runs past the
    // frame header and never see it.
    let app1_span = (frame_end + 4) as u16;
    let mut prefix = vec![0xFF, 0xE0, 0x00, 0x06, 0x4A, 0x46, 0x49, 0x46, 0xFF, 0xE1];
    prefix.extend_from_slice(&app1_span.to_be_bytes());
    let hidden = [&jpeg[..2], &prefix, &jpeg[2..]].concat();
    assert_eq!(decoder_dimensions(&hidden), (7, 9));
    assert_refused(&hidden, "frame behind a six-byte APP0");
}

#[test]
fn segments_before_the_frame_are_skipped_by_their_length() {
    let jpeg = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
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
    let jpeg = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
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

/// The cached-JPEG proxy decodes through the same guard, at full width and
/// when it downscales.
#[test]
fn proxy_jpegs_pass_the_guard() {
    let refused = synthetic_jpeg(7, 9, &[(1, 1), (2, 2), (1, 1)], Coding::Progressive);
    let supported = synthetic_jpeg(7, 9, &[(2, 2), (1, 1), (1, 1)], Coding::Progressive);
    for width in [7, 4] {
        assert_eq!(
            crate::proxy::upright_jpeg(&refused, width).err(),
            Some(ImageError::JpegSamplingUnsupported),
            "{width}"
        );
        let picture = crate::proxy::upright_jpeg(&supported, width).expect("4:2:0 decodes");
        assert_eq!(picture.width(), width);
    }
}
