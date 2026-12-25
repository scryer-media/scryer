//! The fixed-point kernels against the scalar passes, and the row
//! interface. Nothing here reads the `image` crate, so these tests also run
//! in the codec-free build the kernel hosts use.

use super::lanczos_fixed::{
    Kernel, Lanes, OpaqueResize, across, across_scalar, down, down_scalar, fixed_taps, pair_row,
    pair_row_scalar, resize_translucent, rgb_to_rgba_scalar, widen,
};
use super::{ImageError, Rgba8View};

/// An opaque RGBA picture of noise beside hard-edged bars, so the lobes
/// overshoot.
fn picture(width: u32, height: u32) -> Vec<u8> {
    picture_with(width, height, |_, _| 255)
}

/// [`picture`] with the given alpha.
fn picture_with(width: u32, height: u32, alpha: impl Fn(u32, u32) -> u8) -> Vec<u8> {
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
                alpha(x, y),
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
        fn both<const L: usize>(kernel: Kernel, from: u32, to: u32, source: &[u8]) -> Vec<i16> {
            let fast = across::<L>(kernel, from, to, source);
            let plain = across::<L>(Kernel::Scalar, from, to, source);
            assert_eq!(
                fast,
                plain,
                "{} across {L} lanes {from} to {to}",
                kernel.name()
            );
            plain
        }
        for (from, to) in [
            (2000, 250),
            (2000, 70),
            // 122 taps (124 padded): wide bodies end on a partial step.
            (2000, 100),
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
            let four = both::<4>(kernel, from, to, &source);
            let three = both::<3>(kernel, from, to, &rgb);
            let dropped: Vec<i16> = four
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2]])
                .collect();
            assert_eq!(three, dropped, "RGB lanes {from} to {to}");
            let taps = fixed_taps(from, to, false);
            // Padding to whole steps changes no sum.
            let mut unpadded = vec![0i16; to as usize * 4];
            across_scalar::<4>(&taps, &source, &mut unpadded);
            assert_eq!(four, unpadded, "padding changed {from} to {to}");
            // Tails past every vector width: 16-, 8- and 4-wide loops, and
            // the 32- and 64-wide AVX-512 ones.
            for width in [4 * 37, 3 * 37 + 2, 43, 77, 64 * 3 + 61] {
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
        // Widening and pairing, with tails past each vector width.
        for pixels in [0, 1, 5, 6, 16, 21, 37, 203] {
            let rgb: Vec<u8> = (0..pixels * 3).map(|_| next() as u8).collect();
            let (mut fast, mut plain) = (vec![0u8; pixels * 4], vec![0u8; pixels * 4]);
            widen(kernel, &rgb, &mut fast);
            rgb_to_rgba_scalar(&rgb, &mut plain);
            assert_eq!(fast, plain, "{} widen {pixels} pixels", kernel.name());
            let rgba = plain;
            let len = pixels.next_multiple_of(2) * 4 + 8;
            let (mut fast, mut plain) = (vec![0i16; len], vec![0i16; len]);
            if pair_row::<4>(kernel, &rgba, &mut fast).is_some() {
                pair_row_scalar::<4>(&rgba, &mut plain);
                assert_eq!(fast, plain, "{} pair RGBA {pixels} pixels", kernel.name());
                let (mut fast, mut plain) = (vec![0i16; len], vec![0i16; len]);
                pair_row::<3>(kernel, &rgb, &mut fast);
                pair_row_scalar::<3>(&rgb, &mut plain);
                assert_eq!(fast, plain, "{} pair RGB {pixels} pixels", kernel.name());
            }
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

/// A target's rows handed to a sink are its picture's, for every kernel, at
/// sizes that change both sides, one side and neither, in one resize.
#[test]
fn rows_handed_to_sinks_are_the_picture_of_each_size() {
    struct Rows(Vec<u8>);
    impl crate::RowSink for Rows {
        fn push_row(&mut self, rgb: &[u8]) -> crate::ImageResult<()> {
            self.0.extend_from_slice(rgb);
            Ok(())
        }
    }
    let source = (37u32, 29u32);
    let rgb: Vec<u8> = (0..37 * 29 * 3).map(|i| (i * 89 % 251) as u8).collect();
    let sizes = [(18, 14), (37, 11), (12, 29), (37, 29), (50, 40)];
    for kernel in Kernel::available() {
        let mut pictures = OpaqueResize::new(kernel, Lanes::Rgb, source, &sizes).unwrap();
        let mut sinks = sizes.map(|_| Rows(Vec::new()));
        let targets = sizes
            .into_iter()
            .zip(&mut sinks)
            .map(|(size, sink)| (size, sink as &mut dyn crate::RowSink))
            .collect();
        let mut rows = OpaqueResize::into_sinks(kernel, source, targets).unwrap();
        for row in rgb.as_chunks::<{ 37 * 3 }>().0 {
            pictures.push(row).unwrap();
            rows.push(row).unwrap();
        }
        assert!(rows.finish().unwrap().is_empty());
        for (picture, sink) in pictures.finish().unwrap().iter().zip(&sinks) {
            let pixels = picture.as_bytes().as_chunks::<4>().0;
            let expected: Vec<u8> = pixels.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
            assert!(expected == sink.0, "{} {picture:?}", kernel.name());
        }
    }
}

/// Every kernel's premultiplied passes give the scalar ones' bytes, on
/// opaque, translucent, holed, clear and tiny pictures, on extreme values
/// (lanes at both ends, sums at the limits of their halves) and at sizes
/// that take every tail and whole taps.
#[test]
fn fixed_point_alpha_kernels_match_scalar_exactly() {
    // Full colour beside nothing, and the alpha levels nearest each end.
    let ends = [0u8, 1, 2, 128, 253, 254, 255];
    let mut extremes = Vec::with_capacity(67 * 45 * 4);
    for y in 0..45u32 {
        for x in 0..67u32 {
            let edge = if (x / 3 + y / 2) % 2 == 0 { 255 } else { 0 };
            let a = ends[((x * 5 + y * 3) % 7) as usize];
            extremes.extend([edge, 255 - edge, (x * 31 % 256) as u8, a]);
        }
    }
    let pictures = [
        ("opaque", 203, 157, picture(203, 157)),
        (
            "translucent",
            203,
            157,
            picture_with(203, 157, |x, y| ((x * 7 + y * 3) % 256) as u8),
        ),
        (
            "holes",
            203,
            157,
            picture_with(
                203,
                157,
                |x, y| if (x / 9 + y / 7) % 3 == 0 { 0 } else { 255 },
            ),
        ),
        ("clear", 64, 48, picture_with(64, 48, |_, _| 0)),
        ("tiny", 5, 3, picture_with(5, 3, |x, _| (x * 60) as u8)),
        ("extremes", 67, 45, extremes),
        (
            "noise",
            37,
            29,
            picture_with(37, 29, |x, y| ((x * 97 + y * 53) % 256) as u8),
        ),
    ];
    for kernel in Kernel::available() {
        if kernel == Kernel::Scalar {
            continue;
        }
        for (name, w, h, bytes) in &pictures {
            let (w, h) = (*w, *h);
            let view = Rgba8View::new(w, h, bytes).unwrap();
            let sizes = [
                (w / 2, h / 2),
                (w / 8, h / 8),
                (1, 1),
                (w, h / 3),
                (w * 2, h + 7),
                (w - 1, h - 1),
                (w / 29 + 1, h / 29 + 1),
                (w + 1, h + 1),
                (w * 3 + 1, h * 2),
                (w, h),
                (w.div_ceil(3), h),
            ]
            .map(|(w, h)| (w.max(1), h.max(1)));
            let want = resize_translucent(Kernel::Scalar, view, &sizes);
            for ((size, want), got) in sizes
                .iter()
                .zip(&want)
                .zip(resize_translucent(kernel, view, &sizes))
            {
                assert!(
                    want.as_bytes() == got.as_bytes(),
                    "{} {name} {size:?}",
                    kernel.name()
                );
            }
        }
    }
}
