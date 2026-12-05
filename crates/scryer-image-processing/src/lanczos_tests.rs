//! The streaming separable engine against the whole-picture `f64`
//! reference, and its NEON passes against their portable form.

use image::RgbaImage;

use super::Rgba8View;
use super::lanczos::{Filter, Light, resize_many, resize_many_antiring};
use super::resample_reference::{separable, separable_with};

fn picture(width: u32, height: u32, alpha: impl Fn(u32, u32) -> u8) -> RgbaImage {
    let mut state = 0x2545_F491u32;
    RgbaImage::from_fn(width, height, |x, y| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let [a, b, _, _] = state.to_le_bytes();
        // Hard-edged bars beside the noise, so the lobes overshoot.
        let bar = if (x / 11) % 2 == 0 { 250 } else { 5 };
        image::Rgba([
            a,
            (x * 255 / width) as u8,
            if y % 17 < 8 { bar } else { b },
            alpha(x, y),
        ])
    })
}

fn largest_difference(a: &[u8], b: &[u8]) -> u8 {
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        // Colour under zero alpha is not shown.
        .map(|(a, b)| {
            let channels = if a[3] == 0 && b[3] == 0 { 3..4 } else { 0..4 };
            channels.map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0)
        })
        .max()
        .unwrap_or(0)
}

fn sources() -> [(&'static str, RgbaImage); 5] {
    [
        ("opaque", picture(203, 157, |_, _| 255)),
        (
            "translucent",
            picture(203, 157, |x, y| ((x * 7 + y * 3) % 256) as u8),
        ),
        (
            "holes",
            picture(
                203,
                157,
                |x, y| if (x / 9 + y / 7) % 3 == 0 { 0 } else { 255 },
            ),
        ),
        ("clear", picture(64, 48, |_, _| 0)),
        ("tiny", picture(5, 3, |x, _| (x * 60) as u8)),
    ]
}

fn sizes(w: u32, h: u32) -> [(u32, u32); 6] {
    [
        (w / 2, h / 2),
        (w / 8, h / 8),
        (1, 1),
        (w, h / 3),
        (w * 2, h + 7),
        (w - 1, h - 1),
    ]
    .map(|(w, h)| (w.max(1), h.max(1)))
}

#[test]
fn every_filter_stays_within_a_level_of_the_f64_reference() {
    let sources = sources();
    for filter in [Filter::Lanczos3, Filter::Lanczos4, Filter::Spline36] {
        for light in [Light::Linear, Light::Gamma] {
            for (name, source) in &sources {
                let (w, h) = source.dimensions();
                let view = Rgba8View::new(w, h, source.as_raw()).unwrap();
                let sizes = sizes(w, h);
                for (size, new) in sizes.iter().zip(resize_many(view, &sizes, filter, light)) {
                    let reference = separable(view, *size, filter, light);
                    let off = largest_difference(&reference, new.as_bytes());
                    assert!(off <= 1, "{filter:?} {light:?} {name} {size:?}: {off}");
                }
            }
        }
    }
}

#[test]
fn anti_ringing_stays_within_a_level_of_the_f64_reference() {
    let sources = sources();
    for light in [Light::Linear, Light::Gamma] {
        for (name, source) in &sources {
            let (w, h) = source.dimensions();
            let view = Rgba8View::new(w, h, source.as_raw()).unwrap();
            let sizes = sizes(w, h);
            let news = resize_many_antiring(view, &sizes, Filter::Lanczos3, light);
            for (size, new) in sizes.iter().zip(news) {
                let reference = separable_with(view, *size, Filter::Lanczos3, light, true);
                let off = largest_difference(&reference, new.as_bytes());
                assert!(off <= 1, "{light:?} {name} {size:?}: {off}");
            }
        }
    }
}

/// A hard step from 30 to 220 never leaves that range once anti-ringing
/// clamps each pass, in either light; without it the lobes overshoot.
#[test]
fn anti_ringing_keeps_a_step_inside_its_levels() {
    let step = RgbaImage::from_fn(400, 60, |x, _| {
        let v = if x < 200 { 30 } else { 220 };
        image::Rgba([v, v, v, 255])
    });
    let view = Rgba8View::new(400, 60, step.as_raw()).unwrap();
    for light in [Light::Linear, Light::Gamma] {
        let clamped = &resize_many_antiring(view, &[(57, 9)], Filter::Lanczos3, light)[0];
        let plain = &resize_many(view, &[(57, 9)], Filter::Lanczos3, light)[0];
        let range = |p: &super::Rgba8| {
            let bytes = p.as_bytes().as_chunks::<4>().0;
            let lows = bytes.iter().map(|px| px[0]).min().unwrap();
            let highs = bytes.iter().map(|px| px[0]).max().unwrap();
            (lows, highs)
        };
        assert_eq!(range(clamped), (30, 220), "{light:?}");
        let (low, high) = range(plain);
        assert!(low < 30 || high > 220, "{light:?}: {low} {high}");
    }
}

/// The NEON passes fuse each multiply into its add; the portable ones do
/// not. They agree to float rounding.
#[cfg(target_arch = "aarch64")]
#[test]
fn neon_passes_agree_with_the_portable_ones() {
    use super::lanczos::{across, across_portable, taps};
    let mut state = 0x1234_5678u32;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        f32::from_bits(0x3f80_0000 - (state >> 9))
    };
    for (from, to) in [(2000, 250), (2000, 70), (3840, 1280), (203, 406), (9, 9)] {
        let source: Vec<f32> = (0..from as usize * 4).map(|_| next()).collect();
        let taps = taps(from, to, Filter::Lanczos3);
        let (mut fast, mut plain) = (vec![0f32; to as usize * 4], vec![0f32; to as usize * 4]);
        across(&taps, &source, &mut fast);
        across_portable(&taps, &source, &mut plain);
        for (a, b) in fast.iter().zip(&plain) {
            assert!((a - b).abs() <= 1e-5, "{from} to {to}: {a} {b}");
        }
        // Min and max are exact, so the clamps agree bit for bit.
        let mut clamped = plain.clone();
        super::lanczos::clamp_across(&taps, &source, &mut plain);
        super::lanczos::clamp_across_portable(&taps, &source, &mut clamped);
        assert_eq!(plain, clamped, "{from} to {to}");
    }
}

