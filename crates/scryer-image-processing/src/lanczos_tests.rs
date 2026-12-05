//! The fixed-point resize against the whole-picture `f64` reference, and
//! its taps against the whole-table builder.

use image::RgbaImage;

use super::Rgba8View;
use super::resample_reference::{Filter, Light, separable};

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

/// Premultiplied fixed-point Lanczos3 for pictures with alpha against the
/// `f64` gamma reference, on every source including the opaque ones.
#[test]
fn fixed_point_alpha_stays_within_a_level_of_the_f64_reference() {
    use super::lanczos_fixed::{Kernel, resize_translucent};
    for (name, source) in &sources() {
        let (w, h) = source.dimensions();
        let view = Rgba8View::new(w, h, source.as_raw()).unwrap();
        let mut sizes = sizes(w, h).to_vec();
        sizes.push((w / 29 + 1, h / 29 + 1));
        for (size, new) in sizes
            .iter()
            .zip(resize_translucent(Kernel::Scalar, view, &sizes))
        {
            let reference = separable(view, *size, Filter::Lanczos3, Light::Gamma);
            let off = largest_difference(&reference, new.as_bytes());
            assert!(off <= 1, "{name} {size:?}: {off}");
        }
    }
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
