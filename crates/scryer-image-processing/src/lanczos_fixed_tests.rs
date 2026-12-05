//! The fixed-point kernels against the scalar passes, and the row
//! interface. Nothing here reads the `image` crate, so these tests also run
//! in the codec-free build the kernel hosts use.

use super::ImageError;
use super::lanczos_fixed::{
    FixedTaps, Kernel, Lanes, OpaqueResize, across, across_scalar, down, down_scalar, fixed_taps,
    rgb_to_rgba_scalar, widen,
};

/// An opaque RGBA picture of noise beside hard-edged bars, so the lobes
/// overshoot.
fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut state = 0x2545_F491u32;
    let mut bytes = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let [a, b, _, _] = state.to_le_bytes();
            let bar = if (x / 11) % 2 == 0 { 250 } else { 5 };
            bytes.extend([
                a,
                (x * 255 / width) as u8,
                if y % 17 < 8 { bar } else { b },
                255,
            ]);
        }
    }
    bytes
}

/// Every SIMD kernel this host can run does the scalar passes' integer
/// arithmetic with the same rounding, so it agrees bit for bit, for RGBA
/// and RGB rows alike. Kernels the host lacks are not run here.
#[test]
fn fixed_point_simd_kernels_match_scalar_exactly() {
    for kernel in Kernel::available() {
        if kernel != Kernel::Scalar {
            kernel_matches_scalar(kernel);
        }
    }
    fn kernel_matches_scalar(kernel: Kernel) {
        let mut state = 0x9E37_79B9u32;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        fn both<const L: usize>(
            kernel: Kernel,
            taps: &FixedTaps,
            source: &[u8],
            widened: &[u8],
            to: u32,
        ) -> Vec<i16> {
            let (mut fast, mut plain) = (vec![0i16; to as usize * L], vec![0i16; to as usize * L]);
            across::<L>(kernel, taps, source, widened, &mut fast);
            across_scalar::<L>(taps, source, &mut plain);
            assert_eq!(fast, plain, "{} across {L} lanes to {to}", kernel.name());
            plain
        }
        for (from, to) in [
            (2000, 250),
            (2000, 70),
            (3840, 1280),
            (203, 406),
            (203, 101),
            (9, 9),
            (7, 3),
            (5, 2),
        ] {
            let source: Vec<u8> = (0..from as usize * 4).map(|_| next() as u8).collect();
            let rgb: Vec<u8> = source
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2]])
                .collect();
            let mut unpadded = Vec::new();
            for pad in [false, true] {
                let taps = fixed_taps(from, to, pad);
                let four = both::<4>(kernel, &taps, &source, &[], to);
                // The widened copy's fourth byte reaches only a sum that is dropped.
                let widened: Vec<u8> = rgb
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|p| [p[0], p[1], p[2], 7])
                    .collect();
                let three = both::<3>(kernel, &taps, &rgb, &widened, to);
                let dropped: Vec<i16> = four
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|p| [p[0], p[1], p[2]])
                    .collect();
                assert_eq!(three, dropped, "RGB lanes {from} to {to}, pad {pad}");
                if pad {
                    assert_eq!(four, unpadded, "padding changed {from} to {to}");
                } else {
                    unpadded = four;
                }
            }
            let taps = fixed_taps(from, to, false);
            // Tails past every vector width: 16-, 8- and 4-wide loops, and
            // the 32- and 64-wide AVX-512 ones.
            for width in [4 * 37, 3 * 37 + 2, 43, 113, 64 * 3 + 61] {
                let ring: Vec<i16> = (0..taps.len * width)
                    .map(|_| (next() % 20000) as i16 - 2000)
                    .collect();
                // Ring rows in a rotated order, as a ring hands them over.
                let rows: Vec<usize> = (0..taps.len).map(|r| (r + 1) % taps.len * width).collect();
                let weights = &taps.weights[..taps.len];
                let (mut fast, mut plain) = (vec![0u8; width], vec![0u8; width]);
                down(kernel, &ring, &rows, weights, &mut fast);
                down_scalar(&ring, &rows, weights, &mut plain);
                assert_eq!(
                    fast,
                    plain,
                    "{} down {from} to {to}, width {width}",
                    kernel.name()
                );
            }
        }
        // Widening, with tails past each vector width.
        for pixels in [0, 1, 5, 6, 16, 21, 37, 203] {
            let rgb: Vec<u8> = (0..pixels * 3).map(|_| next() as u8).collect();
            let (mut fast, mut plain) = (vec![0u8; pixels * 4], vec![0u8; pixels * 4]);
            widen(kernel, &rgb, &mut fast);
            rgb_to_rgba_scalar(&rgb, &mut plain);
            assert_eq!(fast, plain, "{} widen {pixels} pixels", kernel.name());
        }
    }
}

/// RGB rows give the same bytes as the same opaque picture pushed as
/// RGBA, on every kernel this machine has, and a resize refuses rows of
/// the wrong length or count.
#[test]
fn fixed_point_rgb_rows_match_rgba_rows() {
    let (w, h) = (203, 157);
    let rgba = &picture(w, h);
    let rgb: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    let sizes = [
        (406, 314),
        (101, 78),
        (9, 157),
        (203, 7),
        (1, 1),
        (203, 157),
    ];
    let push = |kernel, lanes: Lanes, data: &[u8]| {
        let mut resize = OpaqueResize::new(kernel, lanes, (w, h), &sizes).unwrap();
        for row in data.chunks_exact(w as usize * lanes.bytes()) {
            resize.push(row).unwrap();
        }
        resize.finish().unwrap()
    };
    let expected = push(Kernel::Scalar, Lanes::Rgba, rgba);
    for kernel in Kernel::available() {
        assert_eq!(
            push(kernel, Lanes::Rgba, rgba),
            expected,
            "{} RGBA",
            kernel.name()
        );
        assert_eq!(
            push(kernel, Lanes::Rgb, &rgb),
            expected,
            "{} RGB",
            kernel.name()
        );
    }

    let mut resize = OpaqueResize::new(Kernel::Scalar, Lanes::Rgb, (w, h), &sizes).unwrap();
    assert_eq!(
        resize.push(&rgba[..w as usize * 4]),
        Err(ImageError::RowLength {
            expected: w as usize * 3,
            actual: w as usize * 4
        })
    );
    resize.push(&rgb[..w as usize * 3]).unwrap();
    assert_eq!(
        resize.finish().err(),
        Some(ImageError::RowCount {
            expected: h,
            pushed: 1
        })
    );
    assert_eq!(
        OpaqueResize::new(Kernel::Scalar, Lanes::Rgb, (w, h), &[(0, 1)]).err(),
        Some(ImageError::TargetEmpty)
    );
}