/// Fixed-point Lanczos3 for opaque pictures against the `f64` gamma
/// reference.
#[test]
fn fixed_point_stays_within_a_level_of_the_f64_reference() {
    use super::lanczos_fixed;
    let opaque = [
        ("opaque", picture(203, 157, |_, _| 255)),
        ("tiny", picture(5, 3, |_, _| 255)),
        ("bars", {
            // Full-range hard edges every few pixels: the most overshoot.
            RgbaImage::from_fn(240, 180, |x, y| {
                let v = if (x / 3 + y / 5) % 2 == 0 { 255 } else { 0 };
                image::Rgba([v, 255 - v, if x % 7 < 3 { 255 } else { 0 }, 255])
            })
        }),
    ];
    for (name, source) in &opaque {
        let (w, h) = source.dimensions();
        let view = Rgba8View::new(w, h, source.as_raw()).unwrap();
        let mut sizes = sizes(w, h).to_vec();
        sizes.push((w / 29 + 1, h / 29 + 1));
        for (size, new) in sizes.iter().zip(lanczos_fixed::resize_many(view, &sizes)) {
            let reference = separable(view, *size, Filter::Lanczos3, Light::Gamma);
            let off = largest_difference(&reference, new.as_bytes());
            assert!(off <= 1, "{name} {size:?}: {off}");
            assert!(
                new.as_bytes()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[3] == 255)
            );
        }
    }
}

/// The NEON fixed-point passes are integer arithmetic with the same
/// rounding as the scalar ones, so they agree bit for bit, for RGBA and
/// RGB rows alike.
#[cfg(target_arch = "aarch64")]
#[test]
fn fixed_point_neon_matches_scalar_exactly() {
    use super::lanczos_fixed::{Kernel, across, across_scalar, down, down_scalar, fixed_taps};
    let mut state = 0x9E37_79B9u32;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    fn both<const L: usize>(
        taps: &super::lanczos_fixed::FixedTaps,
        source: &[u8],
        widened: &[u8],
        to: u32,
    ) -> Vec<i16> {
        let (mut fast, mut plain) = (vec![0i16; to as usize * L], vec![0i16; to as usize * L]);
        across::<L>(Kernel::Neon, taps, source, widened, &mut fast);
        across_scalar::<L>(taps, source, &mut plain);
        assert_eq!(fast, plain, "across {L} lanes to {to}");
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
            let four = both::<4>(&taps, &source, &[], to);
            // The widened copy's fourth byte reaches only a sum that is dropped.
            let widened: Vec<u8> = rgb
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2], 7])
                .collect();
            let three = both::<3>(&taps, &rgb, &widened, to);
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
        // 3 * 37 + 2 leaves a tail past both the 16- and 4-wide loops.
        for width in [4 * 37, 3 * 37 + 2] {
            let ring: Vec<i16> = (0..taps.len * width)
                .map(|_| (next() % 20000) as i16 - 2000)
                .collect();
            // Ring rows in a rotated order, as a ring hands them over.
            let rows: Vec<usize> = (0..taps.len).map(|r| (r + 1) % taps.len * width).collect();
            let weights = &taps.weights[..taps.len];
            let (mut fast, mut plain) = (vec![0u8; width], vec![0u8; width]);
            down(Kernel::Neon, &ring, &rows, weights, &mut fast);
            down_scalar(&ring, &rows, weights, &mut plain);
            assert_eq!(fast, plain, "down {from} to {to}, width {width}");
        }
    }
}

/// RGB rows give the same bytes as the same opaque picture pushed as
/// RGBA, on every kernel this machine has, and a resize refuses rows of
/// the wrong length or count.
#[test]
fn fixed_point_rgb_rows_match_rgba_rows() {
    use super::ImageError;
    use super::lanczos_fixed::{Kernel, Lanes, OpaqueResize};
    let source = picture(203, 157, |_, _| 255);
    let (w, h) = source.dimensions();
    let rgba = source.as_raw();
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

#[test]
fn ewa_keeps_a_flat_picture_flat() {
    let flat = RgbaImage::from_pixel(40, 30, image::Rgba([90, 140, 200, 160]));
    let view = Rgba8View::new(40, 30, flat.as_raw()).unwrap();
    for light in [Light::Linear, Light::Gamma] {
        let out = super::resample_reference::ewa_lanczos(view, (13, 9), light);
        for pixel in out.as_chunks::<4>().0 {
            for c in 0..4 {
                assert!(
                    pixel[c].abs_diff(flat.as_raw()[c]) <= 1,
                    "{light:?} {pixel:?}"
                );
            }
        }
    }
}

/// The fixed taps built one output at a time match, byte for byte, the
/// former builder that first made the whole `f64` table.
#[test]
fn fixed_taps_match_the_whole_table_builder() {
    fn whole_table(from: u32, to: u32, pad: bool) -> (usize, Vec<usize>, Vec<i16>) {
        fn sinc(x: f64) -> f64 {
            if x == 0.0 {
                1.0
            } else {
                let a = x * std::f64::consts::PI;
                a.sin() / a
            }
        }
        let weight = |x: f64| {
            let x = x.abs();
            if x < 3.0 {
                sinc(x) * sinc(x / 3.0)
            } else {
                0.0
            }
        };
        let ratio = f64::from(from) / f64::from(to);
        let scale = ratio.max(1.0);
        let support = 3.0 * scale;
        let len = ((2.0 * support).ceil() as usize + 2).min(from as usize);
        let mut starts = Vec::with_capacity(to as usize);
        let mut real = vec![0f64; to as usize * len];
        for (i, slot) in real.chunks_exact_mut(len).enumerate() {
            let centre = (i as f64 + 0.5) * ratio;
            let left = ((centre - support).floor().max(0.0) as usize).min(from as usize - 1);
            let right = ((centre + support).ceil() as usize).clamp(left + 1, from as usize);
            let start = left.min(from as usize - len);
            let raw: Vec<f64> = (left..right)
                .map(|x| weight((x as f64 + 0.5 - centre) / scale))
                .collect();
            let sum: f64 = raw.iter().sum();
            for (x, w) in (left..right).zip(raw) {
                slot[x - start] = if sum != 0.0 { w / sum } else { w };
            }
            starts.push(start);
        }
        let one = 1i32 << 14;
        let padded = len.next_multiple_of(4);
        let stride = if pad && padded <= from as usize {
            padded
        } else {
            len
        };
        let mut weights = Vec::with_capacity(starts.len() * stride);
        let mut moved = Vec::with_capacity(starts.len());
        for (slot, &start) in real.chunks_exact(len).zip(&starts) {
            let mut fixed: Vec<i32> = slot
                .iter()
                .map(|w| (w * f64::from(one)).round() as i32)
                .collect();
            let sum: i32 = fixed.iter().sum();
            if sum != 0 {
                let largest = (0..len).max_by_key(|&i| fixed[i].abs()).unwrap_or(0);
                fixed[largest] += one - sum;
            }
            let new_start = start.min(from as usize - stride);
            let lead = start - new_start;
            weights.extend(std::iter::repeat_n(0i16, lead));
            weights.extend(fixed.iter().map(|&w| w as i16));
            weights.extend(std::iter::repeat_n(0i16, stride - len - lead));
            moved.push(new_start);
        }
        (stride, moved, weights)
    }
    let pairs = [
        (2000, 1280),
        (2000, 500),
        (2000, 250),
        (2000, 70),
        (3000, 375),
        (3000, 105),
        (3840, 1280),
        (2160, 720),
        (1600, 250),
        (640, 100),
        (203, 406),
        (203, 101),
        (157, 7),
        (9, 9),
        (7, 3),
        (5, 2),
        (3, 1),
        (1, 1),
        (1, 5),
        (2, 9),
    ];
    for (from, to) in pairs {
        for pad in [false, true] {
            let new = super::lanczos_fixed::fixed_taps(from, to, pad);
            let (len, starts, weights) = whole_table(from, to, pad);
            assert_eq!(new.len, len, "{from} to {to}, pad {pad}");
            assert_eq!(new.starts, starts, "{from} to {to}, pad {pad}");
            assert_eq!(new.weights, weights, "{from} to {to}, pad {pad}");
        }
    }
}
